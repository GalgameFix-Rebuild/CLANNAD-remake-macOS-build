use super::*;
use std::collections::{BTreeMap, HashSet};
const OLD_END: usize = 134800;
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
    panic!("Missing May 8 position {:?}", d.state.message);
}
fn export_old(d: &Director, pending: PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_MAY08_SAVES") {
        let folder = std::path::Path::new(&folder);
        std::fs::create_dir_all(folder).unwrap();
        let id = d.state.message.as_ref().unwrap();
        let mut engine =
            crate::story::Engine::parse(&test_story_fixture("opening-may08-complete-v5.json")).unwrap();
        engine.seek(id).unwrap();
        let mut slot = engine.snapshot();
        slot.direction = Some(d.snapshot());
        slot.direction_pending = Some(pending);
        crate::persistence::write_snapshot(&folder.join(format!("{name}.json")), &slot).unwrap();
    }
}
#[test]
fn may08_all_1528_messages_and_the_choice_execute_and_restore() {
    let base = Director::parse(&test_fixture("opening-may08-complete-v5.json")).unwrap();
    println!("MAY08_FINGERPRINT {}", base.fingerprint);
    let story =
        crate::story::Engine::parse(&test_story_fixture("opening-may08-complete-v5.json")).unwrap();
    base.validate_nodes(
        &story
            .story
            .nodes
            .iter()
            .map(|n| n.id.clone())
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let needed: HashSet<_> = base.score.steps[OLD_END..]
        .iter()
        .filter_map(|s| match s {
            Step::Message { node_id, .. } => Some(node_id.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(needed.len(), 1528);
    // Check only new embedded PNG bytes against their canonical files.
    for resource in [
        "BG050Y", "BG051A", "BG051K", "BG084S", "CGTM10G", "CGTM10GH", "CGTM11G", "CGTM16G",
        "CGTM18G", "CGTM22G", "FGKT05", "FGTM03A",
    ] {
        let art = crate::assets::art(resource).unwrap();
        assert_eq!(art.bytes.load().unwrap().as_ref(), std::fs::read(art.path).unwrap().as_slice());
    }
    let mut paths = BTreeMap::new();
    for (id, r) in &base.score.review_routes {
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
                        assert!(d.state.date.starts_with("5月8日"));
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
    assert_eq!(menus.len(), 1);
    let id = "chapter25.tomoyo.05066580";
    let mut ending = base.clone();
    ending.seek(id).unwrap();
    let pending = ending.snapshot();
    until(&mut ending, |d| d.gate == Gate::Finished);
    assert_eq!(ending.state.message.as_deref(), Some(id));
    export_old(&ending, pending, "tomoyo-may08-ending");
    let saved = ending.snapshot();
    let mut restored = base.clone();
    restored.restore(saved.clone(), id).unwrap();
    assert_eq!(restored.gate, Gate::Finished);
    assert_eq!(restored.snapshot(), saved);
    println!("MAY08_CLOSED {id}");
}
#[test]
fn may08_seven_previous_boundaries_continue_with_their_original_state() {
    let old = Director::parse(&test_fixture("opening-may07-complete-v5.json")).unwrap();
    assert_eq!(old.fingerprint, "19362ec73022bcdc");
    let base = Director::parse(&test_fixture("opening-may08-complete-v5.json")).unwrap();
    let revision = base
        .score
        .compatible_revisions
        .iter()
        .find(|r| r.fingerprint == old.fingerprint)
        .unwrap();
    assert_eq!(revision.finished_cursors.len(), 7);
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
        assert!(target.starts_with("chapter25."));
        assert!(now.state.date.starts_with("5月8日"));
        let resumed = now.snapshot();
        now.restore(resumed.clone(), &target).unwrap();
        assert_eq!(now.snapshot(), resumed);
        println!("MAY08_RESUME {id} -> {target}");
    }
}
#[test]
fn may08_knock_fade_and_phone_loop_stop_restore_the_authored_clocks() {
    let mut d = Director::parse(&test_fixture("opening-may08-complete-v5.json")).unwrap();
    d.seek("chapter25.kotomi.03092200").unwrap();
    let knock = &d.state.effects.ambient[&1];
    assert_eq!(knock.resource.as_deref(), Some("KNOCK"));
    assert!(!knock.looping);
    until(&mut d, |d| {
        d.state.message.as_deref() == Some("chapter25.kotomi.03092270")
    });
    assert_eq!(d.state.effects.ambient[&1].fade_duration_ms, 2000);
    d.tick(1000);
    let gain = d.state.effects.ambient[&1].gain(d.now_ms);
    assert!((gain - 0.5).abs() < 0.001);
    let id = d.state.message.clone().unwrap();
    let saved = d.snapshot();
    d.restore(saved.clone(), &id).unwrap();
    assert_eq!(d.snapshot(), saved);
    let mut invalid = d.snapshot();
    invalid.state.effects.ambient.get_mut(&1).unwrap().looping = true;
    assert!(d.clone().restore(invalid, &id).is_err());
    export_old(&d, d.snapshot(), "knock-mid-fade");
    d.seek("chapter25.kotomi.03092280").unwrap();
    assert_eq!(
        d.state.effects.ambient[&0].resource.as_deref(),
        Some("RING")
    );
    assert!(d.state.effects.ambient[&0].looping);
    d.tick(237);
    let id = d.state.message.clone().unwrap();
    let saved = d.snapshot();
    d.restore(saved.clone(), &id).unwrap();
    assert_eq!(d.snapshot(), saved);
    export_old(&d, d.snapshot(), "ring-playing");
    until(&mut d, |d| {
        d.state.message.as_deref() == Some("chapter25.kotomi.03092310")
    });
    assert_eq!(d.state.effects.ambient[&0].fade_duration_ms, 100);
    d.tick(50);
    assert!((d.state.effects.ambient[&0].gain(d.now_ms) - 0.5).abs() < 0.001);
    let id = d.state.message.clone().unwrap();
    let saved = d.snapshot();
    d.restore(saved.clone(), &id).unwrap();
    assert_eq!(d.snapshot(), saved);
    d.seek("chapter25.kotomi.03092400").unwrap();
    assert!(d.state.effects.ambient[&0].looping);
    assert_eq!(d.state.effects.ambient[&0].fade_to, 1.);
    until(&mut d, |d| {
        d.state.message.as_deref() == Some("chapter25.kotomi.03092550")
    });
    d.tick(100);
    assert_eq!(d.state.effects.ambient[&0].gain(d.now_ms), 0.);
    export_old(&d, d.snapshot(), "ring-stopped");
}
