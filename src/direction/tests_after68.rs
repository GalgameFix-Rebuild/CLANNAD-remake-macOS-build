use super::*;
use std::collections::{HashSet,HashMap};
const OLD_END:usize=190822;
const OLD_MESSAGES:usize=96274;
fn base()->Director{Director::parse(&test_fixture("opening-after68-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER68_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after68-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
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
fn after68_34_genuine_prefixes_all_49_snapshots_and_original_scene_states(){
 let b=base();println!("AFTER68_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after68-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),49);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after44-review-profiles.json")).unwrap();let witnesses:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after44-prefix-witnesses.json")).unwrap();assert_eq!(witnesses.witnesses.len(),34);let mut verifier=b.clone();let(mut covered,mut restored,mut profiles_seen)=(HashSet::new(),HashSet::new(),HashSet::new());let mut paths=0;
 for w in witnesses.witnesses{for option in 0..2{let p=&profiles[w.profile_index];assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));profiles_seen.insert(w.profile_index);let mut choices=w.choices.clone();choices.push(option);let(mut d,_)=prefix(&b,p,Some(&choices));for(k,v)in &w.inherited_flags{assert_eq!(d.state.flags.get(k).copied().unwrap_or(0),*v);}let photo=d.state.flags.get("@同棲編・焼き増し条件に協力した").copied().unwrap_or(0);assert_eq!(photo,if option==0{1}else{0});assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);let mut seen=HashSet::new();let mut cues=Vec::new();let mut finished=false;let mut last_live=None;
  for _ in 0..1000{
   for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
   if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 流逝的岁月");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());assert!(d.state.return_stack.is_empty());if d.is_message()&&restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}if d.is_message(){let expected=match id.as_str(){"after-story.19104210"=>Some(("BG048Y",vec![])),"after-story.19104300"=>Some(("BG080",vec![])),"after-story.19104380"|"after-story.19104400"|"after-story.19104510"=>Some(("BG044D",vec!["CGSN10"])),"after-story.19104410"|"after-story.19104470"=>Some(("BG044D",vec![])),"after-story.19104480"|"after-story.19104500"=>Some(("BG044D",vec!["CGSN22"])),"after-story.19104580"=>Some(("BG084",vec![])),"after-story.19104690"=>Some(("BG049",vec![])),"after-story.19104700"=>Some(("BG180",vec![])),_=>None};assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),0);if id=="after-story.19104700"{last_live=Some(d.snapshot());}assert_eq!(d.state.flags.get("@同棲編・焼き増し条件に協力した").copied().unwrap_or(0),photo);if let Some((r,p))=expected{assert_eq!(d.state.resource,r);assert_eq!(d.state.portraits,p);}}}}
   if d.gate==Gate::Finished{finished=true;paths+=1;assert_eq!(d.state.message.as_deref(),Some("after-story.19104700"));assert_eq!(seen,needed);assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),0);assert_eq!(d.state.resource,"KURO");if paths<=2{export_pending(&d,last_live.as_ref().unwrap(),&format!("after68-finished-{option}"));}break;}
   assert_ne!(d.gate,Gate::Choice);cues=tick(&mut d);
  }
  assert!(finished);
 }}
 assert_eq!(paths,68);assert_eq!(covered,needed);assert_eq!(restored,needed);assert_eq!(profiles_seen.len(),11);println!("AFTER68_PATHS {paths} RESTORED {}",restored.len());
}

#[test]
fn after68_hill_farewell_live_and_finished_saves_continue_and_bad_stays_closed(){
 let old=Director::parse(&test_fixture("opening-after67-complete-v5.json")).unwrap();let mut new=base();let id="after-story.19104180";let mut d=old.clone();d.seek(id).unwrap();let live=d.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&d,"after68-old-live");for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19104210"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19104210"));assert_eq!(new.state.resource,"BG048Y");
 for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();export_pending(&d,&live,"after68-old-finished");new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19104210"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19104210"));assert_eq!(new.state.resource,"BG048Y");assert_eq!(new.state.flags.get("@光"),saved.state.flags.get("@光"));
 let mut bad=old;bad.seek("after-story.19055830").unwrap();let live=bad.snapshot();for _ in 0..1000{if bad.gate==Gate::Finished{break;}tick(&mut bad);}assert_eq!(bad.gate,Gate::Finished);let saved=bad.snapshot();export_pending(&bad,&live,"after68-old-bad");new.restore(saved.clone(),"after-story.19055830").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);
}
#[test]
fn after68_new_room_source_sanae_states_and_actual_final_black_restore(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after68-complete-v5.json")).unwrap();assert_eq!(e.story.nodes.len()-OLD_MESSAGES,49);
 d.seek("after-story.19104380").unwrap();assert_eq!(d.state.resource,"BG044D");assert_eq!(d.state.portraits,["CGSN10"]);export(&d,"after68-art-BG044D");
 for(id,resource,portraits)in[("after-story.19104210","BG048Y",vec![]),("after-story.19104380","BG044D",vec!["CGSN10"]),("after-story.19104410","BG044D",vec![]),("after-story.19104480","BG044D",vec!["CGSN22"]),("after-story.19104700","BG180",vec![])]{d.seek(id).unwrap();assert_eq!(d.state.resource,resource);assert_eq!(d.state.portraits,portraits);let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,&format!("after68-scene-{}",id.trim_start_matches("after-story.")));}
 d.seek("after-story.19104700").unwrap();d.advance();assert_eq!(d.state.resource,"KURO");assert!(d.state.portraits.is_empty());assert!(matches!(d.gate,Gate::Time{until_ms,..}if until_ms-d.now_ms==1300));let saved=d.snapshot();let mut restored=base();restored.restore(saved.clone(),"after-story.19104700").unwrap();assert_eq!(restored.snapshot(),saved);tick(&mut restored);tick(&mut d);assert_eq!(restored.snapshot(),d.snapshot());assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state.resource,"KURO");
}
#[test]
fn after68_ten_original_caption_holds_ec_reveal_fade_and_all_timed_saves_restore(){
 let mut d=base();let mut verifier=d.clone();d.seek("after-story.19104180").unwrap();let live=d.snapshot();let mut captured=HashSet::new();let mut phases=HashSet::new();let mut reached=false;
 for _ in 0..300{
  if d.is_message()&&d.state.message.as_deref()==Some("after-story.19104210"){reached=true;break;}
  if let Gate::Time{until_ms,..}=d.gate{
   let duration=until_ms-d.now_ms;
   if matches!(d.score.steps.get(d.cursor.saturating_sub(1)),Some(Step::Wait{..})){
    for(id,hold)in[("FGMS42",3000),("FGMS33",1000),("FGMS34",6000),("FGMS43",3000),("FGMS44",1000),("FGMS45",1000),("FGMS46",1000),("FGMS47",3000),("FGMS48",3000),("FGMS49",5000)]{
     if d.state.portraits==[id]&&captured.insert(id.to_string()){assert_eq!(duration,hold);let saved=d.snapshot();verifier.restore(saved.clone(),"after-story.19104180").unwrap();assert_eq!(verifier.snapshot(),saved);export_pending(&d,&live,&format!("after68-caption-{id}"));}
    }
    if let Some(c)=d.state.effects.graphic_captions.first(){
     let ec=c.resource.clone();let clearing=c.clearing_ms.is_some();
     if ec=="NAGISA_EC_INTRO"&&captured.insert(ec.clone()){assert_eq!(duration,800);export_pending(&d,&live,"after68-ec-intro");}
     if ec=="NAGISA_EC"&&!clearing&&duration==4000&&captured.insert(ec.clone()){assert_eq!(d.now_ms-c.started_ms,2548);export_pending(&d,&live,"after68-ec-main");}
     if ec=="NAGISA_EC"&&[2548,1620].contains(&duration){assert_eq!(clearing,duration==1620);phases.insert(duration);let saved=d.snapshot();verifier.restore(saved.clone(),"after-story.19104180").unwrap();assert_eq!(verifier.snapshot(),saved);}
    }
   }
   if d.state.resource=="SIRO"&&d.state.portraits.is_empty()&&d.state.effects.graphic_captions.is_empty()&&duration==3000{phases.insert(duration);let saved=d.snapshot();verifier.restore(saved.clone(),"after-story.19104180").unwrap();assert_eq!(verifier.snapshot(),saved);}
  }
  tick(&mut d);
 }
 assert!(reached);assert_eq!(captured.len(),12);assert_eq!(phases,HashSet::from([2548,1620,3000]));assert_eq!(d.state.resource,"BG048Y");assert_eq!(d.state.music.resource.as_deref(),Some("BGM01"));assert!(!d.state.effects.cursor_hidden);
 for id in ["FGMS42","FGMS43","FGMS44","FGMS45","FGMS46","FGMS47","FGMS48","FGMS49"]{let c=crate::captions::get(id).unwrap();assert!(!c.chinese.is_empty()&&!c.japanese.is_empty());assert_eq!(c.color,if id=="FGMS42"{[0,0,0]}else{[255,255,255]});}assert_eq!(crate::captions::get("FGMS01").unwrap().color,[0,0,0]);println!("AFTER68_CAPTION_HOLDS 12 EC_PHASES 3 actual snapshots unchanged");
}
