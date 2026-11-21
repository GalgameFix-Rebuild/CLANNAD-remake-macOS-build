use super::*;
use std::collections::HashSet;
const OLD_END: usize = 169805;
fn base() -> Director { Director::parse(&test_fixture("opening-after13-complete-v5.json")).unwrap() }
fn tick(d: &mut Director) -> Vec<Cue> {
    match d.gate {
        Gate::Message => d.advance(),
        Gate::Time { until_ms, .. } => d.tick(until_ms.saturating_sub(d.now_ms)),
        Gate::Ready => d.pump(),
        ref g => panic!("Unexpected {g:?}"),
    }
}
fn until(d: &mut Director, test: impl Fn(&Director) -> bool) {
    for _ in 0..2500 { if test(d) { return; } tick(d); }
    panic!("Missing move-in state {:?}", d.state.message)
}
fn export(d: &Director, name: &str) { export_pending(d, &d.snapshot(), name); }
fn export_pending(d: &Director, pending: &PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_AFTER13_SAVES") {
        let path = std::path::Path::new(&folder); std::fs::create_dir_all(path).unwrap();
        let id = d.state.message.as_deref().unwrap_or("fantasy.01007910");
        let mut e = crate::story::Engine::parse(&test_story_fixture("opening-after13-complete-v5.json")).unwrap();
        e.seek(id).unwrap(); let mut s = e.snapshot(); s.direction = Some(d.snapshot()); s.direction_pending = Some(pending.clone()); s.review = true;
        crate::persistence::write_snapshot(&path.join(format!("{name}.json")), &s).unwrap();
    }
}
#[test]
fn after13_seven_real_profiles_cover_both_choices_and_restore_all_223_messages() {
    let base = base(); println!("AFTER13_FINGERPRINT {}", base.fingerprint);
    let e = crate::story::Engine::parse(&test_story_fixture("opening-after13-complete-v5.json")).unwrap();
    assert!(e.validate_reachable()); base.validate_nodes(&e.story.nodes.iter().map(|n| n.id.clone()).collect::<Vec<_>>()).unwrap();
    let needed: HashSet<_> = base.score.steps[OLD_END..].iter().filter_map(|s| if let Step::Message { node_id, .. } = s { Some(node_id.clone()) } else { None }).collect(); assert_eq!(needed.len(),223);
    let profiles: Vec<crate::profile::Progress> = serde_json::from_str(include_str!("../../assets/direction/after11-review-profiles.json")).unwrap(); assert_eq!(profiles.len(),7);
    let mut covered = HashSet::new(); let mut verifier=base.clone();
    for (index,profile) in profiles.into_iter().enumerate() {
        assert!(profile.after_story_unlocked());
        for choice in 0..2 {
            let mut d=base.clone(); let mut seen=HashSet::new(); let mut menus=0; let mut cues=d.reset_entry("after-story",profile.start_flags()).unwrap();
            for _ in 0..2800 {
                for cue in cues {
                    if let Cue::Message(id)=cue { if needed.contains(&id) {
                        covered.insert(id.clone());seen.insert(id.clone());assert_eq!(d.state.date,"After Story · 5月5日");
                        let saved=d.take_message_snapshot(&id).unwrap();verifier.restore(saved.clone(),&id).unwrap();assert_eq!(verifier.snapshot(),saved);
                    }}
                }
                if d.gate==Gate::Finished {break;}
                cues=if d.gate==Gate::Choice {
                    menus+=1;assert_eq!(d.state.message.as_deref(),Some("after-story.19012370"));assert_eq!(d.choice_options().len(),2);
                    let saved=d.snapshot();verifier.restore(saved.clone(),"after-story.19012370").unwrap();assert_eq!(verifier.snapshot(),saved);
                    if index==0 && choice==0 {export(&d,"after13-choice");}
                    d.choose(choice).unwrap()
                } else {tick(&mut d)};
            }
            assert_eq!(menus,1);assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state.message.as_deref(),Some("after-story.19013300"));
            assert_eq!(seen.contains("after-story.19012420"),choice==0);assert_eq!(seen.contains("after-story.19012620"),choice==1);assert_eq!(seen.contains("after-story.19012920"),choice==1);assert!(seen.contains("after-story.19012950"));
            assert_eq!(d.state.flags.get("@同棲編・パンツ取ろうとした").copied().unwrap_or(0),choice as i32);
            assert!(!d.state.date_visible());export(&d,&format!("after13-profile-{index}-choice-{choice}-finished"));
        }
    }
    assert_eq!(covered,needed);
}
#[test]
fn after13_previous_finished_save_continues_to_calendar_and_old_true_ending_stays_closed() {
    let old=Director::parse(&test_fixture("opening-after12-complete-v5.json")).unwrap();let mut previous=old.clone();let mut d=base();
    previous.seek("after-story.19011010").unwrap();let live=previous.snapshot();d.restore(live.clone(),"after-story.19011010").unwrap();assert_eq!(d.state,live.state);export(&previous,"after13-old-live-opening");
    until(&mut previous,|d|d.gate==Gate::Finished);let saved=previous.snapshot();export_pending(&previous,&live,"after13-old-finished-opening");
    d.restore(saved.clone(),"after-story.19011010").unwrap();assert_eq!(d.gate,Gate::Ready);assert_eq!(d.state,saved.state);
    until(&mut d,|d|d.state.calendar.is_some());assert_eq!(d.state.calendar.as_ref().unwrap().id,"B0505");
    until(&mut d,|d|d.is_message()&&d.state.message.as_deref()==Some("after-story.19011030"));assert_eq!(d.state.date,"After Story · 5月5日");assert_eq!(d.state.flags.get("@日付表示"),Some(&1));assert!(!d.state.date_visible());
    until(&mut d,|d|d.is_message()&&d.state.message.as_deref()==Some("after-story.19011040"));assert!(d.state.date_visible());
    previous=old;previous.seek("misae.10027710").unwrap();until(&mut previous,|d|d.gate==Gate::Finished);let saved=previous.snapshot();d.restore(saved.clone(),"misae.10027710").unwrap();assert_eq!(d.gate,Gate::Finished);assert_eq!(d.state,saved.state);
}
#[test]
fn after13_calendar_room_gesture_and_ceiling_snapshots_keep_the_actual_stage() {
    let mut d=base();d.seek_calendar("B0505").unwrap();d.tick(1370);let id=d.state.message.clone().unwrap();let saved=d.snapshot();d.restore(saved.clone(),&id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,"after13-calendar");
    for (id,bg) in [("after-story.19011040","BG041"),("after-story.19011390","BG044"),("after-story.19011910","BG044N1"),("after-story.19012920","BG044N1"),("after-story.19012950","BG090")] {
        d.seek(id).unwrap();assert_eq!(d.state.resource,bg);let saved=d.snapshot();d.restore(saved.clone(),id).unwrap();assert_eq!(d.snapshot(),saved);export(&d,id);
    }
    d.seek("after-story.19012920").unwrap();assert_eq!(d.state.portraits,vec!["CGNG17EZ"]);assert!(d.state.date_visible());
    d.seek("after-story.19012950").unwrap();assert!(!d.state.date_visible());assert_eq!(d.state.flags.get("@日付表示"),Some(&0));
}
