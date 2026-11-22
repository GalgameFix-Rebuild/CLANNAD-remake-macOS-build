use super::*;
use std::collections::{HashSet,HashMap};
const OLD_END:usize=180746;
const OLD_MESSAGES:usize=90838;
fn base()->Director{Director::parse(&test_fixture("opening-after37-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER37_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after37-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
 }
}
fn prefix(b:&Director,p:&crate::profile::Progress,choices:Option<&[usize]>)->(Director,Vec<usize>){
 let mut d=b.clone();d.reset_entry("after-story",p.start_flags()).unwrap();let mut used=Vec::new();
 for _ in 0..20000{if d.cursor>=OLD_END{assert!(d.cursor<d.score.steps.len());if let Some(c)=choices{assert_eq!(used,c);}return(d,used);}if d.gate==Gate::Choice{let option=choices.map_or(0,|c|c[used.len()]);used.push(option);d.choose(option).unwrap();}else{tick(&mut d);}}
 panic!("Summer family opening missing");
}
#[derive(serde::Deserialize)]struct Witnesses{witnesses:Vec<Witness>}
#[derive(serde::Deserialize)]struct Witness{profile_index:usize,choices:Vec<usize>,inherited_flags:HashMap<String,i32>,light:i32}
#[test]
fn after37_real_prefix_conditions_all_choices_and_all_387_snapshots(){
 let b=base();println!("AFTER37_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after37-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),387);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after34-review-profiles.json")).unwrap();assert_eq!(profiles.len(),9);let witnesses:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after37-prefix-witnesses.json")).unwrap();assert_eq!(witnesses.witnesses.len(),2);let mut starts=Vec::new();let mut keys=HashSet::new();
 for(index,p)in profiles.iter().enumerate(){assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));let(d,choices)=prefix(&b,p,None);keys.insert((index,choices));starts.push(d);}
 for w in witnesses.witnesses{let(d,choices)=prefix(&b,&profiles[w.profile_index],Some(&w.choices));for(k,v)in w.inherited_flags{assert_eq!(d.state.flags.get(&k).copied().unwrap_or(0),v);}assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);if keys.insert((w.profile_index,choices)){starts.push(d);}}
 assert_eq!(starts.len(),10);let mut verifier=b.clone();let(mut covered,mut restored,mut menus,mut endings,mut inherited)=(HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new());let mut paths=0;let mut counts=HashSet::new();
 for start in starts{let all=["@同棲編・パンツ取ろうとした","@同棲編・タンスを漁った","@同棲編・渚にエッチなことさせようとした"].iter().all(|k|start.state.flags.get(*k)==Some(&1));inherited.insert(all);let light=start.state.flags.get("@光").copied().unwrap_or(0);let mut pending=vec![(start,Vec::new(),Vec::<(String,usize)>::new(),HashSet::<String>::new())];
  while let Some((mut d,mut cues,mut chosen,mut seen))=pending.pop(){
   for _ in 0..6000{
    for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
    if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 盛夏的日常");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());assert!(d.state.return_stack.is_empty());if d.is_message()&&restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}
    if d.gate==Gate::Finished{paths+=1;let first=chosen[0].1;let borrow=first!=1;let detailed=borrow&&first==0&&all;assert_eq!(chosen.len(),if detailed{2}else{1});let last=if !borrow{"after-story.19051160"}else if !detailed{"after-story.19053310"}else if chosen[1].1==0{"after-story.19052970"}else{"after-story.19053170"};assert_eq!(d.state.message.as_deref(),Some(last));assert_eq!(d.state.flags.get("@同棲編・秋生にエロ本を借りた").copied().unwrap_or(0),i32::from(borrow));assert_eq!(d.state.flags.get("@同棲編・エロ本一度断っている").copied().unwrap_or(0),i32::from(first==2));assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),light);assert_eq!(seen.contains("after-story.19052010"),detailed);assert_eq!(seen.contains("after-story.19053190"),borrow&&!detailed);assert_eq!(seen.contains("after-story.19052240"),detailed&&chosen[1].1==0);assert_eq!(seen.contains("after-story.19052990"),detailed&&chosen[1].1==1);assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));counts.insert((first,all,last,seen.len()));if endings.insert(last){export(&d,&format!("after37-finished-{last}"));}break;}
    if d.gate==Gate::Choice{let id=d.state.message.clone().unwrap();let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);if menus.insert(id.clone()){export(&d,&format!("after37-menu-{id}"));}let count=match id.as_str(){"after-story.19050490"=>3,"after-story.19052190"=>2,_=>panic!("Unexpected menu {id}")};for option in 0..count{let mut child=d.clone();let cue=child.choose(option).unwrap();let mut trail=chosen.clone();trail.push((id.clone(),option));pending.push((child,cue,trail,seen.clone()));}break;}
    cues=tick(&mut d);
   }
  }
 }
 assert_eq!(paths,31);assert_eq!(menus.len(),2);assert_eq!(endings.len(),4);assert_eq!(inherited,HashSet::from([false,true]));assert_eq!(covered,needed);assert_eq!(restored,needed);println!("AFTER37_PATHS {paths} COUNTS {counts:?} RESTORED {}",restored.len());
}
#[test]
fn after37_four_prior_endings_resume_across_optional_cd_callee(){
 let old=Director::parse(&test_fixture("opening-after36-complete-v5.json")).unwrap();let mut new=base();
 for id in ["after-story.19047720","after-story.19048670","after-story.19049250","yoshino.14017810"]{let mut d=old.clone();d.seek(id).unwrap();let live=d.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&d,&format!("after37-old-live-{id}"));for _ in 0..3000{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();assert!(saved.state.return_stack.is_empty());export_pending(&d,&live,&format!("after37-old-finished-{id}"));new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19049280"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19049280"));assert_eq!(new.state.resource,"BG180");assert!(!new.state.date_visible());}
 let mut d=old;d.seek("misae.10027710").unwrap();for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}let saved=d.snapshot();new.restore(saved.clone(),"misae.10027710").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);
}
#[test]
fn after37_eleven_new_art_resources_keep_original_poses_and_restore(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after37-complete-v5.json")).unwrap();let nodes=&e.story.nodes[OLD_MESSAGES..];
 for resource in ["BG107","CGAK24A","CGNG12DZ","CGNG18DZ","CGNG19D","CGNG22D","CGNG26D","CGSN10A","CGSN11A","CGSN12A","CGSN12AH"]{let n=nodes.iter().find(|n|n.background==resource||n.portraits.iter().any(|r|r==resource)).unwrap();d.seek(&n.id).unwrap();assert!(d.state.resource==resource||d.state.portraits.iter().any(|r|r==resource));assert!(d.state.return_stack.is_empty());let saved=d.snapshot();d.restore(saved.clone(),&n.id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,&n.id);}
}
