use super::*;
use std::collections::{HashSet,HashMap};
const OLD_END:usize=181529;
const OLD_MESSAGES:usize=91225;
fn base()->Director{Director::parse(&test_fixture("opening-after38-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER38_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after38-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
 }
}
fn prefix(b:&Director,p:&crate::profile::Progress,choices:Option<&[usize]>)->(Director,Vec<usize>){
 let mut d=b.clone();d.reset_entry("after-story",p.start_flags()).unwrap();let mut used=Vec::new();
 for _ in 0..20000{if d.cursor>=OLD_END{assert!(d.cursor<d.score.steps.len());if let Some(c)=choices{assert_eq!(used,c);}return(d,used);}if d.gate==Gate::Choice{let option=choices.map_or(0,|c|c[used.len()]);used.push(option);d.choose(option).unwrap();}else{tick(&mut d);}}
 panic!("Summer vacation opening missing");
}
#[derive(serde::Deserialize)]struct Witnesses{witnesses:Vec<Witness>}
#[derive(serde::Deserialize)]struct Witness{profile_index:usize,choices:Vec<usize>,inherited_flags:HashMap<String,i32>,light:i32}
#[test]
fn after38_real_prefix_three_yoshino_states_all_168_snapshots(){
 let b=base();println!("AFTER38_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after38-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),168);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after34-review-profiles.json")).unwrap();assert_eq!(profiles.len(),9);let witnesses:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after38-prefix-witnesses.json")).unwrap();assert_eq!(witnesses.witnesses.len(),3);let mut starts=Vec::new();let mut keys=HashSet::new();
 for(index,p)in profiles.iter().enumerate(){assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));let(d,choices)=prefix(&b,p,None);keys.insert((index,choices));starts.push(d);}
 for w in witnesses.witnesses{let(d,choices)=prefix(&b,&profiles[w.profile_index],Some(&w.choices));for(k,v)in w.inherited_flags{assert_eq!(d.state.flags.get(&k).copied().unwrap_or(0),v);}assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);if keys.insert((w.profile_index,choices)){starts.push(d);}}
 assert_eq!(starts.len(),11);let mut verifier=b.clone();let(mut covered,mut restored,mut inherited,mut exported)=(HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new());let mut paths=0;let mut counts=HashSet::new();
 for mut d in starts{let cd=d.state.flags.get("@芳野ＣＤを作り始めた").copied().unwrap_or(0);let known=d.state.flags.get("@芳野シナリオ・彼女の存在だけを知った").copied().unwrap_or(0);inherited.insert((cd,known));let light=d.state.flags.get("@光").copied().unwrap_or(0);let mut seen=HashSet::new();let mut cues=Vec::new();let mut finished=false;
  for _ in 0..3000{
   for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
   if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 暑假的来电");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());assert!(d.state.return_stack.is_empty());if d.is_message(){if restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}if ["after-story.19054160","after-story.19054190","after-story.19054210"].contains(&id.as_str())&&exported.insert(id.clone()){export(&d,&id);}}}}
   if d.gate==Gate::Finished{finished=true;paths+=1;assert_eq!(d.state.message.as_deref(),Some("after-story.19055020"));assert_eq!(seen.contains("after-story.19054160"),cd==0&&known==0);assert_eq!(seen.contains("after-story.19054170"),cd==0&&known==0);assert_eq!(seen.contains("after-story.19054190"),cd==0&&known==1);assert_eq!(seen.contains("after-story.19054210"),cd==1);assert_eq!(seen.len(),if cd==0&&known==0{166}else{165});assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),light);assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));counts.insert(seen.len());if paths==1{export(&d,"after38-finished");}break;}
   assert_ne!(d.gate,Gate::Choice);cues=tick(&mut d);
  }
  assert!(finished);
 }
 assert_eq!(paths,11);assert_eq!(inherited,HashSet::from([(0,0),(0,1),(1,0)]));assert_eq!(covered,needed);assert_eq!(restored,needed);assert_eq!(exported.len(),3);println!("AFTER38_PATHS {paths} COUNTS {counts:?} RESTORED {}",restored.len());
}
#[test]
fn after38_four_prior_live_and_finished_family_endings_resume(){
 let old=Director::parse(&test_fixture("opening-after37-complete-v5.json")).unwrap();let mut new=base();
 for id in ["after-story.19051160","after-story.19052970","after-story.19053170","after-story.19053310"]{let mut d=old.clone();
  if id=="after-story.19051160"{d.seek("after-story.19050490").unwrap();for _ in 0..100{if d.gate==Gate::Choice{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Choice);d.choose(1).unwrap();for _ in 0..1000{if d.is_message()&&d.state.message.as_deref()==Some(id){break;}tick(&mut d);}assert_eq!(d.state.message.as_deref(),Some(id));}else{d.seek(id).unwrap();}
  let live=d.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&d,&format!("after38-old-live-{id}"));for _ in 0..3000{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();assert_eq!(saved.state.message.as_deref(),Some(id));assert!(saved.state.return_stack.is_empty());export_pending(&d,&live,&format!("after38-old-finished-{id}"));new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19053320"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19053320"));assert_eq!(new.state.resource,"BG180");assert!(!new.state.date_visible());}
 let mut shared=old.clone();shared.seek("after-story.19051160").unwrap();assert_eq!(shared.state.flags.get("@同棲編・秋生にエロ本を借りた"),Some(&1));new.restore(shared.snapshot(),"after-story.19051160").unwrap();for _ in 0..100{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19051180"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19051180"));
 let mut d=old;d.seek("misae.10027710").unwrap();for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}let saved=d.snapshot();new.restore(saved.clone(),"misae.10027710").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);
}
#[test]
fn after38_two_summer_backgrounds_restore_and_keep_original_portraits(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after38-complete-v5.json")).unwrap();let nodes=&e.story.nodes[OLD_MESSAGES..];
 for resource in ["BG133","BG148"]{let n=nodes.iter().find(|n|n.background==resource).unwrap();d.seek(&n.id).unwrap();assert_eq!(d.state.resource,resource);assert!(d.state.return_stack.is_empty());let saved=d.snapshot();d.restore(saved.clone(),&n.id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,&n.id);}
 assert_eq!(nodes.iter().flat_map(|n|n.portraits.iter()).collect::<HashSet<_>>().len(),11);
}
