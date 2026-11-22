use super::*;
use std::collections::{HashSet,HashMap};
const OLD_END:usize=182237;
const OLD_MESSAGES:usize=91641;
fn base()->Director{Director::parse(&test_fixture("opening-after40-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER40_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after40-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
 }
}
fn prefix(b:&Director,p:&crate::profile::Progress,choices:Option<&[usize]>)->(Director,Vec<usize>){
 let mut d=b.clone();d.reset_entry("after-story",p.start_flags()).unwrap();let mut used=Vec::new();
 for _ in 0..20000{if d.cursor>=OLD_END{assert!(d.cursor<d.score.steps.len());if let Some(c)=choices{assert_eq!(used,c);}return(d,used);}if d.gate==Gate::Choice{let option=choices.map_or(0,|c|c[used.len()]);used.push(option);d.choose(option).unwrap();}else{tick(&mut d);}}
 panic!("Akio trial opening missing");
}
#[derive(serde::Deserialize)]struct Witnesses{witnesses:Vec<Witness>}
#[derive(serde::Deserialize)]struct Witness{profile_index:usize,choices:Vec<usize>,inherited_flags:HashMap<String,i32>,light:i32}
#[test]
fn after40_nine_authored_prefixes_all_349_snapshots_and_source_tones(){
 let b=base();println!("AFTER40_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after40-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),349);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after34-review-profiles.json")).unwrap();assert_eq!(profiles.len(),9);let witnesses:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after40-prefix-witnesses.json")).unwrap();assert_eq!(witnesses.witnesses.len(),9);let mut verifier=b.clone();let(mut covered,mut restored,mut profiles_seen)=(HashSet::new(),HashSet::new(),HashSet::new());let mut paths=0;
 for w in witnesses.witnesses{let p=&profiles[w.profile_index];assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));assert!(profiles_seen.insert(w.profile_index));let(mut d,_)=prefix(&b,p,Some(&w.choices));for(k,v)in w.inherited_flags{assert_eq!(v,0);assert_eq!(d.state.flags.get(&k).copied().unwrap_or(0),v);}assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);let mut seen=HashSet::new();let mut cues=Vec::new();let mut finished=false;
  for _ in 0..5000{
   for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
   if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 秋生的考验");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());assert!(d.state.return_stack.is_empty());if d.is_message()&&restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}if d.is_message(){let tone=d.state.flags.get("@キャラ色").copied().unwrap_or(0);if d.state.resource=="BG101Y"{assert_eq!(tone,3,"{id}");}if d.state.resource=="BG138R"{assert_eq!(tone,2,"{id}");}}}}
   if d.gate==Gate::Finished{finished=true;paths+=1;assert_eq!(d.state.message.as_deref(),Some("after-story.19061010"));assert_eq!(seen,needed);assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),0);if paths==1{export(&d,"after40-finished");}break;}
   assert_ne!(d.gate,Gate::Choice);cues=tick(&mut d);
  }
  assert!(finished);
 }
 assert_eq!(paths,9);assert_eq!(covered,needed);assert_eq!(restored,needed);assert_eq!(profiles_seen.len(),9);println!("AFTER40_PATHS {paths} RESTORED {}",restored.len());
}
#[test]
fn after40_proposal_saves_resume_both_authored_bad_endings_remain_finished(){
 let old=Director::parse(&test_fixture("opening-after39-complete-v5.json")).unwrap();let mut new=base();let id="after-story.19057520";let mut d=old.clone();d.seek(id).unwrap();let live=d.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&d,"after40-old-live");for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19057530"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19057530"));assert_eq!(new.state.resource,"BG101");
 for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();assert_eq!(saved.state.message.as_deref(),Some(id));assert_eq!(saved.state.resource,"KURO");export_pending(&d,&live,"after40-old-finished");new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19057530"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19057530"));assert_eq!(new.state.resource,"BG101");
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after34-review-profiles.json")).unwrap();let prior:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after39-prefix-witnesses.json")).unwrap();let mut checked=0;
 for w in prior.witnesses{if w.inherited_flags.values().all(|v|*v==0){continue;}let mut d=old.clone();d.reset_entry("after-story",profiles[w.profile_index].start_flags()).unwrap();let mut used=0;let mut last=None;
  for _ in 0..30000{if d.gate==Gate::Finished{break;}if d.is_message()&&d.state.message.as_deref()==Some("after-story.19055830"){last=Some(d.snapshot());}if d.gate==Gate::Choice{d.choose(w.choices[used]).unwrap();used+=1;}else{tick(&mut d);}}
  assert_eq!(used,w.choices.len());assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state.message.as_deref(),Some("after-story.19055830"));let saved=d.snapshot();for(k,v)in&w.inherited_flags{assert_eq!(saved.state.flags.get(k).copied().unwrap_or(0),*v);}let no_visit=saved.state.flags.get("@同棲編・親父に会わなかった")==Some(&1);export_pending(&d,&last.unwrap(),if no_visit{"after40-old-bad-no-visit"}else{"after40-old-bad-left"});new.restore(saved.clone(),"after-story.19055830").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);assert_eq!(new.cursor,new.score.steps.len());checked+=1;
 }
 assert_eq!(checked,2);
}
#[test]
fn after40_fourteen_new_resources_restore_with_original_clothing_groups(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after40-complete-v5.json")).unwrap();let nodes=&e.story.nodes[OLD_MESSAGES..];
 for resource in ["BG101","BG101Y","BG138","BG138R","BG144N2","BG184","CGSN10AE","CGSN11AE","CGSN14A","CGSN15A","CGSN15AE","CGSN18AE","CGSN20A","CGSN21AE"]{let n=nodes.iter().find(|n|n.background==resource||n.portraits.iter().any(|r|r==resource)).unwrap();d.seek(&n.id).unwrap();assert!(d.state.resource==resource||d.state.portraits.iter().any(|r|r==resource));assert!(d.state.return_stack.is_empty());let saved=d.snapshot();d.restore(saved.clone(),&n.id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,&format!("after40-art-{resource}"));}
}
