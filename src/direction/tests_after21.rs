use super::*;
use std::collections::HashSet;
const OLD_END: usize = 172310;
fn base() -> Director { Director::parse(&test_fixture("opening-after21-complete-v5.json")).unwrap() }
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
    panic!("Missing Thursday state {:?}", d.state.message)
}
fn export(d: &Director, name: &str) { export_pending(d, &d.snapshot(), name); }
fn export_pending(d: &Director, pending: &PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_AFTER21_SAVES") {
        let path = std::path::Path::new(&folder); std::fs::create_dir_all(path).unwrap();
        let id = d.state.message.as_deref().unwrap_or("fantasy.01007910");
        let mut e = crate::story::Engine::parse(&test_story_fixture("opening-after21-complete-v5.json")).unwrap();
        e.seek(id).unwrap(); let mut s = e.snapshot(); s.direction = Some(d.snapshot()); s.direction_pending = Some(pending.clone()); s.review = true;
        crate::persistence::write_snapshot(&path.join(format!("{name}.json")), &s).unwrap();
    }
}
const PLANS: [[usize;3];9] = [[0,0,0],[0,1,0],[0,1,1],[0,1,2],[0,2,0],[1,0,0],[1,0,1],[1,0,2],[2,0,0]];
#[test]
fn after21_seven_profiles_48_inherited_and_nine_authored_paths_cover_every_message() {
    let base=base();println!("AFTER21_FINGERPRINT {}",base.fingerprint);
    let e=crate::story::Engine::parse(&test_story_fixture("opening-after21-complete-v5.json")).unwrap();assert!(e.validate_reachable());base.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();
    let needed:HashSet<_>=base.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),158);
    let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after11-review-profiles.json")).unwrap();assert_eq!(profiles.len(),7);
    let mut covered=HashSet::new();let mut verifier=base.clone();let mut paths=0;let mut exported_menus=HashSet::new();
    for (index,profile) in profiles.into_iter().enumerate() {
        assert!(profile.after_story_unlocked());
        for previous_choice in 0..2 {for prior_path in 0..3 {for first in 0..2 {for second in 0..2 {for drawer in 0..2 {
            for (plan_index,plan) in PLANS.iter().enumerate() {
                paths+=1;let mut d=base.clone();let mut seen=HashSet::new();let mut menus=0;let mut new_menus=0;let mut cues=d.reset_entry("after-story",profile.start_flags()).unwrap();
                for _ in 0..5000 {
                    for cue in cues {if let Cue::Message(id)=cue {if needed.contains(&id) {
                        let fresh=covered.insert(id.clone());seen.insert(id.clone());assert_eq!(d.state.date,"After Story · 5月13日");
                        if fresh {let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}
                    }}}
                    if d.gate==Gate::Finished {break;}
                    cues=if d.gate==Gate::Choice {
                        menus+=1;let id=d.state.message.clone().unwrap();
                        let new_index=match id.as_str(){"after-story.19025250"=>Some(0),"after-story.19025330"=>Some(1),"after-story.19025730"=>Some(2),_=>None};
                        if let Some(n)=new_index {
                            new_menus+=1;assert_eq!(d.choice_options().len(),3);let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);
                            if exported_menus.insert(id.clone()){export(&d,&format!("after21-menu-{n}"));}
                            d.choose(plan[n]).unwrap()
                        } else {
                            d.choose(match id.as_str(){"after-story.19012370"=>previous_choice,"after-story.19015810"=>usize::from(prior_path!=0),"after-story.19016140"=>usize::from(prior_path==2),"after-story.19019730"=>first,"after-story.19021420"=>second,"after-story.19023950"=>drawer,_=>panic!("Unexpected menu {id}")}).unwrap()
                        }
                    }else{tick(&mut d)};
                }
                let visits_third=plan[0]==1||(plan[0]==0&&plan[1]==1);
                let expected_new=if plan[0]==2{1}else if plan[0]==0&&plan[1]==1{3}else{2};assert_eq!(new_menus,expected_new);assert_eq!(menus,(if prior_path==0{5}else{6})+expected_new);
                assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state.message.as_deref(),Some("after-story.19026510"));assert_eq!(seen.contains("after-story.19025330"),plan[0]==0);assert_eq!(seen.contains("after-story.19025730"),visits_third);
                let mock_exam=plan[0]==0&&plan[1]==0||visits_third&&plan[2]==0;let dango=visits_third&&plan[2]==1;let apron=plan[0]==2||plan[0]==0&&plan[1]==2||visits_third&&plan[2]==2;
                assert_eq!(seen.contains("after-story.19025390"),mock_exam);assert_eq!(seen.contains("after-story.19025810"),dango);assert_eq!(seen.contains("after-story.19026020"),apron);
                let founders=plan[0]==0&&plan[1]!=0;let bull=visits_third&&plan[2]==2;
                assert_eq!(d.state.flags.get("@同棲編・創立者祭までは当てた").copied().unwrap_or(0),i32::from(founders));assert_eq!(d.state.flags.get("@同棲編・先に牛追い祭りを選択した").copied().unwrap_or(0),i32::from(bull));
                assert_eq!(seen.contains("after-story.19026140"),bull);assert_eq!(seen.contains("after-story.19026190"),(dango||apron)&&!bull&&founders);assert_eq!(seen.contains("after-story.19026170"),(dango||apron)&&!bull&&!founders);
                assert_eq!(d.state.flags.get("@同棲編・タンスを漁った").copied().unwrap_or(0),drawer as i32);assert_eq!(d.state.flags.get("@同棲編・不能疑惑好きに思わせておいた").copied().unwrap_or(0),first as i32);assert_eq!(d.state.flags.get("@同棲編・パンツ取ろうとした").copied().unwrap_or(0),previous_choice as i32);assert_eq!(d.state.flags.get("@同棲編・渚にエッチなことさせようとした").copied().unwrap_or(0),i32::from(prior_path==1));assert!(!d.state.date_visible());
                if index==0&&previous_choice==0&&prior_path==0&&first==0&&second==0&&drawer==0 {export(&d,&format!("after21-menu-path-{plan_index}-finished"));}
            }
        }}}}}
    }
    assert_eq!(paths,3024);assert_eq!(covered,needed);assert_eq!(exported_menus.len(),3);
}
#[test]
fn after21_previous_save_continues_to_overtime_and_true_ending_stays_closed() {
    let old=Director::parse(&test_fixture("opening-after20-complete-v5.json")).unwrap();let mut previous=old.clone();let mut d=base();let id="after-story.19024610";
    previous.seek(id).unwrap();let live=previous.snapshot();d.restore(live.clone(),id).unwrap();assert_eq!(d.state,live.state);export(&previous,"after21-old-live-opening");
    until(&mut previous,|d|d.gate==Gate::Finished);let saved=previous.snapshot();export_pending(&previous,&live,"after21-old-finished-opening");d.restore(saved.clone(),id).unwrap();assert_eq!(d.gate,Gate::Ready);assert_eq!(d.state,saved.state);
    until(&mut d,|d|d.state.calendar.is_some());assert_eq!(d.state.calendar.as_ref().unwrap().id,"B0513");until(&mut d,|d|d.is_message()&&d.state.message.as_deref()==Some("after-story.19024630"));assert_eq!(d.state.resource,"BG048");assert_eq!(d.state.flags.get("@日付曜日"),Some(&4));assert!(d.state.date_visible());
    previous=old;previous.seek("misae.10027710").unwrap();until(&mut previous,|d|d.gate==Gate::Finished);let saved=previous.snapshot();d.restore(saved.clone(),"misae.10027710").unwrap();assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state,saved.state);
}
#[test]
fn after21_thursday_day_night_casual_work_clothes_and_engine_clock_restore() {
    let mut d=base();d.seek_calendar("B0513").unwrap();d.tick(1370);let c=d.state.calendar.as_ref().unwrap();assert_eq!(c.label,"5月13日（周四）");assert_eq!(c.illustration,"SCLBP03");let id=d.state.message.clone().unwrap();let saved=d.snapshot();d.restore(saved.clone(),&id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,"after21-calendar");
    for (id,bg,sprite,tone) in [("after-story.19024680","BG049","CGYS16H",0),("after-story.19024740","BG049","CGYS10H",0),("after-story.19025070","BG049N","CGYS12H",9),("after-story.19025090","BG048N1","CGYS12A",0),("after-story.19025120","BG048N1","CGYS16A",0),("after-story.19025200","BG044N1","CGNG18A",0)] {
        d.seek(id).unwrap();assert_eq!(d.state.resource,bg);assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),tone);assert!(d.state.portraits.iter().any(|p|p==sprite));let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,id);
    }
    d.seek("after-story.19025140").unwrap();d.tick(743);let engine=d.state.effects.ambient.get(&0).unwrap();assert_eq!(engine.resource.as_deref(),Some("ENGINE"));assert!(!engine.looping);let saved=d.snapshot();d.restore(saved.clone(),"after-story.19025140").unwrap();assert_eq!(d.snapshot(),saved);export(&d,"after21-engine-driving");
    d.seek("after-story.19025190").unwrap();let engine=d.state.effects.ambient.get(&0).unwrap();assert_eq!(engine.fade_to,0.);assert_eq!(engine.fade_duration_ms,100);let saved=d.snapshot();d.restore(saved.clone(),"after-story.19025190").unwrap();assert_eq!(d.snapshot(),saved);
}
