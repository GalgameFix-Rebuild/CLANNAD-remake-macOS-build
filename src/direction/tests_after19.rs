use super::*;
use std::collections::HashSet;
const OLD_END: usize = 171994;
fn base() -> Director { Director::parse(&test_fixture("opening-after19-complete-v5.json")).unwrap() }
fn tick(d: &mut Director) -> Vec<Cue> {
    match d.gate {
        Gate::Message => d.advance(),
        Gate::Time { until_ms, .. } => d.tick(until_ms.saturating_sub(d.now_ms)),
        Gate::Ready => d.pump(),
        ref g => panic!("Unexpected {g:?}"),
    }
}
fn until(d: &mut Director, test: impl Fn(&Director) -> bool) {
    for _ in 0..5000 { if test(d) { return; } tick(d); }
    panic!("Missing Tuesday state {:?}", d.state.message)
}
fn export(d: &Director, name: &str) { export_pending(d, &d.snapshot(), name); }
fn export_pending(d: &Director, pending: &PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_AFTER19_SAVES") {
        let path = std::path::Path::new(&folder); std::fs::create_dir_all(path).unwrap();
        let id = d.state.message.as_deref().unwrap_or("fantasy.01007910");
        let mut e = crate::story::Engine::parse(&test_story_fixture("opening-after19-complete-v5.json")).unwrap();
        e.seek(id).unwrap(); let mut s = e.snapshot(); s.direction = Some(d.snapshot()); s.direction_pending = Some(pending.clone()); s.review = true;
        crate::persistence::write_snapshot(&path.join(format!("{name}.json")), &s).unwrap();
    }
}
#[test]
fn after19_seven_profiles_and_24_inherited_paths_keep_flags_through_rainy_tuesday() {
    let base=base();println!("AFTER19_FINGERPRINT {}",base.fingerprint);
    let e=crate::story::Engine::parse(&test_story_fixture("opening-after19-complete-v5.json")).unwrap();assert!(e.validate_reachable());base.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();
    let needed:HashSet<_>=base.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),64);
    let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after11-review-profiles.json")).unwrap();assert_eq!(profiles.len(),7);
    let mut covered=HashSet::new();let mut verifier=base.clone();let mut paths=0;
    for (index,profile) in profiles.into_iter().enumerate() {
        assert!(profile.after_story_unlocked());
        for previous_choice in 0..2 {for prior_path in 0..3 {for first in 0..2 {for second in 0..2 {
            paths+=1;let mut d=base.clone();let mut seen=HashSet::new();let mut menus=0;let mut cues=d.reset_entry("after-story",profile.start_flags()).unwrap();
            for _ in 0..5000 {
                for cue in cues {if let Cue::Message(id)=cue {if needed.contains(&id) {
                    let fresh=covered.insert(id.clone());seen.insert(id.clone());assert_eq!(d.state.date,"After Story · 5月11日");
                    if fresh {let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}
                }}}
                if d.gate==Gate::Finished {break;}
                cues=if d.gate==Gate::Choice {
                    menus+=1;let id=d.state.message.clone().unwrap();
                    d.choose(match id.as_str(){"after-story.19012370"=>previous_choice,"after-story.19015810"=>usize::from(prior_path!=0),"after-story.19016140"=>usize::from(prior_path==2),"after-story.19019730"=>first,"after-story.19021420"=>second,_=>panic!("Unexpected menu {id}")}).unwrap()
                }else{tick(&mut d)};
            }
            assert_eq!(menus,if prior_path==0{4}else{5});assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state.message.as_deref(),Some("after-story.19023490"));assert_eq!(seen,needed);
            assert_eq!(d.state.flags.get("@同棲編・不能疑惑好きに思わせておいた").copied().unwrap_or(0),first as i32);
            assert_eq!(d.state.flags.get("@同棲編・パンツ取ろうとした").copied().unwrap_or(0),previous_choice as i32);
            assert_eq!(d.state.flags.get("@同棲編・渚にエッチなことさせようとした").copied().unwrap_or(0),i32::from(prior_path==1));assert!(!d.state.date_visible());
            if index==0&&previous_choice==0&&prior_path==0 {export(&d,&format!("after19-first-{first}-second-{second}-finished"));}
        }}}}
    }
    assert_eq!(paths,168);assert_eq!(covered,needed);
}
#[test]
fn after19_previous_save_continues_to_rainy_tuesday_and_true_ending_stays_closed() {
    let old=Director::parse(&test_fixture("opening-after18-complete-v5.json")).unwrap();let mut previous=old.clone();let mut d=base();let id="after-story.19022840";
    previous.seek(id).unwrap();let live=previous.snapshot();d.restore(live.clone(),id).unwrap();assert_eq!(d.state,live.state);export(&previous,"after19-old-live-opening");
    until(&mut previous,|d|d.gate==Gate::Finished);let saved=previous.snapshot();export_pending(&previous,&live,"after19-old-finished-opening");d.restore(saved.clone(),id).unwrap();assert_eq!(d.gate,Gate::Ready);assert_eq!(d.state,saved.state);
    until(&mut d,|d|d.state.calendar.is_some());assert_eq!(d.state.calendar.as_ref().unwrap().id,"B0511");until(&mut d,|d|d.is_message()&&d.state.message.as_deref()==Some("after-story.19022860"));assert_eq!(d.state.resource,"BG048");assert_eq!(d.state.flags.get("@日付曜日"),Some(&2));assert!(d.state.date_visible());
    previous=old;previous.seek("misae.10027710").unwrap();until(&mut previous,|d|d.gate==Gate::Finished);let saved=previous.snapshot();d.restore(saved.clone(),"misae.10027710").unwrap();assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state,saved.state);
}
#[test]
fn after19_tuesday_parking_calendar_weather_tones_and_engine_clock_restore() {
    let mut d=base();d.seek_calendar("B0511").unwrap();d.tick(1370);let c=d.state.calendar.as_ref().unwrap();assert_eq!(c.label,"5月11日（周二）");assert_eq!(c.illustration,"SCLBP07");let id=d.state.message.clone().unwrap();let saved=d.snapshot();d.restore(saved.clone(),&id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,"after19-calendar");
    for (id,bg,sprite,tone) in [("after-story.19022860","BG048",None,0),("after-story.19023080","BG049C",Some("CGYS15H"),2),("after-story.19023120","BG049C",Some("CGYS17H"),2),("after-story.19023160","BG049R",None,2),("after-story.19023260","BG048C",Some("CGYS10"),0),("after-story.19023330","BG044N1",Some("CGNG30A"),0)] {
        d.seek(id).unwrap();assert_eq!(d.state.resource,bg);assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),tone);if let Some(sprite)=sprite {assert!(d.state.portraits.iter().any(|p|p==sprite));}let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,id);
    }
    d.seek("after-story.19022970").unwrap();d.tick(743);let engine=d.state.effects.ambient.get(&0).unwrap();assert_eq!(engine.resource.as_deref(),Some("ENGINE"));assert!(!engine.looping);let saved=d.snapshot();d.restore(saved.clone(),"after-story.19022970").unwrap();assert_eq!(d.snapshot(),saved);export(&d,"after19-engine-driving");
    d.seek("after-story.19023050").unwrap();let engine=d.state.effects.ambient.get(&0).unwrap();assert_eq!(engine.fade_to,0.);assert_eq!(engine.fade_duration_ms,100);let saved=d.snapshot();d.restore(saved.clone(),"after-story.19023050").unwrap();assert_eq!(d.snapshot(),saved);
}
