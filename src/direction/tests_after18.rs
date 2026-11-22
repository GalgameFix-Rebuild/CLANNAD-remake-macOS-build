use super::*;
use std::collections::HashSet;
const OLD_END: usize = 171955;
fn base() -> Director { Director::parse(&test_fixture("opening-after18-complete-v5.json")).unwrap() }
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
    panic!("Missing Monday state {:?}", d.state.message)
}
fn export(d: &Director, name: &str) { export_pending(d, &d.snapshot(), name); }
fn export_pending(d: &Director, pending: &PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_AFTER18_SAVES") {
        let path = std::path::Path::new(&folder); std::fs::create_dir_all(path).unwrap();
        let id = d.state.message.as_deref().unwrap_or("fantasy.01007910");
        let mut e = crate::story::Engine::parse(&test_story_fixture("opening-after18-complete-v5.json")).unwrap();
        e.seek(id).unwrap(); let mut s = e.snapshot(); s.direction = Some(d.snapshot()); s.direction_pending = Some(pending.clone()); s.review = true;
        crate::persistence::write_snapshot(&path.join(format!("{name}.json")), &s).unwrap();
    }
}
#[test]
fn after18_seven_profiles_and_24_inherited_paths_keep_flags_through_monday() {
    let base=base();println!("AFTER18_FINGERPRINT {}",base.fingerprint);
    let e=crate::story::Engine::parse(&test_story_fixture("opening-after18-complete-v5.json")).unwrap();assert!(e.validate_reachable());base.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();
    let needed:HashSet<_>=base.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),11);
    let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after11-review-profiles.json")).unwrap();assert_eq!(profiles.len(),7);
    let mut covered=HashSet::new();let mut verifier=base.clone();let mut paths=0;
    for (index,profile) in profiles.into_iter().enumerate() {
        assert!(profile.after_story_unlocked());
        for previous_choice in 0..2 {for prior_path in 0..3 {for first in 0..2 {for second in 0..2 {
            paths+=1;let mut d=base.clone();let mut seen=HashSet::new();let mut menus=0;let mut cues=d.reset_entry("after-story",profile.start_flags()).unwrap();
            for _ in 0..5000 {
                for cue in cues {if let Cue::Message(id)=cue {if needed.contains(&id) {
                    let fresh=covered.insert(id.clone());seen.insert(id.clone());assert_eq!(d.state.date,"After Story · 5月10日");
                    if fresh {let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}
                }}}
                if d.gate==Gate::Finished {break;}
                cues=if d.gate==Gate::Choice {
                    menus+=1;let id=d.state.message.clone().unwrap();
                    d.choose(match id.as_str(){"after-story.19012370"=>previous_choice,"after-story.19015810"=>usize::from(prior_path!=0),"after-story.19016140"=>usize::from(prior_path==2),"after-story.19019730"=>first,"after-story.19021420"=>second,_=>panic!("Unexpected menu {id}")}).unwrap()
                }else{tick(&mut d)};
            }
            assert_eq!(menus,if prior_path==0{4}else{5});assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state.message.as_deref(),Some("after-story.19022840"));assert_eq!(seen,needed);
            assert_eq!(d.state.flags.get("@同棲編・不能疑惑好きに思わせておいた").copied().unwrap_or(0),first as i32);
            assert_eq!(d.state.flags.get("@同棲編・パンツ取ろうとした").copied().unwrap_or(0),previous_choice as i32);
            assert_eq!(d.state.flags.get("@同棲編・渚にエッチなことさせようとした").copied().unwrap_or(0),i32::from(prior_path==1));assert!(!d.state.date_visible());
            if index==0&&previous_choice==0&&prior_path==0 {export(&d,&format!("after18-first-{first}-second-{second}-finished"));}
        }}}}
    }
    assert_eq!(paths,168);assert_eq!(covered,needed);
}
#[test]
fn after18_both_previous_final_saves_continue_and_true_ending_stays_closed() {
    let old=Director::parse(&test_fixture("opening-after17-complete-v5.json")).unwrap();let mut d=base();
    for id in ["after-story.19022280","after-story.19022720"] {
        let mut previous=old.clone();previous.seek(id).unwrap();let live=previous.snapshot();d.restore(live.clone(),id).unwrap();assert_eq!(d.state,live.state);export(&previous,&format!("after18-old-{id}-live-opening"));
        until(&mut previous,|d|d.gate==Gate::Finished);let saved=previous.snapshot();export_pending(&previous,&live,&format!("after18-old-{id}-finished-opening"));d.restore(saved.clone(),id).unwrap();assert_eq!(d.gate,Gate::Ready);assert_eq!(d.state,saved.state);
        until(&mut d,|d|d.state.calendar.is_some());assert_eq!(d.state.calendar.as_ref().unwrap().id,"B0510");until(&mut d,|d|d.is_message()&&d.state.message.as_deref()==Some("after-story.19022740"));assert_eq!(d.state.resource,"KURO");assert_eq!(d.state.flags.get("@日付曜日"),Some(&1));assert!(!d.state.date_visible());
        until(&mut d,|d|d.is_message()&&d.state.message.as_deref()==Some("after-story.19022750"));assert_eq!(d.state.resource,"BG048");assert!(d.state.date_visible());
    }
    let mut previous=old;previous.seek("misae.10027710").unwrap();until(&mut previous,|d|d.gate==Gate::Finished);let saved=previous.snapshot();d.restore(saved.clone(),"misae.10027710").unwrap();assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state,saved.state);
}
#[test]
fn after18_monday_calendar_office_and_invoice_expressions_restore() {
    let mut d=base();d.seek_calendar("B0510").unwrap();d.tick(1370);let c=d.state.calendar.as_ref().unwrap();assert_eq!(c.label,"5月10日（周一）");assert_eq!(c.illustration,"SCLBP00");let id=d.state.message.clone().unwrap();let saved=d.snapshot();d.restore(saved.clone(),&id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,"after18-calendar");
    for (id,bg,sprite) in [("after-story.19022740","KURO",None),("after-story.19022790","BG048",Some("CGYS17")),("after-story.19022840","BG048",Some("CGYS10"))] {
        d.seek(id).unwrap();assert_eq!(d.state.resource,bg);if let Some(sprite)=sprite {assert!(d.state.portraits.iter().any(|p|p==sprite));}let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,id);
    }
}
