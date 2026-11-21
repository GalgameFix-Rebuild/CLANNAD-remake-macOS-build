use super::*;
use std::collections::{BTreeMap, HashSet};
const OLD_END: usize = 140567;
fn next(d: &mut Director) -> Vec<Cue> {
    match d.gate {
        Gate::Message => d.advance(),
        Gate::Time { until_ms, .. } => d.tick(until_ms.saturating_sub(d.now_ms)),
        Gate::Ready => d.pump(),
        ref gate => panic!("Unexpected gate {gate:?}"),
    }
}
fn until(d: &mut Director, test: impl Fn(&Director) -> bool) {
    for _ in 0..2500 {
        if test(d) {
            return;
        }
        next(d);
    }
    panic!("Missing May 11 position {:?}", d.state.message);
}
fn export_old(d: &Director, pending: PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_MAY11_SAVES") {
        let folder = std::path::Path::new(&folder);
        std::fs::create_dir_all(folder).unwrap();
        let id = d.state.message.as_ref().unwrap();
        let mut engine =
            crate::story::Engine::parse(&test_story_fixture("opening-may11-complete-v5.json")).unwrap();
        engine.seek(id).unwrap();
        let mut slot = engine.snapshot();
        slot.direction = Some(d.snapshot());
        slot.direction_pending = Some(pending);
        crate::persistence::write_snapshot(&folder.join(format!("{name}.json")), &slot).unwrap();
    }
}
#[test]
fn may11_all_2566_messages_and_seven_choices_execute_and_restore() {
    let base = Director::parse(&test_fixture("opening-may11-complete-v5.json")).unwrap();
    println!("MAY11_FINGERPRINT {}", base.fingerprint);
    let story =
        crate::story::Engine::parse(&test_story_fixture("opening-may11-complete-v5.json")).unwrap();
    base.validate_nodes(
        &story
            .story
            .nodes
            .iter()
            .map(|n| n.id.clone())
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let mut needed: HashSet<_> = base.score.steps[OLD_END..]
        .iter()
        .filter_map(|s| match s {
            Step::Message { node_id, .. } => Some(node_id.clone()),
            _ => None,
        })
        .collect();
    for key in base.score.dated_review_routes.keys() {
        if let Some(id) = key.strip_prefix("41:") {
            needed.insert(id.to_string());
        }
    }
    assert_eq!(needed.len(), 2566);
    let mut paths = BTreeMap::new();
    let mut routes = base.score.review_routes.clone();
    for (key, route) in &base.score.dated_review_routes {
        if let Some(id) = key.strip_prefix("41:") {
            routes.insert(id.to_string(), route.clone());
        }
    }
    for (id, r) in &routes {
        if !needed.contains(id) {
            continue;
        }
        let mut flags: Vec<_> = r
            .initial_flags
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        flags.sort();
        paths.insert((flags, r.choices.clone()), r.clone());
    }
    let mut seen = HashSet::new();
    let mut menus = HashSet::new();
    for route in paths.values() {
        let mut d = base.clone();
        d.state.flags = route.initial_flags.clone();
        let mut choices = route.choices.iter().copied();
        let mut cues = d.pump();
        for _ in 0..90000 {
            for c in cues {
                if let Cue::Message(id) = c {
                    if needed.contains(&id) {
                        assert!(d.state.date.starts_with("5月11日"));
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
                    let Some(i) = choices.next() else { break };
                    d.choose(i).unwrap()
                }
                Gate::Finished => break,
                _ => next(&mut d),
            };
        }
    }
    assert_eq!(seen, needed);
    assert_eq!(menus.len(), 7);
}
#[test]
fn may11_five_previous_boundaries_continue_and_closed_path_stay_finished() {
    let old = Director::parse(&test_fixture("opening-may10-complete-v5.json")).unwrap();
    assert_eq!(old.fingerprint, "875e3c2fe2cb5f4f");
    let base = Director::parse(&test_fixture("opening-may11-complete-v5.json")).unwrap();
    let revision = base
        .score
        .compatible_revisions
        .iter()
        .find(|r| r.fingerprint == old.fingerprint)
        .unwrap();
    assert_eq!(revision.finished_cursors.len(), 5);
    for id in revision.finished_cursors.keys() {
        let mut before = old.clone();
        before.seek(id).unwrap();
        let pending = before.snapshot();
        let mut now = base.clone();
        now.restore(pending.clone(), id).unwrap();
        assert_eq!(now.state, pending.state);
        until(&mut before, |d| d.gate == Gate::Finished);
        assert_eq!(before.state.message.as_deref(), Some(id.as_str()));
        export_old(&before, pending, id);
        let saved = before.snapshot();
        now.restore(saved.clone(), id).unwrap();
        assert_eq!(now.state, saved.state);
        assert_eq!(now.now_ms, saved.now_ms);
        until(&mut now, |d| d.state.message.as_deref() != Some(id));
        let target = now.state.message.clone().unwrap();
        assert!(target.starts_with("chapter28."));
        assert!(now.state.date.starts_with("5月11日"));
        let resumed = now.snapshot();
        now.restore(resumed.clone(), &target).unwrap();
        assert_eq!(now.snapshot(), resumed);
        println!("MAY11_RESUME {id} -> {target}");
    }
    for id in ["chapter25.tomoyo.05066580"] {
        let mut before = old.clone();
        before.seek(id).unwrap();
        let pending = before.snapshot();
        until(&mut before, |d| d.gate == Gate::Finished);
        export_old(&before, pending, id);
        let saved = before.snapshot();
        let mut now = base.clone();
        now.restore(saved.clone(), id).unwrap();
        assert_eq!(now.gate, Gate::Finished);
        assert_eq!(now.state, saved.state);
        assert_eq!(now.cursor, base.score.steps.len());
        println!("MAY11_CLOSED {id}");
    }
}

#[test]
fn may11_earlier_fuko_skips_resume_from_both_builds() {
    let base = Director::parse(&test_fixture("opening-may11-complete-v5.json")).unwrap();
    for (file, name) in [
        ("opening-may08-complete-v5.json", "fuko-may08-skip"),
        ("opening-may09-complete-v5.json", "fuko-may09-skip"),
    ] {
        let mut old = Director::parse(&test_fixture(file)).unwrap();
        let id = "chapter25.fuko.04084190";
        old.seek(id).unwrap();
        let pending = old.snapshot();
        until(&mut old, |d| d.gate == Gate::Finished);
        export_old(&old, pending, name);
        let saved = old.snapshot();
        let mut now = base.clone();
        now.restore(saved.clone(), id).unwrap();
        assert_eq!(now.state, saved.state);
        assert_eq!(now.now_ms, saved.now_ms);
        until(&mut now, |d| d.state.message.as_deref() != Some(id));
        assert_eq!(
            now.state.message.as_deref(),
            Some("chapter28.fuko.04084230")
        );
        assert!(now.state.date.starts_with("5月11日"));
        println!("MAY11_EARLIER {name} -> chapter28.fuko.04084230");
    }
}
#[test]
fn may11_clear_paths_ambient_clocks_and_automatic_fantasy_return_restore() {
    let base = Director::parse(&test_fixture("opening-may11-complete-v5.json")).unwrap();
    let mut d = base.clone();
    for (id, name, resource, looping) in [
        (
            "chapter28.tomoyo.05073900",
            "may11-yukimura",
            "HOWACHA",
            false,
        ),
        ("chapter28.kotomi.03102200", "may11-insects", "MUSHI", true),
    ] {
        d.seek(id).unwrap();
        if resource == "HOWACHA" {
            assert_eq!(d.state.flags.get("@幸村シナリオをクリアした"), Some(&1));
            assert_eq!(d.state.flags.get("@智代シナリオで幸村と出会った"), Some(&1));
        }
        let track = d.state.effects.ambient.get(&0).unwrap();
        assert_eq!(track.resource.as_deref(), Some(resource));
        assert_eq!(track.looping, looping);
        d.tick(137);
        let saved = d.snapshot();
        d.restore(saved.clone(), id).unwrap();
        assert_eq!(d.snapshot(), saved);
        export_old(&d, saved.clone(), name);
        let mut corrupt = saved.clone();
        corrupt.state.effects.ambient.get_mut(&0).unwrap().looping = !looping;
        assert!(d.restore(corrupt, id).is_err());
        d.restore(saved, id).unwrap();
    }
    for (id, name, resource) in [
        ("chapter28.tomoyo.05076350", "may11-misae", "FGSB07A"),
        ("chapter28.kotomi.03102930", "may11-garden-light", "BG051H"),
        ("chapter28.nagisa.18144090", "may11-stage", "FGNG07B"),
    ] {
        d.seek(id).unwrap();
        assert_eq!(d.state.resource, resource);
        let saved = d.snapshot();
        d.restore(saved.clone(), id).unwrap();
        assert_eq!(d.snapshot(), saved);
        export_old(&d, saved, name);
    }
    d.seek("fantasy.01007870").unwrap();
    until(&mut d, |d| {
        d.state.message.as_deref() == Some("fantasy.01007880")
    });
    assert!(matches!(d.gate, Gate::Time { .. }));
    let id = "fantasy.01007880";
    let saved = d.snapshot();
    d.restore(saved.clone(), id).unwrap();
    assert_eq!(d.snapshot(), saved);
    export_old(&d, saved, "may11-fantasy-auto");
    until(&mut d, |d| {
        d.state.message.as_deref() == Some("chapter28.nagisa.18144150")
    });
    assert!(d.state.date.starts_with("5月11日"));
}
#[test]
fn may11_conditional_garden_menu_uses_the_authored_encouragement_path() {
    let base = Director::parse(&test_fixture("opening-may11-complete-v5.json")).unwrap();
    let route = base
        .score
        .review_routes
        .get("chapter28.kotomi.03102760")
        .unwrap();
    let mut d = base.clone();
    d.state.flags = route.initial_flags.clone();
    let mut choices = route.choices.iter().copied();
    d.pump();
    for _ in 0..90000 {
        if d.gate == Gate::Choice {
            if d.cursor > 140567 && d.state.message.as_deref() == Some("chapter28.kotomi.03102530")
            {
                break;
            }
            d.choose(choices.next().expect("required original choice"))
                .unwrap();
        } else {
            next(&mut d);
        }
    }
    assert_eq!(d.gate, Gate::Choice);
    assert_eq!(
        d.state
            .flags
            .get("@１１日「あきらめるしかない」と言う")
            .copied()
            .unwrap_or(0),
        0
    );
    assert_eq!(d.choice_options().len(), 2);
    let saved = d.snapshot();
    export_old(&d, saved.clone(), "may11-kotomi-continue-choice");
    for (option, target) in [
        (0, "chapter28.kotomi.03102580"),
        (1, "chapter28.kotomi.03102760"),
    ] {
        d.restore(saved.clone(), "chapter28.kotomi.03102530")
            .unwrap();
        assert_eq!(d.snapshot(), saved);
        d.choose(option).unwrap();
        until(&mut d, |d| d.state.message.as_deref() == Some(target));
    }
}
