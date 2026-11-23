use super::*;
use std::collections::{HashSet,HashMap};
const OLD_END:usize=190608;
const OLD_MESSAGES:usize=96139;
fn base()->Director{Director::parse(&test_fixture("opening-after66-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER66_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after66-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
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
fn after66_34_genuine_prefixes_all_74_snapshots_and_original_scene_states(){
 let b=base();println!("AFTER66_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after66-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),74);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after44-review-profiles.json")).unwrap();let witnesses:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after44-prefix-witnesses.json")).unwrap();assert_eq!(witnesses.witnesses.len(),34);let mut verifier=b.clone();let(mut covered,mut restored,mut profiles_seen)=(HashSet::new(),HashSet::new(),HashSet::new());let mut paths=0;
 for w in witnesses.witnesses{for option in 0..2{let p=&profiles[w.profile_index];assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));profiles_seen.insert(w.profile_index);let mut choices=w.choices.clone();choices.push(option);let(mut d,_)=prefix(&b,p,Some(&choices));for(k,v)in &w.inherited_flags{assert_eq!(d.state.flags.get(k).copied().unwrap_or(0),*v);}let photo=d.state.flags.get("@同棲編・焼き増し条件に協力した").copied().unwrap_or(0);assert_eq!(photo,if option==0{1}else{0});assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);let mut seen=HashSet::new();let mut cues=Vec::new();let mut finished=false;let mut last_live=None;
  for _ in 0..1000{
   for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
   if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 不愿松开的手");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());assert!(d.state.return_stack.is_empty());if d.is_message()&&restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}if d.is_message(){let expected=match id.as_str(){"after-story.19102820"|"after-story.19102880"|"after-story.19102920"|"after-story.19103040"|"after-story.19103120"=>Some("FGNG15C"),"after-story.19103130"|"after-story.19103170"=>Some("FGNG15B"),"after-story.19103180"|"after-story.19103250"=>Some("FGNG15D"),"after-story.19103260"|"after-story.19103550"=>Some("FGNG15E"),_=>None};assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),0);assert!(d.state.portraits.is_empty());if id=="after-story.19103550"{last_live=Some(d.snapshot());}assert_eq!(d.state.flags.get("@同棲編・焼き増し条件に協力した").copied().unwrap_or(0),photo);if let Some(r)=expected{assert_eq!(d.state.resource,r);}}}}
   if d.gate==Gate::Finished{finished=true;paths+=1;assert_eq!(d.state.message.as_deref(),Some("after-story.19103550"));assert_eq!(seen,needed);assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),0);assert_eq!(d.state.resource,"SIRO");if paths<=2{export_pending(&d,last_live.as_ref().unwrap(),&format!("after66-finished-{option}"));}break;}
   assert_ne!(d.gate,Gate::Choice);cues=tick(&mut d);
  }
  assert!(finished);
 }}
 assert_eq!(paths,68);assert_eq!(covered,needed);assert_eq!(restored,needed);assert_eq!(profiles_seen.len(),11);println!("AFTER66_PATHS {paths} RESTORED {}",restored.len());
}

#[test]
fn after66_first_cry_saves_resume_and_prior_bad_ending_stays_finished(){
 let old=Director::parse(&test_fixture("opening-after65-complete-v5.json")).unwrap();let mut new=base();let id="after-story.19102800";let mut d=old.clone();d.seek(id).unwrap();let live=d.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&d,"after66-old-live");for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19102820"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19102820"));assert_eq!(new.state.resource,"FGNG15C");
 for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();assert_eq!(saved.state.message.as_deref(),Some(id));export_pending(&d,&live,"after66-old-finished");new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19102820"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19102820"));assert_eq!(new.state.resource,"FGNG15C");
 let mut bad=old;bad.seek("after-story.19055830").unwrap();let live=bad.snapshot();for _ in 0..1000{if bad.gate==Gate::Finished{break;}tick(&mut bad);}assert_eq!(bad.gate,Gate::Finished);let saved=bad.snapshot();export_pending(&bad,&live,"after66-old-bad");new.restore(saved.clone(),"after-story.19055830").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);
}
#[test]
fn after66_opaque_bedside_cg_and_actual_close_hold_white_restore(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after66-complete-v5.json")).unwrap();assert_eq!(e.story.nodes.len()-OLD_MESSAGES,74);
 for(id,resource,name)in[("after-story.19103130","FGNG15B","FGNG15B"),("after-story.19103180","FGNG15D","FGNG15D")]{d.seek(id).unwrap();assert_eq!(d.state.resource,resource);assert!(d.state.portraits.is_empty());export(&d,&format!("after66-art-{name}"));}
 for(id,resource)in[("after-story.19102820","FGNG15C"),("after-story.19102880","FGNG15C"),("after-story.19102920","FGNG15C"),("after-story.19103040","FGNG15C"),("after-story.19103550","FGNG15E")]{d.seek(id).unwrap();assert_eq!(d.state.resource,resource);let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,&format!("after66-scene-{}",id.trim_start_matches("after-story.")));}
 for(before,after,resource,duration)in[("after-story.19103120","after-story.19103130","FGNG15B",1000),("after-story.19103170","after-story.19103180","FGNG15D",500),("after-story.19103250","after-story.19103260","FGNG15E",2000)]{d.seek(before).unwrap();d.advance();assert_eq!(d.state.resource,resource);assert!(d.state.window.shown);assert!(matches!(d.gate,Gate::Time{until_ms,..}if until_ms-d.now_ms==duration));let saved=d.snapshot();let mut restored=base();restored.restore(saved.clone(),before).unwrap();assert_eq!(restored.snapshot(),saved);tick(&mut restored);assert_eq!(restored.state.message.as_deref(),Some(after));}
 d.seek("after-story.19103550").unwrap();assert_eq!(d.state.resource,"FGNG15E");d.advance();
 for(duration,resource)in[(1000,"FGNG15E"),(500,"FGNG15E"),(5000,"SIRO")]{assert!(matches!(d.gate,Gate::Time{until_ms,..}if until_ms-d.now_ms==duration));assert_eq!(d.state.resource,resource);assert!(!d.state.window.shown);let saved=d.snapshot();let mut restored=base();restored.restore(saved.clone(),"after-story.19103550").unwrap();assert_eq!(restored.snapshot(),saved);tick(&mut restored);tick(&mut d);assert_eq!(restored.snapshot(),d.snapshot());}
 assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state.resource,"SIRO");assert!(d.state.portraits.is_empty());
}
#[test]
fn after66_isolated_future_light_predicate_skips_six_without_granting_progress(){
 let b=base();let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after44-review-profiles.json")).unwrap();let witnesses:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after44-prefix-witnesses.json")).unwrap();let w=witnesses.witnesses.into_iter().find(|w|w.profile_index==7).unwrap();let mut choices=w.choices;choices.push(0);let mut d=b.clone();d.reset_entry("after-story",profiles[7].start_flags()).unwrap();let mut used=0;
 for _ in 0..20000{if d.is_message()&&d.state.message.as_deref()==Some("after-story.19102800"){break;}if d.gate==Gate::Choice{d.choose(choices[used]).unwrap();used+=1;}else{tick(&mut d);}}
 assert_eq!(d.state.message.as_deref(),Some("after-story.19102800"));assert_eq!(used,choices.len());assert_eq!(d.state.flags.get("@光"),Some(&7));let genuine=d.snapshot();let mut high=d.clone();high.state.flags.insert("@光".into(),13);
 let mut seen=HashSet::new();for _ in 0..1000{if high.is_message(){let id=high.state.message.clone().unwrap();if high.cursor>=OLD_END{if id=="after-story.19102880"{export(&high,"after66-high-light-review");}seen.insert(id);}}if high.gate==Gate::Finished{break;}tick(&mut high);}
 assert_eq!(high.gate,Gate::Finished);assert_eq!(seen.len(),68);for n in [102820,102830,102840,102850,102860,102870]{assert!(!seen.contains(&format!("after-story.{}",19000000+n)));}assert!(seen.contains("after-story.19102880"));assert!(seen.contains("after-story.19103550"));assert_eq!(high.state.flags.get("@光"),Some(&13));assert_eq!(high.state.resource,"SIRO");assert_eq!(d.snapshot(),genuine);assert_eq!(profiles[7].flags.get("@光"),Some(&7));assert_ne!(high.state.flags.get("@子育て編クリアした"),Some(&1));println!("AFTER66_ISOLATED_PREDICATE 13-light68messages normal7unchanged");
}
