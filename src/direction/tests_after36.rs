use super::*;
use std::collections::HashSet;
const OLD_END:usize=179801;
const OLD_MESSAGES:usize=90350;
fn base()->Director{Director::parse(&test_fixture("opening-after36-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER36_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after36-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
 }
}
fn prefix(b:&Director,p:&crate::profile::Progress,first:usize,bread:usize,father:usize)->Director{
 let mut d=b.clone();d.reset_entry("after-story",p.start_flags()).unwrap();
 for _ in 0..16000{if d.cursor>=OLD_END{return d;}if d.gate==Gate::Choice{let id=d.state.message.as_deref().unwrap();d.choose(match id{"after-story.19019730"=>first,"after-story.19038580"=>bread,"after-story.19040820"=>usize::from(father>0),"after-story.19043950"=>usize::from(father==2),"yoshino.14006120"|"yoshino.14009210"=>1,_=>0}).unwrap();}else{tick(&mut d);}}
 panic!("Summer opening missing");
}
#[test]
fn after36_genuine_inheritance_four_new_paths_cd_gate_and_all_488_snapshots(){
 let b=base();println!("AFTER36_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after36-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();
 let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),488);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after34-review-profiles.json")).unwrap();assert_eq!(profiles.len(),9);let(mut covered,mut restored,mut menus,mut lights,mut cd_cases)=(HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new());let mut verifier=b.clone();let mut paths=0;let mut counts=HashSet::new();let mut light_exported=false;
 for p in &profiles{assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));for first in 0..2{for bread in 0..2{for father in 0..3{
  let start=prefix(&b,p,first,bread,father);let before=start.state.flags.get("@光").copied().unwrap_or(0);let cd=start.state.flags.get("@芳野ＣＤを作り始めた")==Some(&1);let clear=start.state.flags.get("@芳野シナリオをクリアした")==Some(&1);cd_cases.insert(cd);assert_eq!(start.state.flags.get("@同棲編・親父に会わなかった").copied().unwrap_or(0),i32::from(father==0));
  for (path,(hug,squeeze,investigate))in [(1,0,0),(0,0,0),(0,0,1),(0,1,0)].into_iter().enumerate(){paths+=1;let mut d=start.clone();let mut seen=HashSet::new();let mut cues=Vec::new();let mut chosen=0;
   for _ in 0..7000{
    for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
    if d.state.effects.light_gain.is_some(){assert!(cd&&!clear);if !light_exported{export(&d,"after36-yoshino-light-gain");light_exported=true;}}
    if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 盛夏的新机会");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());if d.is_message(){if id.starts_with("yoshino."){assert!(cd);assert_eq!(d.state.return_stack.len(),1);}else{assert!(d.state.return_stack.is_empty());}}if d.is_message()&&restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}
    if d.gate==Gate::Finished{break;}
    cues=if d.gate==Gate::Choice{chosen+=1;let id=d.state.message.clone().unwrap();let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);if menus.insert(id.clone()){export(&d,&format!("after36-menu-{id}"));}d.choose(match id.as_str(){"after-story.19047630"=>hug,"after-story.19047900"=>squeeze,"after-story.19048110"=>investigate,_=>panic!("Unexpected new menu {id}")}).unwrap()}else{tick(&mut d)};
   }
   assert_eq!(d.gate,Gate::Finished);assert!(d.state.return_stack.is_empty());assert_eq!(chosen,if hug==1{1}else if squeeze==1{2}else{3});assert_eq!(d.state.message.as_deref(),Some(if cd{"yoshino.14017810"}else if hug==1{"after-story.19047720"}else if squeeze==0&&investigate==0{"after-story.19048670"}else{"after-story.19049250"}));let after=d.state.flags.get("@光").copied().unwrap_or(0);assert_eq!(after,before+i32::from(cd&&!clear));lights.insert((before,after));assert_eq!(d.state.flags.get("@芳野シナリオをクリアした").copied().unwrap_or(0),i32::from(cd||clear));let basket=d.state.flags.get("@バスケメンバー芳野に決定")==Some(&1);let comfort=d.state.flags.get("@早苗に慰めてもらった")==Some(&1);assert_eq!(seen.iter().filter(|s|s.starts_with("yoshino.")).count(),if cd{115+10*usize::from(basket)}else{0});for id in needed.iter().filter(|s|s.starts_with("yoshino.")){let n=id.rsplit('.').next().unwrap().parse::<u32>().unwrap();let expected=cd&&match n{14016720..=14016830=>basket,14016850..=14016860=>!basket,14017100|14017220=>comfort,14017240|14017250=>!comfort,_=>true};assert_eq!(seen.contains(id),expected,"{id}: basket={basket} comfort={comfort}");}assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));
   for id in needed.iter().filter(|s|s.starts_with("after-story.")){let n=id.rsplit('.').next().unwrap().parse::<u32>().unwrap();let expected=n<=19047630||(hug==1&&(19047690..=19047720).contains(&n))||(hug==0&&((19047740..=19047900).contains(&n)||(squeeze==0&&((19047950..=19048110).contains(&n)||(investigate==0&&(19048160..=19048670).contains(&n))||(investigate==1&&((19048690..=19048810).contains(&n)||n>=19048970))))||(squeeze==1&&n>=19048840)));assert_eq!(seen.contains(id),expected,"{id} path{path}");}
   if counts.insert((path,cd,seen.len())){export(&d,&format!("after36-path-{path}-cd-{cd}-finished"));}
  }
 }}}}
 assert_eq!(paths,432);assert_eq!(cd_cases,HashSet::from([false,true]));assert_eq!(menus.len(),3);assert!(light_exported);assert_eq!(covered,needed);assert_eq!(restored,needed);println!("AFTER36_PATHS {paths} COUNTS {counts:?} LIGHTS {lights:?} RESTORED {}",restored.len());
}
#[test]
fn after36_all_three_prior_finished_saves_resume_without_reopening_school_end(){
 let old=Director::parse(&test_fixture("opening-after35-complete-v5.json")).unwrap();let mut new=base();
 for id in ["after-story.19041570","after-story.19044370","after-story.19045490"]{let mut d=old.clone();d.seek(id).unwrap();let live=d.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&d,&format!("after36-old-live-{id}"));for _ in 0..200{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();export_pending(&d,&live,&format!("after36-old-finished-{id}"));new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19045500"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19045500"));assert_eq!(new.state.resource,"BG044");assert!(!new.state.date_visible());}
 let mut d=old;d.seek("misae.10027710").unwrap();for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}let saved=d.snapshot();new.restore(saved.clone(),"misae.10027710").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);
}
#[test]
fn after36_new_media_parallel_speech_cd_caller_and_ambience_restore(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after36-complete-v5.json")).unwrap();let nodes=&e.story.nodes[OLD_MESSAGES..];let resources=["BG141","BG144","BG144N1","CGNG10C","CGNG13C","CGNG14C","CGNG17C","CGNG23C","CGNG25C","CGNG10DZ","CGNG12D","CGNG13DZ","CGNG15D","CGNG17DZ","CGNG25DZ","CGNG30D","CGYS14A","FGCD07"];
 for resource in resources{let n=nodes.iter().find(|n|n.background==resource||n.portraits.iter().any(|r|r==resource)).unwrap();d.seek(&n.id).unwrap();assert!(d.state.resource==resource||d.state.portraits.iter().any(|r|r==resource));let saved=d.snapshot();d.restore(saved.clone(),&n.id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,&n.id);}
 d.seek("yoshino.14016530").unwrap();assert_eq!(d.state.return_stack.len(),1);export(&d,"after36-parallel-greeting");
 for (id,expected)in [("after-story.19045800","HIGURASHI"),("after-story.19046510","ABURA")]{d.seek(id).unwrap();assert_eq!(d.state.effects.ambient.get(&0).unwrap().resource.as_deref(),Some(expected));export(&d,id);}
}
