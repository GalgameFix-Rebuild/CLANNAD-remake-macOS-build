use super::*;
use std::collections::{HashSet,HashMap};
const OLD_END:usize=187144;
const OLD_MESSAGES:usize=94249;
fn base()->Director{Director::parse(&test_fixture("opening-after51-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER51_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after51-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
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
fn after51_34_genuine_prefixes_all_171_snapshots_and_original_scene_states(){
 let b=base();println!("AFTER51_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after51-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),171);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after44-review-profiles.json")).unwrap();let witnesses:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after44-prefix-witnesses.json")).unwrap();assert_eq!(witnesses.witnesses.len(),34);let mut verifier=b.clone();let(mut covered,mut restored,mut profiles_seen)=(HashSet::new(),HashSet::new(),HashSet::new());let mut paths=0;
 for w in witnesses.witnesses{for option in 0..2{let p=&profiles[w.profile_index];assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));profiles_seen.insert(w.profile_index);let mut choices=w.choices.clone();choices.push(option);let(mut d,_)=prefix(&b,p,Some(&choices));for(k,v)in &w.inherited_flags{assert_eq!(d.state.flags.get(k).copied().unwrap_or(0),*v);}let photo=d.state.flags.get("@同棲編・焼き増し条件に協力した").copied().unwrap_or(0);assert_eq!(photo,if option==0{1}else{0});assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);let mut seen=HashSet::new();let mut cues=Vec::new();let mut finished=false;let mut last_live=None;
  for _ in 0..1000{
   for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
   if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 新生命的消息");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());assert!(d.state.return_stack.is_empty());if d.is_message()&&restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}if d.is_message(){let expected=match id.as_str(){"after-story.19083900"=>Some("BG180"),"after-story.19084980"|"after-story.19085120"=>Some("BG102"),"after-story.19085190"|"after-story.19085230"|"after-story.19085360"=>Some("BG133Y"),"after-story.19085310"|"after-story.19085350"=>Some("BG007"),"after-story.19085430"=>Some("BG148"),"after-story.19085600"|"after-story.19085610"=>Some("KURO"),_=>None};let num=id.trim_start_matches("after-story.").parse::<u32>().unwrap();assert_eq!(d.state.flags.get("@キャラ色").copied().unwrap_or(0),if(19085190..19085310).contains(&num){4}else{0});if(19085310..=19085350).contains(&num){assert_eq!(d.state.filter_mode,"sepia");}if id=="after-story.19085360"{assert_eq!(d.state.filter_mode,"none");}if id=="after-story.19085610"{last_live=Some(d.snapshot());}assert_eq!(d.state.flags.get("@同棲編・焼き増し条件に協力した").copied().unwrap_or(0),photo);if let Some(r)=expected{assert_eq!(d.state.resource,r);}}}}
   if d.gate==Gate::Finished{finished=true;paths+=1;assert_eq!(d.state.message.as_deref(),Some("after-story.19085610"));assert_eq!(seen,needed);assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));if paths<=2{export_pending(&d,last_live.as_ref().unwrap(),&format!("after51-finished-{option}"));}break;}
   assert_ne!(d.gate,Gate::Choice);cues=tick(&mut d);
  }
  assert!(finished);
 }}
 assert_eq!(paths,68);assert_eq!(covered,needed);assert_eq!(restored,needed);assert_eq!(profiles_seen.len(),11);println!("AFTER51_PATHS {paths} RESTORED {}",restored.len());
}

fn reach_first(d:&mut Director){for _ in 0..1000{if d.is_message()&&d.state.message.as_deref()==Some("after-story.19083900"){break;}tick(d);}assert_eq!(d.state.message.as_deref(),Some("after-story.19083900"));assert_eq!(d.state.resource,"BG180");}
#[test]
fn after51_old_morning_live_closing_hold_finished_saves_resume_original_jump(){
 let old=Director::parse(&test_fixture("opening-after50-complete-v5.json")).unwrap();let mut new=base();let id="after-story.19083870";let mut d=old.clone();d.seek(id).unwrap();let live=d.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&d,"after51-old-live");reach_first(&mut new);
 d.advance();assert!(!d.state.window.shown);assert!(matches!(d.gate,Gate::Time{until_ms,..}if until_ms-d.now_ms==300));let closing=d.snapshot();export_pending(&d,&live,"after51-old-closing");new.restore(closing.clone(),id).unwrap();assert_eq!(new.state,closing.state);assert_eq!(new.gate,closing.gate);reach_first(&mut new);
 d.tick(300);assert!(matches!(d.gate,Gate::Time{until_ms,..}if until_ms-d.now_ms==1000));let hold=d.snapshot();export_pending(&d,&live,"after51-old-hold");new.restore(hold.clone(),id).unwrap();assert_eq!(new.state,hold.state);new.tick(999);assert_eq!(new.state.resource,"BG044AH");reach_first(&mut new);
 for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();assert_eq!(saved.state.message.as_deref(),Some(id));export_pending(&d,&live,"after51-old-finished");new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);reach_first(&mut new);
 let mut bad=old;bad.seek("after-story.19055830").unwrap();let pending=bad.snapshot();for _ in 0..1000{if bad.gate==Gate::Finished{break;}tick(&mut bad);}let saved=bad.snapshot();export_pending(&bad,&pending,"after51-old-bad");new.restore(saved.clone(),"after-story.19055830").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);
}
#[test]
fn after51_four_new_resources_sepia_reset_and_final_yoshino_voice_restore(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after51-complete-v5.json")).unwrap();let rows:serde_json::Value=serde_json::from_str(include_str!("../../assets/art/after51/provenance.json")).unwrap();assert_eq!(rows["assets"].as_array().unwrap().len(),4);
 for row in rows["assets"].as_array().unwrap(){let resource=row["resource"].as_str().unwrap();let n=e.story.nodes[OLD_MESSAGES..].iter().find(|n|n.background==resource||n.portraits.iter().any(|r|r==resource)).unwrap();d.seek(&n.id).unwrap();assert!(d.state.resource==resource||d.state.portraits.iter().any(|r|r==resource));let saved=d.snapshot();d.restore(saved.clone(),&n.id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,&format!("after51-art-{resource}"));}
 for(id,resource,filter)in[("after-story.19085310","BG007",Some("sepia")),("after-story.19085350","BG007",Some("sepia")),("after-story.19085360","BG133Y",Some("none")),("after-story.19085600","KURO",None)]{d.seek(id).unwrap();assert_eq!(d.state.resource,resource);if let Some(f)=filter{assert_eq!(d.state.filter_mode,f);}let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,&format!("after51-scene-{}",id.trim_start_matches("after-story.")));}
 let n=e.story.nodes.iter().find(|n|n.id=="after-story.19085600").unwrap();assert_eq!(n.speaker,"芳野");assert_eq!(n.voice.as_deref(),Some("680101460"));
}
