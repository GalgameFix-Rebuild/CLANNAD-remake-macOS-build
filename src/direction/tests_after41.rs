use super::*;
use std::collections::{HashSet,HashMap};
const OLD_END:usize=182881;
const OLD_MESSAGES:usize=91990;
fn base()->Director{Director::parse(&test_fixture("opening-after41-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER41_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after41-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
 }
}
fn prefix(b:&Director,p:&crate::profile::Progress,choices:Option<&[usize]>)->(Director,Vec<usize>){
 let mut d=b.clone();d.reset_entry("after-story",p.start_flags()).unwrap();let mut used=Vec::new();
 for _ in 0..20000{if d.cursor>=OLD_END{assert!(d.cursor<d.score.steps.len());if let Some(c)=choices{assert_eq!(used,c);}return(d,used);}if d.gate==Gate::Choice{let option=choices.map_or(0,|c|c[used.len()]);used.push(option);d.choose(option).unwrap();}else{tick(&mut d);}}
 panic!("Autumn winter opening missing");
}
#[derive(serde::Deserialize)]struct Witnesses{witnesses:Vec<Witness>}
#[derive(serde::Deserialize)]struct Witness{profile_index:usize,choices:Vec<usize>,inherited_flags:HashMap<String,i32>,light:i32}
#[test]
fn after41_nine_existing_prefixes_all_25_snapshots_and_original_room_states(){
 let b=base();println!("AFTER41_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after41-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),25);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after34-review-profiles.json")).unwrap();let witnesses:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after40-prefix-witnesses.json")).unwrap();assert_eq!(witnesses.witnesses.len(),9);let mut verifier=b.clone();let(mut covered,mut restored,mut profiles_seen)=(HashSet::new(),HashSet::new(),HashSet::new());let mut paths=0;
 for w in witnesses.witnesses{let p=&profiles[w.profile_index];assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));assert!(profiles_seen.insert(w.profile_index));let(mut d,_)=prefix(&b,p,Some(&w.choices));for(k,v)in w.inherited_flags{assert_eq!(v,0);assert_eq!(d.state.flags.get(&k).copied().unwrap_or(0),v);}assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);let mut seen=HashSet::new();let mut cues=Vec::new();let mut finished=false;
  for _ in 0..1000{
   for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
   if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 秋冬的日常");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());assert!(d.state.return_stack.is_empty());assert!(d.state.portraits.is_empty());if d.is_message()&&restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}if d.is_message(){let expected=match id.as_str(){"after-story.19061020"=>Some("BG144"),"after-story.19061040"=>Some("BG044"),"after-story.19061060"=>Some("BG244"),"after-story.19061140"=>Some("BG235"),"after-story.19061220"=>Some("BG244AT"),_=>None};if let Some(r)=expected{assert_eq!(d.state.resource,r);}}}}
   if d.gate==Gate::Finished{finished=true;paths+=1;assert_eq!(d.state.message.as_deref(),Some("after-story.19061260"));assert_eq!(seen,needed);assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));if paths==1{export(&d,"after41-finished");}break;}
   assert_ne!(d.gate,Gate::Choice);cues=tick(&mut d);
  }
  assert!(finished);
 }
 assert_eq!(paths,9);assert_eq!(covered,needed);assert_eq!(restored,needed);assert_eq!(profiles_seen.len(),9);println!("AFTER41_PATHS {paths} RESTORED {}",restored.len());
}
#[test]
fn after41_summer_close_saves_resume_and_prior_bad_ending_stays_finished(){
 let old=Director::parse(&test_fixture("opening-after40-complete-v5.json")).unwrap();let mut new=base();let id="after-story.19061010";let mut d=old.clone();d.seek(id).unwrap();let live=d.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&d,"after41-old-live");for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19061020"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19061020"));assert_eq!(new.state.resource,"BG144");
 for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();assert_eq!(saved.state.message.as_deref(),Some(id));export_pending(&d,&live,"after41-old-finished");new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19061020"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19061020"));assert_eq!(new.state.resource,"BG144");
 let mut bad=old;bad.seek("after-story.19055830").unwrap();let live=bad.snapshot();for _ in 0..1000{if bad.gate==Gate::Finished{break;}tick(&mut bad);}assert_eq!(bad.gate,Gate::Finished);let saved=bad.snapshot();export_pending(&bad,&live,"after41-old-bad");new.restore(saved.clone(),"after-story.19055830").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);
}
#[test]
fn after41_three_winter_backgrounds_restore_without_added_portraits(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after41-complete-v5.json")).unwrap();let nodes=&e.story.nodes[OLD_MESSAGES..];for resource in ["BG235","BG244","BG244AT"]{let n=nodes.iter().find(|n|n.background==resource).unwrap();d.seek(&n.id).unwrap();assert_eq!(d.state.resource,resource);assert!(d.state.portraits.is_empty());let saved=d.snapshot();d.restore(saved.clone(),&n.id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,&format!("after41-art-{resource}"));}
}
