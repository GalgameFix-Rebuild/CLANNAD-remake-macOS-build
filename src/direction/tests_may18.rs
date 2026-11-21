use super::*;
use std::collections::{BTreeMap, HashSet};
const OLD_END: usize = 158357;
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
    panic!("Missing May 18 position {:?}", d.state.message);
}
fn export_old(d: &Director, pending: PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_MAY18_SAVES") {
        let folder = std::path::Path::new(&folder);
        std::fs::create_dir_all(folder).unwrap();
        let id = d.state.message.as_ref().unwrap();
        let mut engine =
            crate::story::Engine::parse(&test_story_fixture("opening-may18-complete-v5.json")).unwrap();
        engine.seek(id).unwrap();
        let mut slot = engine.snapshot();
        slot.direction = Some(d.snapshot());
        slot.direction_pending = Some(pending);
        crate::persistence::write_snapshot(&folder.join(format!("{name}.json")), &slot).unwrap();
    }
}
#[test]
fn may18_all_386_messages_and_default_story_paths_execute_and_restore() {
    let base = Director::parse(&test_fixture("opening-may18-complete-v5.json")).unwrap();
    println!("MAY18_FINGERPRINT {}", base.fingerprint);
    let story =
        crate::story::Engine::parse(&test_story_fixture("opening-may18-complete-v5.json")).unwrap();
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
        if let Some(id) = key.strip_prefix("48:") {
            needed.insert(id.to_string());
        }
    }
    assert_eq!(needed.len(), 386);
    let mut paths = BTreeMap::new();
    let mut routes = base.score.review_routes.clone();
    for (key, route) in &base.score.dated_review_routes {
        if let Some(id) = key.strip_prefix("48:") {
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
    let new_art: HashSet<String> = serde_json::from_str::<serde_json::Value>(include_str!(
        "../../assets/art/may18/provenance.json"
    ))
    .unwrap()["assets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["resource"].as_str().unwrap().to_owned())
        .collect();
    let mut captured = HashSet::new();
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
                        assert!(d.state.date.starts_with("5月18日"));
                        if seen.insert(id.clone()) {
                            let saved = d.snapshot();
                            d.restore(saved.clone(), &id).unwrap();
                            assert_eq!(d.snapshot(), saved);
                        }
                    }
                }
            }
            if d.cursor >= OLD_END
                && d.state
                    .transition
                    .as_ref()
                    .is_none_or(|t| d.now_ms >= t.started_ms + t.duration_ms)
                && d.state.message.is_some()
            {
                for resource in new_art.iter() {
                    let visible = d.state.resource == *resource
                        || d.state.portraits.contains(resource)
                        || (d.state.effects.light_gain.is_some()
                            && d.state.effects.light_gain_resource.as_ref() == Some(resource));
                    if visible && captured.insert(resource.clone()) {
                        export_old(&d, d.snapshot(), &format!("may18-art-{resource}"));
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
    assert!(
        new_art.is_subset(&captured),
        "Uncaptured art {:?}",
        new_art.difference(&captured).collect::<Vec<_>>()
    );
    assert_eq!(menus.len(), 0);
}
#[test]
fn may18_one_previous_boundaries_continue_and_closed_paths_stay_finished() {
    let old = Director::parse(&test_fixture("opening-may17-complete-v5.json")).unwrap();
    assert_eq!(old.fingerprint, "1f0f8b01696ea323");
    let base = Director::parse(&test_fixture("opening-may18-complete-v5.json")).unwrap();
    let revision = base
        .score
        .compatible_revisions
        .iter()
        .find(|r| r.fingerprint == old.fingerprint)
        .unwrap();
    assert_eq!(revision.finished_cursors.len(), 1);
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
        assert_eq!(target,"chapter35.fuko.04106690");
        assert!(now.state.date.starts_with("5月18日"));
        let resumed = now.snapshot();
        now.restore(resumed.clone(), &target).unwrap();
        assert_eq!(now.snapshot(), resumed);
        println!("MAY18_RESUME {id} -> {target}");
    }
    for id in [
        "chapter34.fuko.04105720",
        "chapter31.ryou.02120220",
        "chapter25.tomoyo.05066580",
        "kotomi-epilogue.03115110",
        "chapter31.tomoyo.05090490",
        "chapter31.nagisa.18149930",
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
        println!("MAY18_CLOSED {id}");
    }
}

#[test]
fn may18_thank_you_card_two_epilogues_and_credits_restore() {
    let base=Director::parse(&test_fixture("opening-may18-complete-v5.json")).unwrap();
    let mut card=base.clone();card.seek("chapter35.fuko.04107970").unwrap();
    until(&mut card,|d|d.state.portraits.contains(&"FGMS23".to_string()) && d.state.transition.as_ref().is_none_or(|t|t.progress(d.now_ms)>=1.));
    assert!(card.state.effects.pending_voice.is_none());
    export_old(&card,card.snapshot(),"may18-thank-you");
    let saved=card.snapshot();let id=card.state.message.clone().unwrap();card.restore(saved.clone(),&id).unwrap();assert_eq!(card.snapshot(),saved);
    for (id,name) in [("chapter35.fuko.04110320","romance"),("chapter35.fuko.04110710","friendship")] {
        let mut d=base.clone();d.seek(id).unwrap();
        until(&mut d,|d|d.state.effects.route_credits.is_some());
        export_old(&d,d.snapshot(),&format!("may18-{name}-credits"));
        let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);
        until(&mut d,|d|d.gate==Gate::Finished);
        assert_eq!(d.state.flags.get("@風子シナリオをクリアした"),Some(&1));
        export_old(&d,d.snapshot(),&format!("may18-{name}-finished"));
        let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);
    }
    for (id,speaker) in [("chapter35.fuko.04110530","渚"),("chapter35.fuko.04110580","古河")] {
        let mut d=base.clone();d.seek(id).unwrap();
        assert_eq!(d.state.effects.message_voice.as_deref(),Some("151803000"));
        export_old(&d,d.snapshot(),&format!("may18-parallel-{speaker}"));
    }
}
