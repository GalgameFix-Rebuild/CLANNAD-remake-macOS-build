use super::*;
use std::collections::HashSet;
const OLD_END: usize = 170796;
fn base() -> Director { Director::parse(&test_fixture("opening-after15-complete-v5.json")).unwrap() }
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
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_AFTER15_SAVES") {
        let path = std::path::Path::new(&folder); std::fs::create_dir_all(path).unwrap();
        let id = d.state.message.as_deref().unwrap_or("fantasy.01007910");
        let mut e = crate::story::Engine::parse(&test_story_fixture("opening-after15-complete-v5.json")).unwrap();
        e.seek(id).unwrap(); let mut s = e.snapshot(); s.direction = Some(d.snapshot()); s.direction_pending = Some(pending.clone()); s.review = true;
        crate::persistence::write_snapshot(&path.join(format!("{name}.json")), &s).unwrap();
    }
}
#[test]
fn after15_seven_profiles_and_all_prior_choices_preserve_flags_through_117_messages() {
    let base = base(); println!("AFTER15_FINGERPRINT {}", base.fingerprint);
    let e = crate::story::Engine::parse(&test_story_fixture("opening-after15-complete-v5.json")).unwrap();
    assert!(e.validate_reachable());base.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();
    let needed:HashSet<_>=base.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),117);
    let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after11-review-profiles.json")).unwrap();assert_eq!(profiles.len(),7);
    let mut covered=HashSet::new();let mut verifier=base.clone();
    for (index,profile) in profiles.into_iter().enumerate() {
        assert!(profile.after_story_unlocked());
        for previous_choice in 0..2 {for path in 0..3 {
            let mut d=base.clone();let mut seen=HashSet::new();let mut menus=0;let mut cues=d.reset_entry("after-story",profile.start_flags()).unwrap();
            for _ in 0..3500 {
                for cue in cues {if let Cue::Message(id)=cue {if needed.contains(&id) {
                    let first=covered.insert(id.clone());seen.insert(id.clone());assert_eq!(d.state.date,"After Story · 5月7日");
                    if first {let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}
                }}}
                if d.gate==Gate::Finished {break;}
                cues=if d.gate==Gate::Choice {
                    menus+=1;let id=d.state.message.clone().unwrap();
                    d.choose(match id.as_str(){"after-story.19012370"=>previous_choice,"after-story.19015810"=>usize::from(path!=0),"after-story.19016140"=>usize::from(path==2),_=>panic!("Unexpected menu {id}")}).unwrap()
                }else{tick(&mut d)};
            }
            assert_eq!(menus,if path==0{2}else{3});assert_eq!(d.gate,Gate::Finished);
            assert_eq!(d.state.message.as_deref(),Some("after-story.19017830"));
            assert_eq!(seen,needed);
            assert_eq!(d.state.flags.get("@同棲編・パンツ取ろうとした").copied().unwrap_or(0),previous_choice as i32);
            assert_eq!(d.state.flags.get("@同棲編・渚にエッチなことさせようとした").copied().unwrap_or(0),i32::from(path==1));
            if index==0 {export(&d,&format!("after15-previous-{previous_choice}-path-{path}-finished"));}
        }}
    }
    assert_eq!(covered,needed);
}
#[test]
fn after15_both_original_day_ending_saves_continue_to_friday_and_keep_actual_pending_state() {
    let old=Director::parse(&test_fixture("opening-after14-complete-v5.json")).unwrap();let mut d=base();
    for id in ["after-story.19016080","after-story.19016650"] {
        let mut previous=old.clone();previous.seek(id).unwrap();let live=previous.snapshot();
        d.restore(live.clone(),id).unwrap();assert_eq!(d.state,live.state);export(&previous,&format!("after15-old-live-{id}"));
        until(&mut previous,|d|d.gate==Gate::Finished);let saved=previous.snapshot();export_pending(&previous,&live,&format!("after15-old-finished-{id}"));
        d.restore(saved.clone(),id).unwrap();assert_eq!(d.gate,Gate::Ready);assert_eq!(d.state,saved.state);
        until(&mut d,|d|d.state.calendar.is_some());assert_eq!(d.state.calendar.as_ref().unwrap().id,"B0507");
        until(&mut d,|d|d.is_message()&&d.state.message.as_deref()==Some("after-story.19016670"));assert_eq!(d.state.resource,"BG044N1H");assert!(d.state.date_visible());
    }
    let mut previous=old;previous.seek("misae.10027710").unwrap();until(&mut previous,|d|d.gate==Gate::Finished);let saved=previous.snapshot();d.restore(saved.clone(),"misae.10027710").unwrap();assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state,saved.state);
}
#[test]
fn after15_friday_calendar_apartment_sunset_and_lights_out_restore() {
    let mut d=base();d.seek_calendar("B0507").unwrap();d.tick(1370);let id=d.state.message.clone().unwrap();let saved=d.snapshot();d.restore(saved.clone(),&id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,"after15-calendar");
    for (id,bg,tone) in [("after-story.19016670","BG044N1H",0),("after-story.19017400","BG041Y",0),("after-story.19017500","BG044Y",7),("after-story.19017700","BG044N1",0),("after-story.19017820","BG044N2",0)] {
        d.seek(id).unwrap();assert_eq!(d.state.resource,bg);assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),tone);let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,id);
    }
}
