use super::*;
use std::collections::{HashSet,HashMap};
const OLD_END:usize=184628;
const OLD_MESSAGES:usize=92870;
fn base()->Director{Director::parse(&test_fixture("opening-after45-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER45_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after45-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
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
fn after45_34_genuine_prefixes_all_51_snapshots_and_original_scene_states(){
 let b=base();println!("AFTER45_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after45-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),51);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after44-review-profiles.json")).unwrap();let witnesses:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after44-prefix-witnesses.json")).unwrap();assert_eq!(witnesses.witnesses.len(),34);let mut verifier=b.clone();let(mut covered,mut restored,mut profiles_seen)=(HashSet::new(),HashSet::new(),HashSet::new());let mut paths=0;
 for w in witnesses.witnesses{let p=&profiles[w.profile_index];assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));profiles_seen.insert(w.profile_index);let(mut d,_)=prefix(&b,p,Some(&w.choices));for(k,v)in w.inherited_flags{assert_eq!(d.state.flags.get(&k).copied().unwrap_or(0),v);}assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);let mut seen=HashSet::new();let mut cues=Vec::new();let mut finished=false;
  for _ in 0..1000{
   for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
   if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 成为家人");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());assert!(d.state.return_stack.is_empty());if d.is_message()&&restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}if d.is_message(){let expected=match id.as_str(){"after-story.19070000"|"after-story.19070050"=>Some("BG056"),"after-story.19070340"|"after-story.19070470"=>Some("BG055"),"after-story.19070480"|"after-story.19070500"=>Some("KURO"),_=>None};if let Some(r)=expected{assert_eq!(d.state.resource,r);}}}}
   if d.gate==Gate::Finished{finished=true;paths+=1;assert_eq!(d.state.message.as_deref(),Some("after-story.19070500"));assert_eq!(seen,needed);assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));if paths==1{export(&d,"after45-finished");}break;}
   assert_ne!(d.gate,Gate::Choice);cues=tick(&mut d);
  }
  assert!(finished);
 }
 assert_eq!(paths,34);assert_eq!(covered,needed);assert_eq!(restored,needed);assert_eq!(profiles_seen.len(),11);println!("AFTER45_PATHS {paths} RESTORED {}",restored.len());
}

fn reach_first(d:&mut Director){for _ in 0..1000{if d.is_message()&&d.state.message.as_deref()==Some("after-story.19070000"){assert_eq!(d.state.resource,"BG056");assert!(d.state.portraits.is_empty());return;}tick(d);}panic!("New father meeting not reached");}
fn reach_tail(d:&mut Director){for _ in 0..100{if d.state.resource=="FGNG11"&&matches!(d.gate,Gate::Time{until_ms,..}if until_ms.saturating_sub(d.now_ms)==8000){assert!(!d.state.window.shown);return;}tick(d);}panic!("Original graduation CG tail missing");}
#[test]
fn after45_graduation_live_tail_finished_saves_continue_and_bad_ending_stays_closed(){
 let old=Director::parse(&test_fixture("opening-after44-complete-v5.json")).unwrap();let mut new=base();let id="after-story.19069990";let mut d=old.clone();d.seek(id).unwrap();let live=d.snapshot();assert_eq!(d.state.resource,"BG014");export(&d,"after45-old-live");new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);assert_eq!(new.cursor,live.cursor);assert_eq!(new.gate,live.gate);new.advance();reach_tail(&mut new);let now=new.now_ms;tick(&mut new);assert_eq!(new.now_ms,now+8000);assert!(matches!(new.gate,Gate::Time{until_ms,..}if until_ms.saturating_sub(new.now_ms)==3000));let now=new.now_ms;tick(&mut new);assert_eq!(new.now_ms,now+3000);reach_first(&mut new);
 d.advance();reach_tail(&mut d);let saved_tail=d.snapshot();export_pending(&d,&live,"after45-old-tail");new.restore(saved_tail.clone(),id).unwrap();assert_eq!(new.state,saved_tail.state);assert_eq!(new.cursor,saved_tail.cursor);assert_eq!(new.gate,saved_tail.gate);reach_first(&mut new);
 for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();assert_eq!(saved.state.resource,"FGNG11");export_pending(&d,&live,"after45-old-finished");new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);reach_first(&mut new);
 let mut bad=old;bad.seek("after-story.19055830").unwrap();let live=bad.snapshot();for _ in 0..1000{if bad.gate==Gate::Finished{break;}tick(&mut bad);}assert_eq!(bad.gate,Gate::Finished);let saved=bad.snapshot();export_pending(&bad,&live,"after45-old-bad");new.restore(saved.clone(),"after-story.19055830").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);println!("AFTER45_OLD_TAIL_RESTORED 8000 3000 WINDOW_HIDDEN true");
}
#[test]
fn after45_new_spring_exterior_restores_with_reused_nagisa_portrait(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after45-complete-v5.json")).unwrap();let n=e.story.nodes[OLD_MESSAGES..].iter().find(|n|n.background=="BG055").unwrap();d.seek(&n.id).unwrap();assert_eq!(d.state.resource,"BG055");assert_eq!(d.state.portraits,vec!["CGNG10B"]);let saved=d.snapshot();d.restore(saved.clone(),&n.id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,"after45-art-BG055");
}
