use super::*;
use std::collections::{HashSet,HashMap};
const OLD_END:usize=190064;
const OLD_MESSAGES:usize=95803;
fn base()->Director{Director::parse(&test_fixture("opening-after62-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER62_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after62-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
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
fn after62_34_genuine_prefixes_all_102_snapshots_and_original_scene_states(){
 let b=base();println!("AFTER62_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after62-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),102);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after44-review-profiles.json")).unwrap();let witnesses:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after44-prefix-witnesses.json")).unwrap();assert_eq!(witnesses.witnesses.len(),34);let mut verifier=b.clone();let(mut covered,mut restored,mut profiles_seen)=(HashSet::new(),HashSet::new(),HashSet::new());let mut paths=0;
 for w in witnesses.witnesses{for option in 0..2{let p=&profiles[w.profile_index];assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));profiles_seen.insert(w.profile_index);let mut choices=w.choices.clone();choices.push(option);let(mut d,_)=prefix(&b,p,Some(&choices));for(k,v)in &w.inherited_flags{assert_eq!(d.state.flags.get(k).copied().unwrap_or(0),*v);}let photo=d.state.flags.get("@同棲編・焼き増し条件に協力した").copied().unwrap_or(0);assert_eq!(photo,if option==0{1}else{0});assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);let mut seen=HashSet::new();let mut cues=Vec::new();let mut finished=false;let mut last_live=None;
  for _ in 0..1000{
   for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
   if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 新年的团聚与歌声");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());assert!(d.state.return_stack.is_empty());if d.is_message()&&restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}if d.is_message(){let expected=match id.as_str(){"after-story.19099500"|"after-story.19100460"=>Some("KURO"),"after-story.19099450"|"after-story.19099510"|"after-story.19099740"|"after-story.19100170"=>Some("BG244B"),"after-story.19100230"|"after-story.19100390"|"after-story.19100450"=>Some("BG244BN1"),_=>None};assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),0);if id=="after-story.19100460"{last_live=Some(d.snapshot());}assert_eq!(d.state.flags.get("@同棲編・焼き増し条件に協力した").copied().unwrap_or(0),photo);if let Some(r)=expected{assert_eq!(d.state.resource,r);}}}}
   if d.gate==Gate::Finished{finished=true;paths+=1;assert_eq!(d.state.message.as_deref(),Some("after-story.19100460"));assert_eq!(seen,needed);assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),0);assert_eq!(d.state.resource,"KURO");if paths<=2{export_pending(&d,last_live.as_ref().unwrap(),&format!("after62-finished-{option}"));}break;}
   assert_ne!(d.gate,Gate::Choice);cues=tick(&mut d);
  }
  assert!(finished);
 }}
 assert_eq!(paths,68);assert_eq!(covered,needed);assert_eq!(restored,needed);assert_eq!(profiles_seen.len(),11);println!("AFTER62_PATHS {paths} RESTORED {}",restored.len());
}

#[test]
fn after62_christmas_saves_resume_and_prior_bad_ending_stays_finished(){
 let old=Director::parse(&test_fixture("opening-after61-complete-v5.json")).unwrap();let mut new=base();let id="after-story.19099440";let mut d=old.clone();d.seek(id).unwrap();let live=d.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&d,"after62-old-live");for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19099450"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19099450"));assert_eq!(new.state.resource,"BG244B");
 for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();assert_eq!(saved.state.message.as_deref(),Some(id));export_pending(&d,&live,"after62-old-finished");new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19099450"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19099450"));assert_eq!(new.state.resource,"BG244B");
 let mut bad=old;bad.seek("after-story.19055830").unwrap();let live=bad.snapshot();for _ in 0..1000{if bad.gate==Gate::Finished{break;}tick(&mut bad);}assert_eq!(bad.gate,Gate::Finished);let saved=bad.snapshot();export_pending(&bad,&live,"after62-old-bad");new.restore(saved.clone(),"after-story.19055830").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);
}
#[test]
fn after62_three_dango_dark_haired_sunohara_voice_only_guests_and_night_song(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after62-complete-v5.json")).unwrap();assert_eq!(e.story.nodes.len()-OLD_MESSAGES,102);
 for(id,resource,portrait,name)in[("after-story.19099450","BG244B",None,"BG244B"),("after-story.19100230","BG244BN1",None,"BG244BN1"),("after-story.19099510","BG244B",Some("CGSH10D"),"CGSH10D"),("after-story.19100170","BG244B",Some("CGSH12D"),"CGSH12D"),("after-story.19099920","BG244B",Some("CGSH20D"),"CGSH20D"),("after-story.19100120","BG244B",Some("CGSH25D"),"CGSH25D")]{d.seek(id).unwrap();assert_eq!(d.state.resource,resource);assert_eq!(d.state.portraits,portrait.into_iter().map(str::to_owned).collect::<Vec<_>>());export(&d,&format!("after62-art-{name}"));}
 for(id,resource)in[("after-story.19099660","BG244B"),("after-story.19099680","BG244B"),("after-story.19099740","BG244B"),("after-story.19100230","BG244BN1"),("after-story.19100390","BG244BN1"),("after-story.19100460","KURO")]{d.seek(id).unwrap();assert_eq!(d.state.resource,resource);let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,&format!("after62-scene-{}",id.trim_start_matches("after-story.")));}
 for id in["after-story.19099660","after-story.19099680","after-story.19099500","after-story.19100450"]{d.seek(id).unwrap();assert!(d.state.portraits.is_empty());}
 d.seek("after-story.19099740").unwrap();let at=d.score.steps.iter().position(|s|matches!(s,Step::Message{node_id,..}if node_id=="after-story.19099740")).unwrap();assert!(d.score.steps[at-2..at].iter().any(|s|matches!(s,Step::Scene{duration_ms:0,..})));assert_eq!(d.state.portraits,vec!["CGAK15B"]);d.seek("after-story.19100390").unwrap();assert_eq!(d.state.portraits,vec!["CGNG32E"]);assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),0);d.seek("after-story.19100460").unwrap();for _ in 0..100{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state.resource,"KURO");assert!(d.state.portraits.is_empty());
}
