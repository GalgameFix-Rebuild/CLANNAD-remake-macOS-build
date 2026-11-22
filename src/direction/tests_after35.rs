use super::*;
use std::collections::HashSet;
const OLD_END:usize=178890;
const OLD_MESSAGES:usize=89808;
fn base()->Director{Director::parse(&test_fixture("opening-after35-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER35_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after35-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
 }
}
fn prefix(b:&Director,p:&crate::profile::Progress)->Director{
 let mut d=b.clone();d.reset_entry("after-story",p.start_flags()).unwrap();
 for _ in 0..12000{if d.cursor>=OLD_END{assert!(d.cursor<d.score.steps.len());return d;}if d.gate==Gate::Choice{d.choose(0).unwrap();}else{tick(&mut d);}}
 panic!("Father-visit opening missing");
}
#[test]
fn after35_nine_genuine_profiles_three_authored_paths_and_all_542_snapshots(){
 let b=base();println!("AFTER35_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after35-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();
 let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),542);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after34-review-profiles.json")).unwrap();assert_eq!(profiles.len(),9);let mut covered=HashSet::new();let mut restored=HashSet::new();let mut menus=HashSet::new();let mut verifier=b.clone();let mut paths=0;let mut counts=Vec::new();
 for (index,p)in profiles.iter().enumerate(){assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));let start=prefix(&b,p);let light=start.state.flags.get("@光").copied().unwrap_or(0);assert!(light==7||light==8);
  for (path,(visit,strike))in [(0,0),(1,0),(1,1)].into_iter().enumerate(){paths+=1;let mut d=start.clone();let mut seen=HashSet::new();let mut cue=Vec::new();let mut chosen=0;
   for _ in 0..6000{
    for event in std::mem::take(&mut cue){if let Cue::Message(id)=event{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
    if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 拜访父亲");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());assert!(d.state.return_stack.is_empty());if d.is_message()&&restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}
    if d.gate==Gate::Finished{break;}
    cue=if d.gate==Gate::Choice{chosen+=1;let id=d.state.message.clone().unwrap();let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);if menus.insert(id.clone()){export(&d,&format!("after35-menu-{id}"));}d.choose(match id.as_str(){"after-story.19040820"=>visit,"after-story.19043950"=>strike,_=>panic!("Unexpected new menu {id}")}).unwrap()}else{tick(&mut d)};
   }
   assert_eq!(d.gate,Gate::Finished);assert_eq!(chosen,if visit==0{1}else{2});assert_eq!(d.state.message.as_deref(),Some(if visit==0{"after-story.19041570"}else if strike==0{"after-story.19044370"}else{"after-story.19045490"}));assert_eq!(d.state.flags.get("@同棲編・親父に会わなかった").copied().unwrap_or(0),i32::from(visit==0));assert_eq!(d.state.flags.get("@同棲編・親父に会ったけど途中で帰った").copied().unwrap_or(0),i32::from(visit==1&&strike==0));assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),light);assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));
   for id in &needed{let n=id.rsplit('.').next().unwrap().parse::<u32>().unwrap();let expected=n<=19040820||(visit==0&&(19040870..=19041570).contains(&n))||(visit==1&&((19041600..=19043950).contains(&n)||(strike==0&&(19044000..=19044370).contains(&n))||(strike==1&&n>=19044390)));assert_eq!(seen.contains(id),expected,"{id} path{path}");}
   if index==0{counts.push(seen.len());export(&d,&format!("after35-path-{path}-finished"));}
  }
 }
 assert_eq!(paths,27);assert_eq!(menus.len(),2);assert_eq!(covered,needed);assert_eq!(restored,needed);println!("AFTER35_PATHS {paths} COUNTS {counts:?} RESTORED {}",restored.len());
}
#[test]
fn after35_previous_june_save_continues_and_real_school_ending_stays_closed(){
 let mut old=Director::parse(&test_fixture("opening-after34-complete-v5.json")).unwrap();let mut new=base();let id="after-story.19039960";old.seek(id).unwrap();let live=old.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&old,"after35-old-live-opening");
 for _ in 0..1000{if old.gate==Gate::Finished{break;}tick(&mut old);}assert_eq!(old.gate,Gate::Finished);let saved=old.snapshot();export_pending(&old,&live,"after35-old-finished-opening");new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);
 for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19039970"){break;}tick(&mut new);}assert_eq!(new.state.resource,"BG044N1");assert!(new.state.portraits.iter().any(|p|p=="CGNG17D"));assert!(!new.state.date_visible());assert!(new.state.return_stack.is_empty());
 old.seek("misae.10027710").unwrap();for _ in 0..1000{if old.gate==Gate::Finished{break;}tick(&mut old);}let saved=old.snapshot();new.restore(saved.clone(),"misae.10027710").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);
}
#[test]
fn after35_fifteen_new_costume_variants_and_three_existing_father_poses_restore(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after35-complete-v5.json")).unwrap();let nodes=&e.story.nodes[OLD_MESSAGES..];let resources=["CGNG10D","CGNG13D","CGNG14D","CGNG16D","CGNG16DZ","CGNG17D","CGNG17DY","CGNG18D","CGNG22DZ","CGNG23D","CGNG23DZ","CGNG25D","CGNG31D","CGNG32D","CGNG33D","CGNY10","CGNY11","CGNY12"];
 for resource in resources{let n=nodes.iter().find(|n|n.portraits.iter().any(|r|r==resource)).unwrap();let id=&n.id;d.seek(id).unwrap();assert!(d.state.portraits.iter().any(|r|r==resource));assert!(!d.state.date_visible());assert!(d.state.return_stack.is_empty());let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,id);}
}
