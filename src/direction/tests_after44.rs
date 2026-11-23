use super::*;
use std::collections::{HashSet,HashMap};
const OLD_END:usize=183846;
const OLD_MESSAGES:usize=92468;
fn base()->Director{Director::parse(&test_fixture("opening-after44-complete-v5.json")).unwrap()}
fn tick(d:&mut Director)->Vec<Cue>{match d.gate{Gate::Message=>d.advance(),Gate::Time{until_ms,..}=>d.tick(until_ms.saturating_sub(d.now_ms)),Gate::Ready=>d.pump(),ref g=>panic!("Unexpected {g:?}")}}
fn export(d:&Director,name:&str){export_pending(d,&d.snapshot(),name)}
fn export_pending(d:&Director,pending:&PlaybackSnapshot,name:&str){
 if let Ok(folder)=std::env::var("CLANNAD_EXPORT_AFTER44_SAVES"){
  let path=std::path::Path::new(&folder);std::fs::create_dir_all(path).unwrap();let id=d.state.message.as_deref().unwrap();let mut e=crate::story::Engine::parse(&test_story_fixture("opening-after44-complete-v5.json")).unwrap();e.seek(id).unwrap();let mut s=e.snapshot();s.direction=Some(d.snapshot());s.direction_pending=Some(pending.clone());s.review=true;crate::persistence::write_snapshot(&path.join(format!("{name}.json")),&s).unwrap();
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
fn after44_two_new_school_witnesses_replay_original_choices_without_flag_overrides(){
 #[derive(serde::Deserialize)]struct SchoolProof{additional_profiles:Vec<SchoolWitness>}
 #[derive(serde::Deserialize)]struct SchoolWitness{choices:Vec<usize>,initial_flags:HashMap<String,i32>,permanent_flags:HashMap<String,i32>,actual_ending:String}
 let proof:SchoolProof=serde_json::from_str(include_str!("../../assets/direction/after44-profile-witnesses.json")).unwrap();assert_eq!(proof.additional_profiles.len(),2);let school=Director::parse(&test_fixture("opening-school-routes-complete-v5.json")).unwrap();
 for w in proof.additional_profiles{let mut d=school.clone();d.reset_with_flags(w.initial_flags);let mut used=0;let mut finished=false;
  for _ in 0..60000{if d.gate==Gate::Finished{finished=true;break;}if d.gate==Gate::Choice{d.choose(w.choices[used]).unwrap();used+=1;}else{tick(&mut d);}}
  assert!(finished);assert_eq!(used,w.choices.len());assert_eq!(d.state.message.as_deref(),Some(w.actual_ending.as_str()));for(k,v)in w.permanent_flags{assert_eq!(d.state.flags.get(&k).copied().unwrap_or(0),v,"{k}");}assert_eq!(d.state.flags.get("@@芽衣来訪により渚と美佐枝出会った").copied().unwrap_or(0),0);assert_eq!(d.state.flags.get("@@バスケメンバー智代に決定"),Some(&1));assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));
 }
}
#[test]
fn after44_34_genuine_prefixes_four_attendance_states_all_402_snapshots(){
 let b=base();println!("AFTER44_FINGERPRINT {}",b.fingerprint);let e=crate::story::Engine::parse(&test_story_fixture("opening-after44-complete-v5.json")).unwrap();assert!(e.validate_reachable());b.validate_nodes(&e.story.nodes.iter().map(|n|n.id.clone()).collect::<Vec<_>>()).unwrap();let needed:HashSet<String>=b.score.steps[OLD_END..].iter().filter_map(|s|if let Step::Message{node_id,..}=s{Some(node_id.clone())}else{None}).collect();assert_eq!(needed.len(),402);
 let profiles:Vec<crate::profile::Progress>=serde_json::from_str(include_str!("../../assets/direction/after44-review-profiles.json")).unwrap();assert_eq!(profiles.len(),11);let witnesses:Witnesses=serde_json::from_str(include_str!("../../assets/direction/after44-prefix-witnesses.json")).unwrap();assert_eq!(witnesses.witnesses.len(),34);let mut verifier=b.clone();let(mut covered,mut restored,mut attendance,mut tomoyo_states,mut cast_exports)=(HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new());let(mut paths,mut counts)=(0,HashSet::new());
 for w in witnesses.witnesses{let p=&profiles[w.profile_index];assert!(p.after_story_unlocked());assert_ne!(p.flags.get("@子育て編クリアした"),Some(&1));let(mut d,_)=prefix(&b,p,Some(&w.choices));for(k,v)in&w.inherited_flags{assert_eq!(d.state.flags.get(k).copied().unwrap_or(0),*v);}assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);let has=|key:&str|d.state.flags.get(key)==Some(&1);let misae=has("@芽衣来訪により渚と美佐枝出会った")||has("@バスケメンバー美佐枝に決定");let kouko=has("@２９日渚シナリオで公子さんと出会った")||has("@芳野シナリオで伊吹先生に会った");let tomoyo=has("@渚シナリオで渚、智代と知り合った")&&has("@バスケメンバー智代に決定");let twins=has("@藤林姉妹と渚知り合った");attendance.insert((misae,kouko));tomoyo_states.insert(tomoyo);let mut seen=HashSet::new();let mut cues=Vec::new();let mut finished=false;
  for _ in 0..6000{
   for cue in std::mem::take(&mut cues){if let Cue::Message(id)=cue{if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());if restored.insert(id.clone()){let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}}}}
   if let Some(id)=d.state.message.clone(){if needed.contains(&id){seen.insert(id.clone());covered.insert(id.clone());assert_eq!(d.state.date,"After Story · 迟来的毕业典礼");assert!(!d.state.date_visible());assert!(d.state.calendar.is_none());assert!(d.state.return_stack.is_empty());if d.is_message(){if restored.insert(id.clone()){let saved=d.snapshot();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);}if matches!(id.as_str(),"after-story.19069630"|"after-story.19069710"|"after-story.19069790"|"after-story.19069850")&&cast_exports.insert((misae,kouko)){export(&d,&format!("after44-attendance-{}-{}",u8::from(misae),u8::from(kouko)));}}}}
   if d.gate==Gate::Finished{finished=true;paths+=1;assert_eq!(d.state.message.as_deref(),Some("after-story.19069990"));assert_eq!(d.state.resource,"FGNG11");assert!(!d.state.window.shown);assert!(d.state.portraits.is_empty());assert_eq!(seen.contains("after-story.19068550"),tomoyo);assert_eq!(seen.contains("after-story.19068570"),twins);assert_eq!(seen.contains("after-story.19068580"),twins);for(id,wanted)in[("after-story.19069560",misae&&kouko),("after-story.19069650",misae&&!kouko),("after-story.19069730",!misae&&kouko),("after-story.19069810",!misae&&!kouko)]{assert_eq!(seen.contains(id),wanted,"{id}");}assert_eq!(d.state.flags.get("@光").copied().unwrap_or(0),w.light);assert_ne!(d.state.flags.get("@子育て編クリアした"),Some(&1));counts.insert(seen.len());if paths==1{export(&d,"after44-finished");}break;}
   assert_ne!(d.gate,Gate::Choice);cues=tick(&mut d);
  }
  assert!(finished);
 }
 assert_eq!(paths,34);assert_eq!(attendance,HashSet::from([(false,false),(false,true),(true,false),(true,true)]));assert_eq!(tomoyo_states,HashSet::from([false,true]));assert_eq!(cast_exports.len(),4);assert_eq!(covered,needed);assert_eq!(restored,needed);println!("AFTER44_PATHS {paths} COUNTS {counts:?} RESTORED {}",restored.len());
}
#[test]
fn after44_previous_winter_saves_continue_and_old_bad_ending_stays_finished(){
 let old=Director::parse(&test_fixture("opening-after43-complete-v5.json")).unwrap();let mut new=base();let id="after-story.19065900";let mut d=old.clone();d.seek(id).unwrap();let live=d.snapshot();new.restore(live.clone(),id).unwrap();assert_eq!(new.state,live.state);export(&d,"after44-old-live");for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19065910"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19065910"));assert_eq!(new.state.resource,"BG044AH");
 for _ in 0..1000{if d.gate==Gate::Finished{break;}tick(&mut d);}assert_eq!(d.gate,Gate::Finished);let saved=d.snapshot();export_pending(&d,&live,"after44-old-finished");new.restore(saved.clone(),id).unwrap();assert_eq!(new.gate,Gate::Ready);assert_eq!(new.state,saved.state);for _ in 0..1000{if new.is_message()&&new.state.message.as_deref()==Some("after-story.19065910"){break;}tick(&mut new);}assert_eq!(new.state.message.as_deref(),Some("after-story.19065910"));assert_eq!(new.state.resource,"BG044AH");
 let mut bad=old;bad.seek("after-story.19055830").unwrap();let live=bad.snapshot();for _ in 0..1000{if bad.gate==Gate::Finished{break;}tick(&mut bad);}let saved=bad.snapshot();assert_eq!(bad.gate,Gate::Finished);export_pending(&bad,&live,"after44-old-bad");new.restore(saved.clone(),"after-story.19055830").unwrap();assert_eq!(new.gate,Gate::Finished);assert_eq!(new.state,saved.state);
}
#[test]
fn after44_thirteen_new_resources_and_original_closing_cg_tail_restore(){
 let mut d=base();let e=crate::story::Engine::parse(&test_story_fixture("opening-after44-complete-v5.json")).unwrap();let nodes=&e.story.nodes[OLD_MESSAGES..];let rows:serde_json::Value=serde_json::from_str(include_str!("../../assets/art/after44/provenance.json")).unwrap();assert_eq!(rows["assets"].as_array().unwrap().len(),13);
 for row in rows["assets"].as_array().unwrap(){let resource=row["resource"].as_str().unwrap();if resource=="FGNG11"{continue;}let n=nodes.iter().find(|n|n.background==resource||n.portraits.iter().any(|r|r==resource)).unwrap();d.seek(&n.id).unwrap();assert!(d.state.resource==resource||d.state.portraits.iter().any(|r|r==resource));let saved=d.snapshot();d.restore(saved.clone(),&n.id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,&format!("after44-art-{resource}"));}
 d.seek("after-story.19069990").unwrap();let live=d.snapshot();d.advance();let mut reached=false;
 for _ in 0..100{if d.state.resource=="FGNG11"&&matches!(d.gate,Gate::Time{until_ms,..}if until_ms.saturating_sub(d.now_ms)==8000){reached=true;break;}tick(&mut d);}
 assert!(reached);assert!(!d.state.window.shown);assert!(d.state.portraits.is_empty());let saved=d.snapshot();d.restore(saved.clone(),"after-story.19069990").unwrap();assert_eq!(d.snapshot(),saved);export_pending(&d,&live,"after44-art-FGNG11");let now=d.now_ms;tick(&mut d);assert_eq!(d.now_ms,now+8000);assert!(matches!(d.gate,Gate::Time{until_ms,..}if until_ms.saturating_sub(d.now_ms)==3000));let now=d.now_ms;tick(&mut d);assert_eq!(d.now_ms,now+3000);assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state.resource,"FGNG11");println!("AFTER44_TAIL_WAIT 8000 3000 WINDOW_HIDDEN true");
}
