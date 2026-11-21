use super::*;
use std::collections::{BTreeMap, HashSet};
const OLD_END: usize = 145786;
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
    panic!("Missing May 12 position {:?}", d.state.message);
}
fn export_old(d: &Director, pending: PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_MAY12_SAVES") {
        let folder = std::path::Path::new(&folder);
        std::fs::create_dir_all(folder).unwrap();
        let id = d.state.message.as_ref().unwrap();
        let mut engine =
            crate::story::Engine::parse(&test_story_fixture("opening-may12-complete-v5.json")).unwrap();
        engine.seek(id).unwrap();
        let mut slot = engine.snapshot();
        slot.direction = Some(d.snapshot());
        slot.direction_pending = Some(pending);
        crate::persistence::write_snapshot(&folder.join(format!("{name}.json")), &slot).unwrap();
    }
}
#[test]
fn may12_all_1158_messages_and_without_new_choices_execute_and_restore() {
    let base = Director::parse(&test_fixture("opening-may12-complete-v5.json")).unwrap();
    println!("MAY12_FINGERPRINT {}", base.fingerprint);
    let story =
        crate::story::Engine::parse(&test_story_fixture("opening-may12-complete-v5.json")).unwrap();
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
        if let Some(id) = key.strip_prefix("42:") {
            needed.insert(id.to_string());
        }
    }
    assert_eq!(needed.len(), 1158);
    let mut paths = BTreeMap::new();
    let mut routes = base.score.review_routes.clone();
    for (key, route) in &base.score.dated_review_routes {
        if let Some(id) = key.strip_prefix("42:") {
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
                        assert!(d.state.date.starts_with("5月12日"));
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
    assert_eq!(menus.len(), 0);
}
#[test]
fn may12_five_previous_boundaries_continue_and_two_closed_paths_stay_finished() {
    let old = Director::parse(&test_fixture("opening-may11-complete-v5.json")).unwrap();
    assert_eq!(old.fingerprint, "9bba79ac825b1c40");
    let base = Director::parse(&test_fixture("opening-may12-complete-v5.json")).unwrap();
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
        assert!(target.starts_with("chapter29."));
        assert!(now.state.date.starts_with("5月12日"));
        let resumed = now.snapshot();
        now.restore(resumed.clone(), &target).unwrap();
        assert_eq!(now.snapshot(), resumed);
        println!("MAY12_RESUME {id} -> {target}");
    }
    for id in ["chapter28.tomoyo.05078150", "chapter25.tomoyo.05066580"] {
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
        println!("MAY12_CLOSED {id}");
    }
}

#[test]
fn may12_original_additive_white_directions_restore_the_exact_clock() {
    let base = Director::parse(&test_fixture("opening-may12-complete-v5.json")).unwrap();
    for (id, reverse, target, name) in [
        (
            "chapter29.kotomi.03107350",
            false,
            "chapter29.kotomi.03107360",
            "may12-additive-out",
        ),
        (
            "chapter29.kotomi.03107940",
            true,
            "chapter29.kotomi.03107960",
            "may12-additive-in",
        ),
    ] {
        let mut d = base.clone();
        d.seek(id).unwrap();
        until(&mut d, |d| d.state.effects.additive_white.is_some());
        let (start, duration, backward) = d.state.effects.additive_white.unwrap();
        assert_eq!(duration, 3000);
        assert_eq!(backward, reverse);
        d.tick(1000);
        let saved = d.snapshot();
        let current_id = d.state.message.clone().unwrap();
        assert!(current_id.starts_with("chapter29.kotomi."));
        assert_eq!(d.now_ms - start, 1000);
        d.restore(saved.clone(), &current_id).unwrap();
        assert_eq!(d.snapshot(), saved);
        export_old(&d, saved.clone(), name);
        let mut corrupt = saved.clone();
        corrupt.state.effects.additive_white = Some((saved.now_ms + 1, duration, reverse));
        assert!(d.restore(corrupt, &current_id).is_err());
        d.restore(saved, &current_id).unwrap();
        until(&mut d, |d| d.state.message.as_deref() == Some(target));
        assert!(d.state.effects.additive_white.is_none());
    }
}
