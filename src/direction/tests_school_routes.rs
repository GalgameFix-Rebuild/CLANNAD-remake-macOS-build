use super::*;
use std::collections::{BTreeMap, HashSet};
const OLD_END: usize = 159111;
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
    panic!("Missing school route position {:?}", d.state.message);
}
fn export_old(d: &Director, pending: PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_SCHOOL_ROUTE_SAVES") {
        let folder = std::path::Path::new(&folder);
        std::fs::create_dir_all(folder).unwrap();
        let id = d.state.message.as_ref().unwrap();
        let mut engine =
            crate::story::Engine::parse(&test_story_fixture("opening-school-routes-complete-v5.json")).unwrap();
        engine.seek(id).unwrap();
        let mut slot = engine.snapshot();
        slot.direction = Some(d.snapshot());
        slot.direction_pending = Some(pending);
        crate::persistence::write_snapshot(&folder.join(format!("{name}.json")), &slot).unwrap();
    }
}
#[test]
fn school_routes_new_messages_and_art_execute_and_restore() {
    let base = Director::parse(&test_fixture("opening-school-routes-complete-v5.json")).unwrap();
    println!("SCHOOL_ROUTES_FINGERPRINT {}", base.fingerprint);
    let story =
        crate::story::Engine::parse(&test_story_fixture("opening-school-routes-complete-v5.json")).unwrap();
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
    assert_eq!(needed.len(), 4077);
    let mut paths = BTreeMap::new();
    let routes = base.score.review_routes.clone();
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
        "../../assets/art/school-routes/provenance.json"
    ))
    .unwrap()["assets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["resource"].as_str().unwrap().to_owned())
        .collect();
    let mut captured = HashSet::new();
    let mut menus = HashSet::new();
    let mut cards = HashSet::new();
    let mut verifier = base.clone();
    for route in paths.values() {
        let mut d = base.clone();
        d.state.flags = route.initial_flags.clone();
        let mut choices = route.choices.iter().copied();
        let mut cues = d.pump();
        for _ in 0..90000 {
            for c in cues {
                if let Cue::Message(id) = c {
                    if needed.contains(&id) {
                        if seen.insert(id.clone()) {
                            let saved = d.take_message_snapshot(&id).unwrap();
                            verifier.restore(saved.clone(), &id).unwrap();
                            assert_eq!(verifier.snapshot(), saved);
                        }
                    }
                }
            }
            // This foreground exists only inside two consecutive five-second fades.
            if d.cursor >= OLD_END && !captured.contains("FGSB13B") {
                if let Some(t)=&d.state.transition {
                    if t.to=="FGSB13B" {
                        let delta=(t.started_ms+t.duration_ms/4).saturating_sub(d.now_ms);
                        let mut sample=d.clone();sample.tick(delta);
                        export_old(&sample,sample.snapshot(),"school-art-FGSB13B");
                        captured.insert("FGSB13B".to_string());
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
                for resource in d.state.portraits.clone() {
                    if crate::captions::get(&resource).is_some() && cards.insert(resource.clone()) { export_old(&d,d.snapshot(),&format!("school-card-{resource}")); }
                }
                for resource in new_art.iter() {
                    let visible = d.state.resource == *resource
                        || d.state.portraits.contains(resource)
                        || (d.state.effects.light_gain.is_some()
                            && d.state.effects.light_gain_resource.as_ref() == Some(resource));
                    if visible && captured.insert(resource.clone()) {
                        export_old(&d, d.snapshot(), &format!("school-art-{resource}"));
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
    assert!(!menus.is_empty());
}

#[test]
fn school_routes_only_three_finished_saves_resume_and_twenty_endings_stay_closed() {
    let old = Director::parse(&test_fixture("opening-may18-complete-v5.json")).unwrap();
    let base = Director::parse(&test_fixture("opening-school-routes-complete-v5.json")).unwrap();
    let revision=base.score.compatible_revisions.iter().find(|r|r.fingerprint==old.fingerprint).unwrap();
    assert_eq!(revision.finished_cursors.len(),3);
    let targets=std::collections::HashMap::from([
        ("misae.10014760","misae.10014770"),
        ("kappei.11007750","kappei.11007770"),
        ("nagisa-departure.18109270","nagisa-departure.18109300"),
    ]);
    let mut closed=0;
    for id in &old.score.terminal_messages {
        let mut before=old.clone();before.seek(id).unwrap();let pending=before.snapshot();
        until(&mut before,|d|d.gate==Gate::Finished);
        export_old(&before,pending,id);
        let saved=before.snapshot();let mut now=base.clone();now.restore(saved.clone(),id).unwrap();
        assert_eq!(now.state,saved.state);assert_eq!(now.now_ms,saved.now_ms);
        if let Some(target)=targets.get(id.as_str()) {
            until(&mut now,|d|d.state.message.as_deref()!=Some(id));
            assert_eq!(now.state.message.as_deref(),Some(*target));
            let resumed=now.snapshot();now.restore(resumed.clone(),target).unwrap();assert_eq!(now.snapshot(),resumed);
            println!("SCHOOL_RESUME {id} -> {target}");
        } else {
            assert_eq!(now.gate,Gate::Finished);assert_eq!(now.cursor,base.score.steps.len());closed+=1;
            println!("SCHOOL_CLOSED {id}");
        }
    }
    assert_eq!(closed,20);
}

#[test]
fn school_routes_ending_cards_credits_and_clear_flags_restore() {
    let base=Director::parse(&test_fixture("opening-school-routes-complete-v5.json")).unwrap();
    for (id,flag,name) in [
        ("misae.10027710",Some("@美佐枝シナリオをクリアした"),"misae"),
        ("kappei.11032260",Some("@椋・勝平シナリオをクリアした"),"kappei"),
        ("yukimura-ending.09002590",Some("@幸村シナリオをクリアした"),"yukimura"),
        ("nagisa-departure.18110330",None,"nagisa-departure"),
    ] {
        let mut d=base.clone();d.seek(id).unwrap();let mut cards=std::collections::HashSet::new();let mut credits=false;
        for _ in 0..2500 {
            for r in d.state.portraits.clone() {
                if crate::captions::get(&r).is_some() && cards.insert(r.clone()) {
                    let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);
                    export_old(&d,d.snapshot(),&format!("school-card-{r}"));
                }
            }
            for c in d.state.effects.graphic_captions.clone() {
                if crate::captions::get(&c.resource).is_some() && cards.insert(c.resource.clone()) {
                    export_old(&d,d.snapshot(),&format!("school-card-{}",c.resource));
                    let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);
                }
            }
            if d.state.effects.route_credits.is_some() && !credits {
                export_old(&d,d.snapshot(),&format!("school-{name}-credits"));credits=true;
            }
            if d.gate==Gate::Finished {break;}
            next(&mut d);
        }
        assert_eq!(d.gate,Gate::Finished);
        if let Some(flag)=flag {assert_eq!(d.state.flags.get(flag),Some(&1),"{name}");if name!="kappei" { assert!(credits,"{name}"); }}
        if name=="misae" {assert_eq!(cards.len(),14);}
        if name=="kappei" {assert!(cards.contains("KAPPEI_REUNION"));}
        export_old(&d,d.snapshot(),&format!("school-{name}-finished"));
        let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);
    }
    let mut thanks=base.clone();thanks.seek("kappei.11030000").unwrap();
    until(&mut thanks,|d|d.state.effects.graphic_captions.iter().any(|c|c.resource=="KAPPEI_THANKS"));
    export_old(&thanks,thanks.snapshot(),"school-card-KAPPEI_THANKS");
}

#[test]
fn school_routes_voice_barriers_and_dark_filter_retain_source_parameters() {
    let base=Director::parse(&test_fixture("opening-school-routes-complete-v5.json")).unwrap();
    let suffix=&base.score.steps[OLD_END..];
    assert!(suffix.iter().any(|s|matches!(s,Step::VoiceWait{interruptible:false,..})));
    assert!(base.score.steps.iter().any(|s|matches!(s,Step::VoiceWait{interruptible:true,..})));
    assert!(suffix.iter().any(|s|matches!(s,Step::Scene{filter_mode,..} if filter_mode=="dark:96")));
    let mut d=base.clone();d.seek("kappei.11030000").unwrap();
    until(&mut d,|d|d.state.effects.graphic_captions.iter().any(|c|c.resource=="KAPPEI_THANKS"));
    let saved=d.snapshot();d.restore(saved.clone(),saved.state.message.as_deref().unwrap()).unwrap();assert_eq!(d.snapshot(),saved);
    let mut voice=base.clone();voice.seek("misae.10014770").unwrap();
    until(&mut voice,|d|matches!(d.gate,Gate::Time{interruptible:false,..}) && matches!(d.score.steps.get(d.cursor.saturating_sub(1)),Some(Step::VoiceWait{..})));
    let saved=voice.snapshot();assert!(voice.advance().is_empty());assert_eq!(voice.snapshot(),saved);
    voice.restore(saved.clone(),saved.state.message.as_deref().unwrap()).unwrap();assert_eq!(voice.snapshot(),saved);

}

#[test]
fn school_routes_older_finished_revisions_use_the_latest_logical_continuation() {
    let base=Director::parse(&test_fixture("opening-school-routes-complete-v5.json")).unwrap();
    for fixture in ["opening-may02-complete-v5.json","opening-may06-complete-v5.json","opening-may17-complete-v5.json"] {
        let old=Director::parse(&test_fixture(fixture)).unwrap();
        for (id,target) in [("misae.10014760","misae.10014770"),("kappei.11007750","kappei.11007770"),("nagisa-departure.18109270","nagisa-departure.18109300")] {
            assert!(old.score.terminal_messages.contains(&id.to_string()));
            let mut d=old.clone();d.seek(id).unwrap();until(&mut d,|d|d.gate==Gate::Finished);
            let saved=d.snapshot();let mut restored=base.clone();restored.restore(saved.clone(),id).unwrap();
            assert_eq!(restored.state,saved.state);until(&mut restored,|d|d.state.message.as_deref()!=Some(id));
            assert_eq!(restored.state.message.as_deref(),Some(target),"{fixture} {id}");
        }
    }
}
