use super::*;
use std::collections::HashSet;
const OLD_END: usize = 174857;
fn base() -> Director { Director::parse(&test_fixture("opening-after33-complete-v5.json")).unwrap() }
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
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_AFTER33_SAVES") {
        let path = std::path::Path::new(&folder); std::fs::create_dir_all(path).unwrap();
        let id = d.state.message.as_deref().unwrap_or("fantasy.01007910");
        let mut e = crate::story::Engine::parse(&test_story_fixture("opening-after33-complete-v5.json")).unwrap();
        e.seek(id).unwrap(); let mut s = e.snapshot(); s.direction = Some(d.snapshot()); s.direction_pending = Some(pending.clone()); s.review = true;
        crate::persistence::write_snapshot(&path.join(format!("{name}.json")), &s).unwrap();
    }
}
const PLANS: [[usize;3];9] = [[0,0,0],[0,1,0],[0,1,1],[0,1,2],[0,2,0],[1,0,0],[1,0,1],[1,0,2],[2,0,0]];
#[test]
fn after33_seven_profiles_and_864_inherited_paths_keep_flags_through_all_169_messages() {
    let base=base();println!("AFTER33_FINGERPRINT {}",base.fingerprint);
    let e=crate::story::Engine::parse(&test_story_fixture("opening-after33-complete-v5.json")).unwrap();assert!(e.validate_reachable());base.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();
    let needed:HashSet<_>=base.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),169);
    let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after11-review-profiles.json")).unwrap();assert_eq!(profiles.len(),7);
    let mut covered=HashSet::new();let mut verifier=base.clone();let mut paths=0;
    for (index,profile) in profiles.into_iter().enumerate() {
        assert!(profile.after_story_unlocked());
        for previous_choice in 0..2 {for prior_path in 0..3 {for first in 0..2 {for second in 0..2 {for drawer in 0..2 {
            for (plan_index,plan) in PLANS.iter().enumerate() {
                for spider_choice in 0..2 {for bread_choice in 0..2 {paths+=1;let mut d=base.clone();let mut seen=HashSet::new();let mut menus=0;let mut cues=d.reset_entry("after-story",profile.start_flags()).unwrap();
                for _ in 0..5000 {
                    for cue in cues {if let Cue::Message(id)=cue {if needed.contains(&id) {
                        let fresh=covered.insert(id.clone());seen.insert(id.clone());assert_eq!(d.state.date,"After Story · 父亲的舞台");
                        assert!(!d.state.date_visible());
                        if fresh {let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}
                    }}}
                    if d.gate==Gate::Finished {break;}
                    cues=if d.gate==Gate::Choice {
                        menus+=1;let id=d.state.message.clone().unwrap();
                        if id=="after-story.19038580" && index==0&&previous_choice==0&&prior_path==0&&first==0&&second==0&&drawer==0&&plan_index==0&&spider_choice==0&&bread_choice==0 {let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);export(&d,"after33-bread-choice");}
                        d.choose(match id.as_str(){"after-story.19012370"=>previous_choice,"after-story.19015810"=>usize::from(prior_path!=0),"after-story.19016140"=>usize::from(prior_path==2),"after-story.19019730"=>first,"after-story.19021420"=>second,"after-story.19023950"=>drawer,"after-story.19025250"=>plan[0],"after-story.19025330"=>plan[1],"after-story.19025730"=>plan[2],"after-story.19028880"=>spider_choice,"after-story.19038580"=>bread_choice,_=>panic!("Unexpected menu {id}")}).unwrap()
                    }else{tick(&mut d)};
                }
                let visits_third=plan[0]==1||(plan[0]==0&&plan[1]==1);let prior_menus=if plan[0]==2{1}else if plan[0]==0&&plan[1]==1{3}else{2};assert_eq!(menus,(if prior_path==0{5}else{6})+prior_menus+2);
                assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state.message.as_deref(),Some(if bread_choice==0{"after-story.19038770"}else{"after-story.19039750"}));assert_eq!(seen.len(),if bread_choice==0{73}else{154});for id in &needed {let number=id.rsplit('.').next().unwrap().parse::<u32>().unwrap();let expected=number<=19038580||(bread_choice==0&&number>=19038630&&number<=19038770)||(bread_choice==1&&number>=19038790);assert_eq!(seen.contains(id),expected,"{id}");}assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),7);assert_eq!(d.state.flags.get("@同棲編・クモ入れるの反対した").copied().unwrap_or(0),spider_choice as i32);
                assert_eq!(d.state.flags.get("@同棲編・創立者祭までは当てた").copied().unwrap_or(0),i32::from(plan[0]==0&&plan[1]!=0));assert_eq!(d.state.flags.get("@同棲編・先に牛追い祭りを選択した").copied().unwrap_or(0),i32::from(visits_third&&plan[2]==2));
                assert_eq!(d.state.flags.get("@同棲編・タンスを漁った").copied().unwrap_or(0),drawer as i32);assert_eq!(d.state.flags.get("@同棲編・不能疑惑好きに思わせておいた").copied().unwrap_or(0),first as i32);assert_eq!(d.state.flags.get("@同棲編・パンツ取ろうとした").copied().unwrap_or(0),previous_choice as i32);assert_eq!(d.state.flags.get("@同棲編・渚にエッチなことさせようとした").copied().unwrap_or(0),i32::from(prior_path==1));assert!(!d.state.date_visible());
                if index==0&&previous_choice==0&&prior_path==0&&first==0&&second==0&&drawer==0&&plan_index==0 {export(&d,&format!("after33-inherited-spider-{spider_choice}-bread-{bread_choice}-finished"));}
            }}}
        }}}}}
    }
    assert_eq!(paths,12096);assert_eq!(covered,needed);
}
#[test]
fn after33_previous_save_continues_to_responsibility_and_true_ending_stays_closed() {
    let old=Director::parse(&test_fixture("opening-after32-complete-v5.json")).unwrap();let mut previous=old.clone();let mut d=base();let id="after-story.19037990";
    previous.seek(id).unwrap();let live=previous.snapshot();d.restore(live.clone(),id).unwrap();assert_eq!(d.state,live.state);export(&previous,"after33-old-live-opening");
    until(&mut previous,|d|d.gate==Gate::Finished);let saved=previous.snapshot();export_pending(&previous,&live,"after33-old-finished-opening");d.restore(saved.clone(),id).unwrap();assert_eq!(d.gate,Gate::Ready);assert_eq!(d.state,saved.state);
    until(&mut d,|d|d.is_message()&&d.state.message.as_deref()==Some("after-story.19038010"));assert_eq!(d.state.resource,"BG080");assert!(d.state.calendar.is_none());assert!(!d.state.date_visible());
    previous=old;previous.seek("misae.10027710").unwrap();until(&mut previous,|d|d.gate==Gate::Finished);let saved=previous.snapshot();d.restore(saved.clone(),"misae.10027710").unwrap();assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state,saved.state);
}
#[test]
fn after33_undated_opening_new_hand_variants_and_sunset_restore() {
    let mut d=base();
    for (id,bg,sprite,tone) in [("after-story.19038010","BG080",None,0),("after-story.19038090","BG033",Some("CGNG10B"),0),("after-story.19038280","BG033",Some("CGNG18B"),0),("after-story.19038370","BG033",Some("CGNG16BZ"),0),("after-story.19038400","BG033",Some("CGNG17BZ"),0),("after-story.19038630","BG033",Some("CGNG32B"),0),("after-story.19038770","BG033",Some("CGNG30B"),0),("after-story.19038890","BG038",Some("CGAK10E"),0),("after-story.19039140","BG038",Some("CGSN11E"),0),("after-story.19039350","BG007",Some("CGNG18BZ"),0),("after-story.19039370","BG007",Some("CGSN12HE"),0),("after-story.19039400","BG007",Some("CGAK11E"),0),("after-story.19039500","BG007",Some("CGNG16B"),0),("after-story.19039610","BG033Y",Some("CGNG33B"),4),("after-story.19039690","BG033Y",Some("CGNG16B"),4),("after-story.19039710","BG033Y",Some("CGNG32B"),4),("after-story.19039750","BG033Y",Some("CGNG33B"),4)] {
        d.seek(id).unwrap();assert_eq!(d.state.resource,bg);assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),tone);assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());if let Some(sprite)=sprite {assert!(d.state.portraits.iter().any(|p|p==sprite));}else{assert!(d.state.portraits.is_empty());}let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,id);
    }
    until(&mut d,|d|d.gate==Gate::Finished);assert_eq!(d.state.resource,"KURO");assert_eq!(d.state.flags.get("@キャラ色"),Some(&0));assert!(d.state.portraits.is_empty());
}
