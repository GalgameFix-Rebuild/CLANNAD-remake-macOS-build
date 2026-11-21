use super::*;
use std::collections::{BTreeMap, HashSet};
const OLD_END: usize = 150580;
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
    panic!("Missing May 14 position {:?}", d.state.message);
}
fn export_old(d: &Director, pending: PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_MAY14_SAVES") {
        let folder = std::path::Path::new(&folder);
        std::fs::create_dir_all(folder).unwrap();
        let id = d.state.message.as_ref().unwrap();
        let mut engine =
            crate::story::Engine::parse(&test_story_fixture("opening-may14-complete-v5.json")).unwrap();
        engine.seek(id).unwrap();
        let mut slot = engine.snapshot();
        slot.direction = Some(d.snapshot());
        slot.direction_pending = Some(pending);
        crate::persistence::write_snapshot(&folder.join(format!("{name}.json")), &slot).unwrap();
    }
}
#[test]
fn may14_all_1904_messages_and_default_story_paths_execute_and_restore() {
    let base = Director::parse(&test_fixture("opening-may14-complete-v5.json")).unwrap();
    println!("MAY14_FINGERPRINT {}", base.fingerprint);
    let story =
        crate::story::Engine::parse(&test_story_fixture("opening-may14-complete-v5.json")).unwrap();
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
        if let Some(id) = key.strip_prefix("44:") {
            needed.insert(id.to_string());
        }
    }
    assert_eq!(needed.len(), 1904);
    let mut paths = BTreeMap::new();
    let mut routes = base.score.review_routes.clone();
    for (key, route) in &base.score.dated_review_routes {
        if let Some(id) = key.strip_prefix("44:") {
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
    let new_art: HashSet<String> = serde_json::from_str::<serde_json::Value>(include_str!("../../assets/art/may14/provenance.json")).unwrap()["assets"].as_array().unwrap().iter().map(|r|r["resource"].as_str().unwrap().to_owned()).collect();
    let mut captured=HashSet::new();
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
                        assert!(d.state.date.starts_with("5月14日"));
                        seen.insert(id);
                    }
                }
            }
            if d.cursor>=OLD_END && d.state.transition.as_ref().is_none_or(|t| d.now_ms>=t.started_ms+t.duration_ms) && d.state.message.is_some() {
                for resource in new_art.iter() {
                    let visible=d.state.resource==*resource || d.state.portraits.contains(resource) || (d.state.effects.light_gain.is_some() && d.state.effects.light_gain_resource.as_ref()==Some(resource));
                    if visible && captured.insert(resource.clone()) { export_old(&d,d.snapshot(),&format!("may14-art-{resource}")); }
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
    assert!(new_art.is_subset(&captured), "Uncaptured art {:?}",new_art.difference(&captured).collect::<Vec<_>>());
    assert_eq!(menus.len(), 0);
}
#[test]
fn may14_four_previous_boundaries_continue_and_closed_paths_stay_finished() {
    let old = Director::parse(&test_fixture("opening-may13-complete-v5.json")).unwrap();
    assert_eq!(old.fingerprint, "faf45efb71c582c7");
    let base = Director::parse(&test_fixture("opening-may14-complete-v5.json")).unwrap();
    let revision = base
        .score
        .compatible_revisions
        .iter()
        .find(|r| r.fingerprint == old.fingerprint)
        .unwrap();
    assert_eq!(revision.finished_cursors.len(), 4);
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
        assert!(target.starts_with("chapter31."));
        assert!(now.state.date.starts_with("5月14日"));
        let resumed = now.snapshot();
        now.restore(resumed.clone(), &target).unwrap();
        assert_eq!(now.snapshot(), resumed);
        println!("MAY14_RESUME {id} -> {target}");
    }
    for id in ["chapter25.tomoyo.05066580", "kotomi-epilogue.03115110"] {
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
        println!("MAY14_CLOSED {id}");
    }
}



#[test]
fn may14_school_ending_carry_answers_and_work_clothes_light_restore() {
    let base=Director::parse(&test_fixture("opening-may14-complete-v5.json")).unwrap();
    for answer in 0..2 {
        let mut d=base.clone();d.seek("chapter31.nagisa.18149930").unwrap();
        d.state.flags.insert("@タイトル＿モード".into(),2);
        until(&mut d,|d|d.gate==Gate::Choice);
        assert_eq!(d.choice_options().len(),2);
        let saved=d.snapshot();let id=d.state.message.clone().unwrap();d.restore(saved.clone(),&id).unwrap();assert_eq!(d.snapshot(),saved);
        if answer==0 {export_old(&d,saved.clone(),"may14-nagisa-carry");}
        let carry: Vec<_>=base.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Assign {variable,value}=s {if variable.starts_with("@@") {Some((variable.clone(),value.clone()))} else {None}} else {None}).collect();assert_eq!(carry.len(),14);
        let before=d.state.flags.clone();d.choose(answer).unwrap();until(&mut d,|d|d.gate==Gate::Finished);
        assert_eq!(d.state.flags.get("@渚シナリオをクリアした"),Some(&1));
        for (target,value) in &carry {if answer==0 {assert_eq!(d.state.flags.get(target),Some(&value.get(&before)));} else {assert_eq!(d.state.flags.get(target),before.get(target));}}
        let saved=d.snapshot();d.restore(saved.clone(),&id).unwrap();assert_eq!(d.snapshot(),saved);
        println!("MAY14_CARRY_ANSWER {answer}");
    }
    for (id,name) in [("chapter31.tomoyo.05090490","may14-tomoyo-credits"),("chapter31.nagisa.18149930","may14-nagisa-credits")] {
        let mut d=base.clone();d.seek(id).unwrap();until(&mut d,|d|d.state.effects.route_credits.is_some());export_old(&d,d.snapshot(),name);
        if id.contains("tomoyo") {until(&mut d,|d|d.state.effects.light_gain.is_some());assert_eq!(d.state.effects.light_gain_resource.as_deref(),Some("SHGET02"));let saved=d.snapshot();let id=d.state.message.clone().unwrap();d.restore(saved.clone(),&id).unwrap();assert_eq!(d.snapshot(),saved);export_old(&d,saved,"may14-work-light");}
    }
}
