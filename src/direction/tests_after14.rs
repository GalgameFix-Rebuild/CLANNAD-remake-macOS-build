use super::*;
use std::collections::HashSet;
const OLD_END: usize = 170181;
fn base() -> Director { Director::parse(&test_fixture("opening-after14-complete-v5.json")).unwrap() }
fn tick(d: &mut Director) -> Vec<Cue> {
    match d.gate {
        Gate::Message => d.advance(),
        Gate::Time { until_ms, .. } => d.tick(until_ms.saturating_sub(d.now_ms)),
        Gate::Ready => d.pump(),
        ref g => panic!("Unexpected {g:?}"),
    }
}
fn until(d: &mut Director, test: impl Fn(&Director) -> bool) {
    for _ in 0..3500 { if test(d) { return; } tick(d); }
    panic!("Missing workday state {:?}", d.state.message)
}
fn export(d: &Director, name: &str) { export_pending(d, &d.snapshot(), name); }
fn export_pending(d: &Director, pending: &PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_AFTER14_SAVES") {
        let path = std::path::Path::new(&folder); std::fs::create_dir_all(path).unwrap();
        let id = d.state.message.as_deref().unwrap_or("fantasy.01007910");
        let mut e = crate::story::Engine::parse(&test_story_fixture("opening-after14-complete-v5.json")).unwrap();
        e.seek(id).unwrap(); let mut s = e.snapshot(); s.direction = Some(d.snapshot()); s.direction_pending = Some(pending.clone()); s.review = true;
        crate::persistence::write_snapshot(&path.join(format!("{name}.json")), &s).unwrap();
    }
}
#[test]
fn after14_seven_profiles_previous_choice_and_three_new_paths_cover_all_317_messages() {
    let base = base(); println!("AFTER14_FINGERPRINT {}", base.fingerprint);
    let e = crate::story::Engine::parse(&test_story_fixture("opening-after14-complete-v5.json")).unwrap();
    assert!(e.validate_reachable());base.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();
    let needed:HashSet<_>=base.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),317);
    let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after11-review-profiles.json")).unwrap();assert_eq!(profiles.len(),7);
    let mut covered=HashSet::new();let mut verifier=base.clone();
    for (index,profile) in profiles.into_iter().enumerate() {
        assert!(profile.after_story_unlocked());
        for previous_choice in 0..2 {for path in 0..3 {
            let mut d=base.clone();let mut seen=HashSet::new();let mut menus=0;let mut cues=d.reset_entry("after-story",profile.start_flags()).unwrap();
            for _ in 0..3500 {
                for cue in cues {if let Cue::Message(id)=cue {if needed.contains(&id) {
                    let first=covered.insert(id.clone());seen.insert(id.clone());assert_eq!(d.state.date,"After Story · 5月6日");
                    if first {let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}
                }}}
                if d.gate==Gate::Finished {break;}
                cues=if d.gate==Gate::Choice {
                    menus+=1;let id=d.state.message.clone().unwrap();let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);
                    if index==0&&previous_choice==0&&path==1&&id!="after-story.19012370" {export(&d,if id=="after-story.19015810"{"after14-first-choice"}else{"after14-second-choice"});}
                    d.choose(match id.as_str(){"after-story.19012370"=>previous_choice,"after-story.19015810"=>usize::from(path!=0),"after-story.19016140"=>usize::from(path==2),_=>panic!("Unexpected menu {id}")}).unwrap()
                }else{tick(&mut d)};
            }
            assert_eq!(menus,if path==0{2}else{3});assert_eq!(d.gate,Gate::Finished);
            assert_eq!(d.state.message.as_deref(),Some(if path==1{"after-story.19016650"}else{"after-story.19016080"}));
            assert_eq!(seen.contains("after-story.19015860"),path==0);assert_eq!(seen.contains("after-story.19016190"),path==1);assert_eq!(seen.contains("after-story.19016590"),path==2);assert!(seen.contains("after-story.19015880"));
            assert_eq!(d.state.flags.get("@同棲編・パンツ取ろうとした").copied().unwrap_or(0),previous_choice as i32);
            assert_eq!(d.state.flags.get("@同棲編・渚にエッチなことさせようとした").copied().unwrap_or(0),i32::from(path==1));
            if index==0 {export(&d,&format!("after14-previous-{previous_choice}-path-{path}-finished"));}
        }}
    }
    assert_eq!(covered,needed);
}
#[test]
fn after14_old_finished_save_continues_to_thursday_and_true_ending_stays_closed() {
    let old=Director::parse(&test_fixture("opening-after13-complete-v5.json")).unwrap();let mut previous=old.clone();let mut d=base();
    previous.seek("after-story.19013300").unwrap();let live=previous.snapshot();d.restore(live.clone(),"after-story.19013300").unwrap();assert_eq!(d.state,live.state);export(&previous,"after14-old-live-opening");
    until(&mut previous,|d|d.gate==Gate::Finished);let saved=previous.snapshot();export_pending(&previous,&live,"after14-old-finished-opening");d.restore(saved.clone(),"after-story.19013300").unwrap();assert_eq!(d.gate,Gate::Ready);assert_eq!(d.state,saved.state);
    until(&mut d,|d|d.state.calendar.is_some());assert_eq!(d.state.calendar.as_ref().unwrap().id,"B0506");until(&mut d,|d|d.is_message()&&d.state.message.as_deref()==Some("after-story.19013320"));assert_eq!(d.state.resource,"BG044N1H");assert!(d.state.date_visible());
    previous=old;previous.seek("misae.10027710").unwrap();until(&mut previous,|d|d.gate==Gate::Finished);let saved=previous.snapshot();d.restore(saved.clone(),"misae.10027710").unwrap();assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state,saved.state);
}
#[test]
fn after14_calendar_office_street_sunset_and_engine_clock_restore() {
    let mut d=base();d.seek_calendar("B0506").unwrap();d.tick(1370);let id=d.state.message.clone().unwrap();let saved=d.snapshot();d.restore(saved.clone(),&id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,"after14-calendar");
    for (id,bg,tone) in [("after-story.19013420","BG044N1H",0),("after-story.19013600","BG048",0),("after-story.19015000","BG049B",0),("after-story.19015280","BG044Y",7),("after-story.19015500","BG044N1",0)] {
        d.seek(id).unwrap();assert_eq!(d.state.resource,bg);assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),tone);let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,id);
    }
    d.seek("after-story.19013850").unwrap();let engine=d.state.effects.ambient.get(&0).unwrap();assert_eq!(engine.resource.as_deref(),Some("ENGINE"));assert!(!engine.looping);let saved=d.snapshot();d.restore(saved.clone(),"after-story.19013850").unwrap();assert_eq!(d.snapshot(),saved);export(&d,"after14-engine-driving");
    let mut invalid=saved;invalid.state.effects.ambient.get_mut(&0).unwrap().looping=true;assert!(d.restore(invalid,"after-story.19013850").is_err());
    d.seek("after-story.19014050").unwrap();let engine=d.state.effects.ambient.get(&0).unwrap();assert_eq!(engine.fade_to,0.);assert_eq!(engine.fade_duration_ms,100);
}
