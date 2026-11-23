use super::*;
use std::collections::{HashSet,HashMap};
const OLD_END:usize=185742;
const OLD_MESSAGES:usize=93499;
fn base()->Director{Director::parse(&test_fixture("opening-after48-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER48_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after48-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
 }
}
fn prefix(b:&Director,p:&crate::profile::Progress,choices:Option<&[usize]>)->(Director,Vec<usize>){
 let mut d=b.clone();d.reset_entry("after-story",p.start_flags()).unwrap();let mut used=Vec::new();
 for _ in 0..20000{if d.cursor>=OLD_END{assert!(d.cursor<d.score.steps.len());if let Some(c)=choices{assert_eq!(used,c);}return(d,used);}if d.gate==Gate::Choice{let option=choices.map_or(0,|c|c[used.len()]);used.push(option);d.choose(option).unwrap();}else{tick(&mut d);}}
 panic!("Autumn winter opening missing");
}
#[derive(serde::Deserialize)]struct Witnesses{witnesses:Vec<Witness>}
#[derive(serde::Deserialize)]struct Witness{profile_index:usize,choices:Vec<usize>,inherited_flags:HashMap<String,i32>,light:i32}
const PHOTO:&str="@同棲編・焼き増し条件に協力した";
#[test]
fn after48_34_genuine_prefixes_two_source_options_all_623_snapshots(){
 let b=base();println!("AFTER48_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after48-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),623);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after44-review-profiles.json")).unwrap();let witnesses:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after44-prefix-witnesses.json")).unwrap();assert_eq!(witnesses.witnesses.len(),34);let mut verifier=b.clone();let(mut covered,mut restored,mut menus,mut endings,mut profiles_seen,mut photo_exports,mut option_exports,mut counts,mut mei_values)=(HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new());let mut paths=0;
 for w in witnesses.witnesses{let p=&profiles[w.profile_index];assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));profiles_seen.insert(w.profile_index);let(start,_)=prefix(&b,p,Some(&w.choices));for(k,v)in w.inherited_flags{assert_eq!(start.state.flags.get(&k).copied().unwrap_or(0),v);}assert_eq!(start.state.flags.get("@光").copied().unwrap_or(0),w.light);assert_eq!(start.state.flags.get(PHOTO).copied().unwrap_or(0),0);let light=w.light;let mei=start.state.flags.get("@芽衣が来ることになった").copied().unwrap_or(0);mei_values.insert(mei);let mut pending=vec![(start,Vec::new(),Vec::<usize>::new(),HashSet::<String>::new())];
  while let Some((mut d,mut cues,chosen,mut seen))=pending.pop(){let mut branched_or_finished=false;let mut last_live=None;
   for _ in 0..6000{
    for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
    if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 餐厅里的探望");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());assert!(d.state.return_stack.is_empty());if d.is_message(){if restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}if id=="after-story.19076830"||id=="after-story.19076840"{assert_eq!(d.state.resource,"SIRO");}if id=="after-story.19081420"{assert_eq!(d.state.filter_mode,"sepia");assert_eq!(d.state.resource,"BG011");}if id=="after-story.19081650"{assert_eq!(d.state.filter_mode,"none");assert_eq!(d.state.resource,"BG044AN1");}if id=="after-story.19082600"{last_live=Some(d.snapshot());}if let Some(&option)=chosen.first(){let expected=if option==0{"after-story.19077210"}else{"after-story.19077330"};if id==expected&&option_exports.insert(option){export(&d,&format!("after48-option-{option}"));}let photo=if option==0{1}else{0};let target=if photo==1{"after-story.19079730"}else{"after-story.19079820"};if id==target&&photo_exports.insert(photo){assert_eq!(d.state.flags.get(PHOTO).copied().unwrap_or(0),photo);export(&d,&format!("after48-photo-{photo}"));}}}}}
    if d.gate==Gate::Finished{branched_or_finished=true;paths+=1;assert_eq!(chosen.len(),1);let option=chosen[0];assert_eq!(d.state.message.as_deref(),Some("after-story.19082600"));assert_eq!(seen.contains("after-story.19077210"),option==0);assert_eq!(seen.contains("after-story.19077330"),option==1);assert_eq!(seen.contains("after-story.19079730"),option==0);assert_eq!(seen.contains("after-story.19079820"),option==1);assert_eq!(seen.contains("after-story.19081480"),mei==1);assert_eq!(d.state.flags.get(PHOTO).copied().unwrap_or(0),if option==0{1}else{0});assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),light);assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));counts.insert(seen.len());if endings.insert(option){export_pending(&d,&last_live.unwrap(),&format!("after48-finished-{option}"));}break;}
    if d.gate==Gate::Choice{branched_or_finished=true;let id=d.state.message.clone().unwrap();assert_eq!(id,"after-story.19077160");let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);if menus.insert(id.clone()){export(&d,"after48-menu");}for option in 0..2{let mut child=d.clone();let cue=child.choose(option).unwrap();let mut trail=chosen.clone();trail.push(option);pending.push((child,cue,trail,seen.clone()));}break;}
    cues=tick(&mut d);
   }
   assert!(branched_or_finished);
  }
 }
 assert_eq!(paths,68);assert_eq!(menus.len(),1);assert_eq!(endings.len(),2);assert_eq!(photo_exports.len(),2);assert_eq!(option_exports.len(),2);assert_eq!(covered,needed);assert_eq!(restored,needed);assert_eq!(profiles_seen.len(),11);println!("AFTER48_PATHS {paths} COUNTS {counts:?} MEI {mei_values:?} RESTORED {}",restored.len());
}
#[test]
fn after48_job_close_saves_resume_and_prior_bad_ending_stays_finished(){
 let old=Director::parse(&test_fixture("opening-after47-complete-v5.json")).unwrap();let mut new=base();let id="after-story.19076290";let mut d=old.clone();d.seek(id).unwrap();let live=d.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&d,"after48-old-live");for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19076300"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19076300"));assert_eq!(new.state.resource,"BG048");
 for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();assert_eq!(saved.state.message.as_deref(),Some(id));export_pending(&d,&live,"after48-old-finished");new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19076300"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19076300"));assert_eq!(new.state.resource,"BG048");
 let mut bad=old;bad.seek("after-story.19055830").unwrap();let live=bad.snapshot();for _ in 0..1000{if bad.gate==Gate::Finished{break;}tick(&mut bad);}assert_eq!(bad.gate,Gate::Finished);let saved=bad.snapshot();export_pending(&bad,&live,"after48-old-bad");new.restore(saved.clone(),"after-story.19055830").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);
}
#[test]
fn after48_twenty_new_resources_white_smoke_and_sepia_memory_restore(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after48-complete-v5.json")).unwrap();let nodes=&e.story.nodes[OLD_MESSAGES..];let p:serde_json::Value=serde_json::from_str(include_str!("../../assets/art/after48/provenance.json")).unwrap();assert_eq!(p["assets"].as_array().unwrap().len(),20);
 for row in p["assets"].as_array().unwrap(){let resource=row["resource"].as_str().unwrap();let n=nodes.iter().find(|n|n.background==resource||n.portraits.iter().any(|r|r==resource)).unwrap();d.seek(&n.id).unwrap();assert!(d.state.resource==resource||d.state.portraits.iter().any(|r|r==resource));let saved=d.snapshot();d.restore(saved.clone(),&n.id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,&format!("after48-art-{resource}"));}
 for(id,resource,filter)in[("after-story.19076830","SIRO",""),("after-story.19076840","SIRO",""),("after-story.19081420","BG011","sepia"),("after-story.19081650","BG044AN1","none")]{d.seek(id).unwrap();assert_eq!(d.state.resource,resource);assert_eq!(d.state.filter_mode,filter);let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);}
}
