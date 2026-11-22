use super::*;
use std::collections::{HashSet,HashMap};
const OLD_END:usize=181829;
const OLD_MESSAGES:usize=91393;
fn base()->Director{Director::parse(&test_fixture("opening-after39-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER39_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after39-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
 }
}
fn prefix(b:&Director,p:&crate::profile::Progress,choices:Option<&[usize]>)->(Director,Vec<usize>){
 let mut d=b.clone();d.reset_entry("after-story",p.start_flags()).unwrap();let mut used=Vec::new();
 for _ in 0..20000{if d.cursor>=OLD_END{assert!(d.cursor<d.score.steps.len());if let Some(c)=choices{assert_eq!(used,c);}return(d,used);}if d.gate==Gate::Choice{let option=choices.map_or(0,|c|c[used.len()]);used.push(option);d.choose(option).unwrap();}else{tick(&mut d);}}
 panic!("Proposal opening missing");
}
#[derive(serde::Deserialize)]struct Witnesses{witnesses:Vec<Witness>}
#[derive(serde::Deserialize)]struct Witness{profile_index:usize,choices:Vec<usize>,inherited_flags:HashMap<String,i32>,light:i32}
#[test]
fn after39_real_father_conditions_two_endings_and_all_248_snapshots(){
 let b=base();println!("AFTER39_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after39-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),248);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after34-review-profiles.json")).unwrap();assert_eq!(profiles.len(),9);let witnesses:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after39-prefix-witnesses.json")).unwrap();assert_eq!(witnesses.witnesses.len(),3);let mut starts=Vec::new();let mut keys=HashSet::new();
 for(index,p)in profiles.iter().enumerate(){assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));let(d,choices)=prefix(&b,p,None);keys.insert((index,choices));starts.push(d);}
 for w in witnesses.witnesses{let(d,choices)=prefix(&b,&profiles[w.profile_index],Some(&w.choices));for(k,v)in w.inherited_flags{assert_eq!(d.state.flags.get(&k).copied().unwrap_or(0),v);}assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);if keys.insert((w.profile_index,choices)){starts.push(d);}}
 assert_eq!(starts.len(),11);let mut verifier=b.clone();let(mut covered,mut restored,mut inherited,mut exported)=(HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new());let mut paths=0;let mut counts=HashSet::new();
 for mut d in starts{let no_visit=d.state.flags.get("@同棲編・親父に会わなかった").copied().unwrap_or(0);let left=d.state.flags.get("@同棲編・親父に会ったけど途中で帰った").copied().unwrap_or(0);inherited.insert((no_visit,left));let bad=no_visit==1||left==1;let light=d.state.flags.get("@光").copied().unwrap_or(0);let mut seen=HashSet::new();let mut cues=Vec::new();let mut finished=false;
  for _ in 0..4000{
   for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
   if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 风波与求婚");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());assert!(d.state.return_stack.is_empty());if d.is_message()&&restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}if id=="after-story.19056900"{assert_eq!(d.state.music.resource.as_deref(),Some("BGM25B"));}}}
   if d.gate==Gate::Finished{finished=true;paths+=1;let last=if bad{"after-story.19055830"}else{"after-story.19057520"};assert_eq!(d.state.message.as_deref(),Some(last));assert_eq!(seen.contains("after-story.19055240"),bad);assert_eq!(seen.contains("after-story.19055850"),!bad);assert_eq!(seen.contains("after-story.19057210"),!bad);assert_eq!(seen.len(),if bad{80}else{188});assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),light);assert_eq!(d.state.flags.get("@同棲編・親父に会わなかった").copied().unwrap_or(0),no_visit);assert_eq!(d.state.flags.get("@同棲編・親父に会ったけど途中で帰った").copied().unwrap_or(0),left);assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));counts.insert(seen.len());if exported.insert((no_visit,left)){let name=if !bad{"after39-proposal"}else if no_visit==1{"after39-bad-no-visit"}else{"after39-bad-left"};export(&d,name);}break;}
   assert_ne!(d.gate,Gate::Choice);cues=tick(&mut d);
  }
  assert!(finished);
 }
 assert_eq!(paths,11);assert_eq!(inherited,HashSet::from([(0,0),(0,1),(1,0)]));assert_eq!(covered,needed);assert_eq!(restored,needed);assert_eq!(exported.len(),3);println!("AFTER39_PATHS {paths} COUNTS {counts:?} RESTORED {}",restored.len());
}
#[test]
fn after39_previous_live_and_finished_phone_saves_resume_on_black_narration(){
 let old=Director::parse(&test_fixture("opening-after38-complete-v5.json")).unwrap();let mut new=base();let id="after-story.19055020";let mut d=old.clone();d.seek(id).unwrap();let live=d.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&d,"after39-old-live");for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19055030"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19055030"));assert_eq!(new.state.resource,"KURO");
 for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();assert_eq!(saved.state.message.as_deref(),Some(id));assert!(saved.state.return_stack.is_empty());assert_eq!(saved.state.resource,"KURO");export_pending(&d,&live,"after39-old-finished");new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19055030"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19055030"));assert_eq!(new.state.resource,"KURO");assert!(!new.state.date_visible());
 let mut d=old;d.seek("misae.10027710").unwrap();for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}let saved=d.snapshot();new.restore(saved.clone(),"misae.10027710").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);
}
#[test]
fn after39_three_backgrounds_restore_with_reused_portraits(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after39-complete-v5.json")).unwrap();let nodes=&e.story.nodes[OLD_MESSAGES..];
 for resource in ["BG056","BG135","BG155"]{let n=nodes.iter().find(|n|n.background==resource).unwrap();d.seek(&n.id).unwrap();assert_eq!(d.state.resource,resource);assert!(d.state.return_stack.is_empty());let saved=d.snapshot();d.restore(saved.clone(),&n.id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,&n.id);}
 assert_eq!(nodes.iter().flat_map(|n|n.portraits.iter()).collect::<HashSet<_>>().len(),10);
}
