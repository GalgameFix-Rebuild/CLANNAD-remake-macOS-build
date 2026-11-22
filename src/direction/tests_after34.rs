use super::*;
use std::collections::HashSet;
const OLD_END:usize=175210;
fn base()->Director{Director::parse(&test_fixture("opening-after34-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER34_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();
  let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after34-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
 }
}
fn prefix(b:&Director,p:&crate::profile::Progress,first:usize,bread:usize)->Director{
 let mut d=b.clone();d.reset_entry("after-story",p.start_flags()).unwrap();
 for _ in 0..12000{
  if d.cursor>=OLD_END{return d;}
  if d.gate==Gate::Choice{let id=d.state.message.as_deref().unwrap();d.choose(match id{"after-story.19019730"=>first,"after-story.19038580"=>bread,_=>0}).unwrap();}else{tick(&mut d);}
 }
 panic!("June entry missing");
}
fn explore(start:Director,needed:&HashSet<String>,covered:&mut HashSet<String>,restored:&mut HashSet<String>,menus:&mut HashSet<String>,effects:&mut HashSet<String>,verifier:&mut Director)->usize{
 let mut pending=vec![(start,Vec::new())];let mut paths=0;
 while let Some((mut d,mut cues))=pending.pop(){
  for _ in 0..16000{
   for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();assert_eq!(saved.state.date,"After Story · 六月的故事");assert!(!saved.state.date_visible());verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
   if d.state.effects.light_gain.is_some()&&effects.insert("light-gain".into()){let saved=d.snapshot();let id=d.state.message.clone().unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);export(&d,"after34-sanae-light-gain");}
   if let Some(id)=d.state.message.clone(){if needed.contains(&id){covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 六月的故事");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());
    if d.is_message()&&restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}
   }}
   if d.gate==Gate::Finished{paths+=1;assert_eq!(d.state.message.as_deref(),Some("after-story.19039960"));assert!(d.state.return_stack.is_empty());let light=d.state.flags.get("@光").copied().unwrap_or(0);assert!(light==7||light==8);if d.state.flags.get("@早苗シナリオをクリアした")==Some(&1){assert_eq!(light,8);}break;}
   if d.gate==Gate::Choice{
    let id=d.state.message.clone().unwrap();assert!(needed.contains(&id));let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);if menus.insert(id.clone()){export(&d,&format!("after34-menu-{id}"));}
    for option in 0..2{let mut child=d.clone();let cues=child.choose(option).unwrap();pending.push((child,cues));}break;
   }
   cues=tick(&mut d);
  }
 }
 paths
}
#[test]
fn after34_genuine_prefix_states_all_new_choices_and_separate_future_predicate(){
 let b=base();println!("AFTER34_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after34-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();
 let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),1889);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after34-review-profiles.json")).unwrap();assert_eq!(profiles.len(),9);
 let mut covered=HashSet::new();let mut restored=HashSet::new();let mut menus=HashSet::new();let mut effects=HashSet::new();let mut verifier=b.clone();let mut paths=0;
 for p in &profiles{assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));for first in 0..2{for bread in 0..2{let d=prefix(&b,p,first,bread);paths+=explore(d,&needed,&mut covered,&mut restored,&mut menus,&mut effects,&mut verifier);}}}
 let future:HashSet<String>=(561..=567).map(|n|format!("yoshino.140{n:04}0")).collect();assert_eq!(needed.difference(&covered).cloned().collect::<HashSet<_>>(),future);assert_eq!(covered.len(),1882);assert_eq!(menus.len(),5);assert_eq!(effects.len(),1);let genuine=covered.clone();
 let mut synthetic:crate::profile::Progress=serde_json::from_value(serde_json::to_value(&profiles[7]).unwrap()).unwrap();synthetic.flags.insert("@子育て編クリアした".into(),1);let mut isolated=HashSet::new();let d=prefix(&b,&synthetic,0,0);let synthetic_paths=explore(d,&needed,&mut isolated,&mut restored,&mut menus,&mut effects,&mut verifier);assert_eq!(isolated.difference(&genuine).cloned().collect::<HashSet<_>>(),future);covered.extend(isolated);assert_eq!(covered,needed);assert_eq!(restored,needed);println!("AFTER34_PATHS genuine={paths} predicate_only={synthetic_paths} restored={}",restored.len());
 let mut normal=crate::profile::Progress::default();let d=prefix(&b,&profiles[7],0,0);normal.observe(&d.state.flags,b.persistent_flags());assert_ne!(normal.flags.get("@子育て編クリアした"),Some(&1));
}
#[test]
fn after34_both_prior_finished_saves_resume_and_real_school_ending_remains_closed(){
 let old=Director::parse(&test_fixture("opening-after33-complete-v5.json")).unwrap();let mut new=base();
 for id in ["after-story.19038770","after-story.19039750"]{
  let mut d=old.clone();d.seek(id).unwrap();let live=d.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&d,&format!("after34-old-live-{id}"));
  for _ in 0..100{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();export_pending(&d,&live,&format!("after34-old-finished-{id}"));new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);
  for _ in 0..1000{if new.is_message()&&new.state.date=="After Story · 六月的故事"{break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("sanae.13000010"));
 }
 let mut d=old;d.seek("misae.10027710").unwrap();for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}let saved=d.snapshot();new.restore(saved.clone(),"misae.10027710").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);
}
#[test]
fn after34_new_media_call_stack_parallel_messages_engine_and_return_restore(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after34-complete-v5.json")).unwrap();let ids=["FGCD01_ZH","FGCD02_ZH","FGCD03_ZH","FGCD04_ZH","FGCD05_ZH","FGCD06_ZH","FGSB03","FGSB06","BG035AY","CGSN13HE","CGSN17E","CGNG17BY","CGNG19BZ"];
 for art in ids{
  let node=e.story.nodes.iter().find(|n|n.source.as_ref().is_some_and(|s|["seen7000","seen7100"].contains(&s.scene.as_str()))&&(n.background==art||n.portraits.iter().any(|r|r==art))).unwrap();let id=&node.id;d.seek(id).unwrap();let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);assert!(!d.state.return_stack.is_empty());export(&d,id);
 }
 for id in ["yoshino.14011120","yoshino.14013060","after-story.19039960","sanae.13000010","yoshino.14005550"]{
  d.seek(id).unwrap();let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,id);
  if id=="yoshino.14005550"{let engine=d.state.effects.ambient.get(&0).unwrap();assert_eq!(engine.resource.as_deref(),Some("ENGINE"));assert!(!engine.looping);}
 }
 d.seek("after-story.19039960").unwrap();assert!(d.state.return_stack.is_empty());for _ in 0..100{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);
}
