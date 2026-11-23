use super::*;
use std::collections::{HashSet,HashMap};
const OLD_END:usize=189877;
const OLD_MESSAGES:usize=95700;
fn base()->Director{Director::parse(&test_fixture("opening-after61-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER61_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after61-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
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
fn after61_34_genuine_prefixes_all_103_snapshots_and_original_scene_states(){
 let b=base();println!("AFTER61_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after61-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),103);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after44-review-profiles.json")).unwrap();let witnesses:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after44-prefix-witnesses.json")).unwrap();assert_eq!(witnesses.witnesses.len(),34);let mut verifier=b.clone();let(mut covered,mut restored,mut profiles_seen)=(HashSet::new(),HashSet::new(),HashSet::new());let mut paths=0;
 for w in witnesses.witnesses{for option in 0..2{let p=&profiles[w.profile_index];assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));profiles_seen.insert(w.profile_index);let mut choices=w.choices.clone();choices.push(option);let(mut d,_)=prefix(&b,p,Some(&choices));for(k,v)in &w.inherited_flags{assert_eq!(d.state.flags.get(k).copied().unwrap_or(0),*v);}let photo=d.state.flags.get("@同棲編・焼き増し条件に協力した").copied().unwrap_or(0);assert_eq!(photo,if option==0{1}else{0});assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);let mut seen=HashSet::new();let mut cues=Vec::new();let mut finished=false;let mut last_live=None;
  for _ in 0..1000{
   for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
   if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 变迁的街与圣诞礼物");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());assert!(d.state.return_stack.is_empty());if d.is_message()&&restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}if d.is_message(){let expected=match id.as_str(){"after-story.19098420"|"after-story.19098470"|"after-story.19098810"|"after-story.19099140"=>Some("KURO"),"after-story.19098500"|"after-story.19098550"|"after-story.19098570"|"after-story.19098650"|"after-story.19098670"=>Some("BG239"),"after-story.19098820"|"after-story.19099170"=>Some("BG244A"),"after-story.19099250"|"after-story.19099440"=>Some("BG244D"),_=>None};assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),0);if id=="after-story.19099440"{last_live=Some(d.snapshot());}assert_eq!(d.state.flags.get("@同棲編・焼き増し条件に協力した").copied().unwrap_or(0),photo);if let Some(r)=expected{assert_eq!(d.state.resource,r);}}}}
   if d.gate==Gate::Finished{finished=true;paths+=1;assert_eq!(d.state.message.as_deref(),Some("after-story.19099440"));assert_eq!(seen,needed);assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),0);assert_eq!(d.state.resource,"KURO");if paths<=2{export_pending(&d,last_live.as_ref().unwrap(),&format!("after61-finished-{option}"));}break;}
   assert_ne!(d.gate,Gate::Choice);cues=tick(&mut d);
  }
  assert!(finished);
 }}
 assert_eq!(paths,68);assert_eq!(covered,needed);assert_eq!(restored,needed);assert_eq!(profiles_seen.len(),11);println!("AFTER61_PATHS {paths} RESTORED {}",restored.len());
}

#[test]
fn after61_warm_vigil_saves_resume_and_prior_bad_ending_stays_finished(){
 let old=Director::parse(&test_fixture("opening-after60-complete-v5.json")).unwrap();let mut new=base();let id="after-story.19098410";let mut d=old.clone();d.seek(id).unwrap();let live=d.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&d,"after61-old-live");for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19098420"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19098420"));assert_eq!(new.state.resource,"KURO");
 for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();assert_eq!(saved.state.message.as_deref(),Some(id));export_pending(&d,&live,"after61-old-finished");new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19098420"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19098420"));assert_eq!(new.state.resource,"KURO");
 let mut bad=old;bad.seek("after-story.19055830").unwrap();let live=bad.snapshot();for _ in 0..1000{if bad.gate==Gate::Finished{break;}tick(&mut bad);}assert_eq!(bad.gate,Gate::Finished);let saved=bad.snapshot();export_pending(&bad,&live,"after61-old-bad");new.restore(saved.clone(),"after-story.19055830").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);
}
#[test]
fn after61_winter_akio_outfit_dango_removal_black_narration_and_original_final_fade(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after61-complete-v5.json")).unwrap();assert_eq!(e.story.nodes.len()-OLD_MESSAGES,103);
 for(id,resource,portrait,name)in[("after-story.19098500","BG239",None,"BG239"),("after-story.19099250","BG244D",Some("CGSN12B"),"BG244D"),("after-story.19098570","BG239",Some("CGAK26C"),"CGAK26C"),("after-story.19098650","BG239",Some("CGAK14C"),"CGAK14C"),("after-story.19098670","BG239",Some("CGAK13C"),"CGAK13C"),("after-story.19099420","BG244D",Some("CGNG22E"),"CGNG22E")]{d.seek(id).unwrap();assert_eq!(d.state.resource,resource);assert_eq!(d.state.portraits,portrait.into_iter().map(str::to_owned).collect::<Vec<_>>());export(&d,&format!("after61-art-{name}"));}
 for(id,resource)in[("after-story.19098550","BG239"),("after-story.19098810","KURO"),("after-story.19098820","BG244A"),("after-story.19099140","KURO"),("after-story.19099170","BG244A"),("after-story.19099440","BG244D")]{d.seek(id).unwrap();assert_eq!(d.state.resource,resource);let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,&format!("after61-scene-{}",id.trim_start_matches("after-story.")));}
 for id in["after-story.19098470","after-story.19098550","after-story.19098810","after-story.19099140"]{d.seek(id).unwrap();assert!(d.state.portraits.is_empty());}
 d.seek("after-story.19099440").unwrap();assert_eq!(d.state.resource,"BG244D");assert_eq!(d.state.portraits,vec!["CGNG22E"]);d.advance();assert!(matches!(d.gate,Gate::Time{until_ms,..}if until_ms-d.now_ms==2300));assert_eq!(d.state.resource,"KURO");assert!(d.state.portraits.is_empty());for _ in 0..100{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state.resource,"KURO");
}
