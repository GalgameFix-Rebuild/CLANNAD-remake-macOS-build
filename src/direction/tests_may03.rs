use super::*;
use std::collections::{BTreeMap, HashSet};
const OLD_END: usize = 115559;

fn next(d: &mut Director) -> Vec<Cue> {
    match d.gate {
        Gate::Message => d.advance(),
        Gate::Time { until_ms, .. } => d.tick(until_ms - d.now_ms),
        Gate::Ready => d.pump(),
        ref gate => panic!("Unexpected gate: {gate:?}"),
    }
}
fn export_scene(d: &Director, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_MAY03_SCENES") {
        let folder = std::path::Path::new(&folder);
        std::fs::create_dir_all(folder).unwrap();
        let id = d.state.message.as_ref().unwrap();
        let mut engine =
            crate::story::Engine::parse(&test_story_fixture("opening-may03-complete-v5.json")).unwrap();
        engine.seek(id).unwrap();
        let mut slot = engine.snapshot();
        slot.direction = Some(d.snapshot());
        slot.direction_pending = None;
        crate::persistence::write_snapshot(&folder.join(format!("{name}.json")), &slot).unwrap();
    }
}
fn until(d: &mut Director, test: impl Fn(&Director) -> bool) {
    for _ in 0..1000 {
        if test(d) {
            return;
        }
        next(d);
    }
    panic!("Missing effect");
}

#[test]
fn may03_witnesses_execute_all_new_messages_and_restore_each_new_menu() {
    let base = Director::parse(&test_fixture("opening-may03-complete-v5.json")).unwrap();
    let needed: HashSet<_> = base.score.steps[OLD_END..]
        .iter()
        .filter_map(|s| {
            if let Step::Message { node_id, .. } = s {
                Some(node_id.clone())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(needed.len(), 2183);
    let mut paths = BTreeMap::new();
    for id in &needed {
        let r = &base.score.review_routes[id];
        let mut f: Vec<_> = r
            .initial_flags
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        f.sort();
        paths.insert((f, r.choices.clone()), r.clone());
    }
    let mut seen = HashSet::new();
    let mut menus = HashSet::new();
    for route in paths.values() {
        let mut d = base.clone();
        d.state.flags = route.initial_flags.clone();
        let mut choices = route.choices.iter().copied();
        let mut cues = d.pump();
        for _ in 0..70000 {
            for cue in cues {
                if let Cue::Message(id) = cue {
                    if needed.contains(&id) {
                        assert!(d.state.date.starts_with("5月3日"));
                        seen.insert(id);
                    }
                }
            }
            cues = match d.gate {
                Gate::Choice => {
                    if d.cursor >= OLD_END {
                        let saved = d.snapshot();
                        let id = d.state.message.clone().unwrap();
                        d.restore(saved.clone(), &id).unwrap();
                        assert_eq!(d.snapshot(), saved);
                        menus.insert(d.cursor);
                    }
                    let Some(index) = choices.next() else { break };
                    d.choose(index).unwrap()
                }
                Gate::Finished => break,
                _ => next(&mut d),
            };
        }
    }
    assert_eq!(seen, needed);
    assert_eq!(menus.len(), 12);
}

#[test]
fn may03_may02_finished_saves_continue_with_their_live_state() {
    let old = Director::parse(&test_fixture("opening-may02-complete-v5.json")).unwrap();
    let current = Director::parse(&test_fixture("opening-may03-complete-v5.json")).unwrap();
    let revision = current
        .score
        .compatible_revisions
        .iter()
        .find(|r| r.fingerprint == "f485aeb85a0fbc48")
        .unwrap();
    assert_eq!(old.fingerprint, "f485aeb85a0fbc48");
    assert_eq!(revision.finished_cursors.len(), 8);
    for id in revision.finished_cursors.keys() {
        let mut before = old.clone();
        before.seek(id).unwrap();
        let pending = before.snapshot();
        let mut resumed = current.clone();
        resumed.restore(pending.clone(), id).unwrap();
        assert_eq!(resumed.state, pending.state);
        until(&mut before, |d| d.gate == Gate::Finished);
        let saved = before.snapshot();
        resumed.restore(saved.clone(), id).unwrap();
        assert_eq!(resumed.state, saved.state);
        assert_eq!(resumed.now_ms, saved.now_ms);
        until(&mut resumed, |d| d.state.message.as_deref() != Some(id));
        let target = resumed.state.message.clone().unwrap();
        assert_eq!(resumed.state.date, "5月3日 · 第二十章");
        let after = resumed.snapshot();
        resumed.restore(after.clone(), &target).unwrap();
        assert_eq!(resumed.snapshot(), after);
        if let Ok(folder) = std::env::var("CLANNAD_EXPORT_MAY03_SAVES") {
            let folder = std::path::Path::new(&folder);
            std::fs::create_dir_all(folder).unwrap();
            let mut engine =
                crate::story::Engine::parse(&test_story_fixture("opening-may03-complete-v5.json"))
                    .unwrap();
            engine.seek(id).unwrap();
            let mut slot = engine.snapshot();
            slot.direction = Some(saved);
            slot.direction_pending = Some(pending);
            crate::persistence::write_snapshot(&folder.join(format!("{id}.json")), &slot).unwrap();
            println!("MAY03_RESUME {id} -> {target}");
        }
    }
}

#[test]
fn may03_death_title_and_looping_botan_restore_and_continue() {
    let base = Director::parse(&test_fixture("opening-may03-complete-v5.json")).unwrap();
    let pc = base
        .score
        .steps
        .iter()
        .position(|s| matches!(s, Step::DeathTitle { show: true }))
        .unwrap();
    let id = base.score.steps[..pc]
        .iter()
        .rev()
        .find_map(|s| {
            if let Step::Message { node_id, .. } = s {
                Some(node_id.clone())
            } else {
                None
            }
        })
        .unwrap();
    let mut d = base.clone();
    d.seek(&id).unwrap();
    until(&mut d, |d| d.state.effects.death_title.is_some());
    let start = d.state.effects.death_title.unwrap();
    d.tick(520);
    assert_eq!(d.gate, Gate::Message);
    assert_eq!(d.now_ms - start, 520);
    assert!(!d.state.window.shown);
    let saved = d.snapshot();
    d.restore(saved.clone(), &id).unwrap();
    assert_eq!(d.snapshot(), saved);
    export_scene(&d, "you-are-dead");
    until(&mut d, |d| d.state.effects.death_title.is_none());
    until(&mut d, |d| d.state.message.as_deref() != Some(&id));
    let pc = base
        .score
        .steps
        .iter()
        .position(|s| {
            matches!(
                s,
                Step::Botan {
                    gan_set: 2,
                    looping: true,
                    ..
                }
            )
        })
        .unwrap();
    let id = base.score.steps[pc..]
        .iter()
        .find_map(|s| {
            if let Step::Message { node_id, .. } = s {
                Some(node_id)
            } else {
                None
            }
        })
        .unwrap();
    d.seek(id).unwrap();
    let b = d.state.effects.botan.as_ref().unwrap();
    assert_eq!(b.gan_set, 2);
    assert!(b.looping);
    let saved = d.snapshot();
    d.restore(saved.clone(), id).unwrap();
    assert_eq!(d.snapshot(), saved);
    export_scene(&d, "botan-hop-loop");
}

#[test]
fn may03_calendar_hidden_day_and_future_boundary() {
    assert_eq!(calendar_day("0503"), Some(33));
    assert_eq!(calendar_day("0504"), Some(34));
    let mut d = Director::parse(&test_fixture("opening-may03-complete-v5.json")).unwrap();
    d.seek_calendar("0503").unwrap();
    assert_eq!(d.state.flags["@日付月"], 5);
    assert_eq!(d.state.flags["@日付日"], 3);
    let id = d.state.message.clone().unwrap();
    let saved = d.snapshot();
    d.restore(saved.clone(), &id).unwrap();
    assert_eq!(d.snapshot(), saved);
    until(&mut d, |d| {
        d.state.message.as_deref() == Some("chapter20.fuko.04071110")
    });
    assert_eq!(d.state.date, "5月3日 · 第二十章");
    d.seek_on_day("chapter17.yukine.08038920", 33).unwrap();
    assert_eq!(d.state.flags["@日付表示"], 0);
    assert!(!d.state.date_visible());
    assert_eq!(d.state.flags["@日付日"], 3);
}
