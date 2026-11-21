use super::*;
use std::collections::{BTreeMap, HashSet};
const OLD_END: usize = 137411;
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
    panic!("Missing May 9 position {:?}", d.state.message);
}
fn export_old(d: &Director, pending: PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_MAY09_SAVES") {
        let folder = std::path::Path::new(&folder);
        std::fs::create_dir_all(folder).unwrap();
        let id = d.state.message.as_ref().unwrap();
        let mut engine =
            crate::story::Engine::parse(&test_story_fixture("opening-may09-complete-v5.json")).unwrap();
        engine.seek(id).unwrap();
        let mut slot = engine.snapshot();
        slot.direction = Some(d.snapshot());
        slot.direction_pending = Some(pending);
        crate::persistence::write_snapshot(&folder.join(format!("{name}.json")), &slot).unwrap();
    }
}
#[test]
fn may09_all_647_messages_and_the_choice_execute_and_restore() {
    let base = Director::parse(&test_fixture("opening-may09-complete-v5.json")).unwrap();
    println!("MAY09_FINGERPRINT {}", base.fingerprint);
    let story =
        crate::story::Engine::parse(&test_story_fixture("opening-may09-complete-v5.json")).unwrap();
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
    assert_eq!(needed.len(), 647);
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
                        assert!(d.state.date.starts_with("5月9日"));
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
fn may09_three_previous_boundaries_continue_and_three_closed_paths_stay_finished() {
    let old = Director::parse(&test_fixture("opening-may08-complete-v5.json")).unwrap();
    assert_eq!(old.fingerprint, "5f3141aedf064086");
    let base = Director::parse(&test_fixture("opening-may09-complete-v5.json")).unwrap();
    let revision = base
        .score
        .compatible_revisions
        .iter()
        .find(|r| r.fingerprint == old.fingerprint)
        .unwrap();
    assert_eq!(revision.finished_cursors.len(), 3);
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
        assert!(target.starts_with("chapter26."));
        assert!(now.state.date.starts_with("5月9日"));
        let resumed = now.snapshot();
        now.restore(resumed.clone(), &target).unwrap();
        assert_eq!(now.snapshot(), resumed);
        println!("MAY09_RESUME {id} -> {target}");
    }
    for id in [
        "chapter25.fuko.04084190",
        "chapter25.nagisa.18136200",
        "chapter25.tomoyo.05066580",
    ] {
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
        println!("MAY09_CLOSED {id}");
    }
}
#[test]
fn may09_collision_delayed_expression_and_parallel_dialogue_keep_saved_state() {
    let base = Director::parse(&test_fixture("opening-may09-complete-v5.json")).unwrap();
    let mut d = base.clone();
    let collision = "chapter26.ryou.02086250";
    d.seek(collision).unwrap();
    assert_eq!(d.state.shake.as_ref().unwrap().pattern, 7);
    d.tick(123);
    let saved = d.snapshot();
    d.restore(saved.clone(), collision).unwrap();
    assert_eq!(d.snapshot(), saved);
    export_old(&d, d.snapshot(), "ryou-collision");
    let story =
        crate::story::Engine::parse(&test_story_fixture("opening-may09-complete-v5.json")).unwrap();
    let n = story
        .story
        .nodes
        .iter()
        .find(|n| n.id == collision)
        .unwrap();
    assert_eq!(n.text_size, 33.75);
    let id = "chapter26.ryou.02086710";
    d.seek(id).unwrap();
    let change = d.state.portrait_change.clone().unwrap();
    assert_eq!(change.resource, "CGKY20");
    assert_eq!(change.started_ms - d.now_ms, 710);
    assert_eq!(change.duration_ms, 300);
    let before = d.state.portraits.clone();
    d.tick(300);
    let saved = d.snapshot();
    d.restore(saved.clone(), id).unwrap();
    assert_eq!(d.snapshot(), saved);
    export_old(&d, d.snapshot(), "ryou-delayed-expression");
    d.tick(709);
    assert_eq!(d.state.portraits, before);
    d.tick(1);
    assert_eq!(d.state.portraits, ["CGKY20"]);
    assert!(d.state.portrait_change.is_none());
    let id = "chapter26.ryou.02088290";
    d.seek(id).unwrap();
    let n = story.story.nodes.iter().find(|n| n.id == id).unwrap();
    assert_eq!(n.text, "「啊…」　　「啊…」");
    assert_eq!(n.speaker, "杏 / 朋也");
    let saved = d.snapshot();
    d.restore(saved.clone(), id).unwrap();
    assert_eq!(d.snapshot(), saved);
    export_old(&d, d.snapshot(), "ryou-parallel-dialogue");
}
