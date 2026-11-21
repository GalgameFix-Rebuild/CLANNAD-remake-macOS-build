use super::*;
use std::collections::HashSet;
const OLD_END: usize = 168671;
fn base() -> Director {
    Director::parse(&test_fixture("opening-after11-complete-v5.json")).unwrap()
}
fn tick(d: &mut Director) -> Vec<Cue> {
    match d.gate {
        Gate::Message => d.advance(),
        Gate::Time { until_ms, .. } => d.tick(until_ms.saturating_sub(d.now_ms)),
        Gate::Ready => d.pump(),
        ref g => panic!("Unexpected {g:?}"),
    }
}
fn until(d: &mut Director, test: impl Fn(&Director) -> bool) {
    for _ in 0..2500 {
        if test(d) {
            return;
        }
        tick(d);
    }
    panic!("Missing work-introduction state {:?}", d.state.message)
}
fn export(d: &Director, name: &str) {
    export_pending(d, &d.snapshot(), name);
}
fn export_pending(d: &Director, pending: &PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_AFTER11_SAVES") {
        let path = std::path::Path::new(&folder);
        std::fs::create_dir_all(path).unwrap();
        let id = d.state.message.as_deref().unwrap_or("fantasy.01007910");
        let mut e =
            crate::story::Engine::parse(&test_story_fixture("opening-after11-complete-v5.json"))
                .unwrap();
        e.seek(id).unwrap();
        let mut s = e.snapshot();
        s.direction = Some(d.snapshot());
        s.direction_pending = Some(pending.clone());
        s.review = true;
        crate::persistence::write_snapshot(&path.join(format!("{name}.json")), &s).unwrap();
    }
}
#[test]
fn after11_seven_real_profiles_cover_and_restore_all_411_new_messages() {
    let base = base();
    println!("AFTER11_FINGERPRINT {}", base.fingerprint);
    let e = crate::story::Engine::parse(&test_story_fixture("opening-after11-complete-v5.json"))
        .unwrap();
    assert!(e.validate_reachable());
    base.validate_nodes(
        &e.story
            .nodes
            .iter()
            .map(|n| n.id.clone())
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let needed: HashSet<_> = base.score.steps[OLD_END..]
        .iter()
        .filter_map(|s| {
            if let Step::Message { node_id, .. } = s {
                Some(node_id.clone())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(needed.len(), 411);
    let profiles: Vec<crate::profile::Progress> = serde_json::from_str(include_str!(
        "../../assets/direction/after11-review-profiles.json"
    ))
    .unwrap();
    assert_eq!(profiles.len(), 7);
    let mut covered = HashSet::new();
    let mut verifier = base.clone();
    for (index, profile) in profiles.into_iter().enumerate() {
        assert!(profile.after_story_unlocked());
        let met = profile.flags.get("@@芳野に学生編で出会った").copied().unwrap_or(0) == 1;
        let basketball = profile.flags.get("@@バスケメンバー芳野に決定").copied().unwrap_or(0) == 1;
        let left = profile.flags.get("@@芳野と会ったが手伝わずに去った").copied().unwrap_or(0) == 1;
        let mut d = base.clone();
        let mut seen = HashSet::new();
        let mut cues = d.reset_entry("after-story", profile.start_flags()).unwrap();
        for _ in 0..2500 {
            for cue in cues {
                if let Cue::Message(id) = cue {
                    if needed.contains(&id) {
                        covered.insert(id.clone());
                        seen.insert(id.clone());
                        assert_eq!(d.state.date, "After Story · 开始工作的契机");
                        let saved = d.take_message_snapshot(&id).unwrap();
                        verifier.restore(saved.clone(), &id).unwrap();
                        assert_eq!(verifier.snapshot(), saved);
                    }
                }
            }
            if d.gate == Gate::Finished {
                break;
            }
            cues = tick(&mut d);
        }
        assert_eq!(d.gate, Gate::Finished);
        assert_eq!(d.state.message.as_deref(), Some("after-story.19009060"));
        assert!(seen.contains("after-story.19004900"));
        assert_eq!(seen.contains("after-story.19005010"), met);
        assert_eq!(seen.contains("after-story.19005290"), basketball);
        assert_eq!(seen.contains("after-story.19005530"), !met);
        assert_eq!(seen.contains("after-story.19005920"), !met && left);
        assert_eq!(seen.contains("after-story.19006100"), !met && !left);
        assert_eq!(seen.contains("after-story.19006570"), !met && left);
        for id in ["after-story.19006970", "after-story.19007440", "after-story.19007780", "after-story.19009060"] {
            assert!(seen.contains(id));
        }

        export(&d, &format!("after11-profile-{index}-finished"));
    }
    assert_eq!(covered, needed);
}
#[test]
fn after11_previous_opening_saves_continue_and_original_school_endings_stay_closed() {
    let old = Director::parse(&test_fixture("opening-after10-complete-v5.json")).unwrap();
    let base = base();
    let mut previous = old.clone();
    previous.seek("after-story.19004880").unwrap();
    let live = previous.snapshot();
    let mut d = base.clone();
    d.restore(live.clone(), "after-story.19004880").unwrap();
    assert_eq!(d.state, live.state);
    assert_eq!(d.now_ms, live.now_ms);
    export(&previous, "after11-old-live-opening");
    until(&mut previous, |d| d.gate == Gate::Finished);
    let saved = previous.snapshot();
    export_pending(&previous, &live, "after11-old-finished-opening");
    d.restore(saved.clone(), "after-story.19004880").unwrap();
    assert_eq!(d.gate, Gate::Ready);
    assert_eq!(d.now_ms, saved.now_ms);
    assert_eq!(d.state, saved.state);
    until(&mut d, |d| {
        d.is_message() && d.state.message.as_deref() == Some("after-story.19004900")
    });
    assert_eq!(d.state.resource, "BG007");
    assert!(!d.state.date_visible());
    assert!(d.state.calendar.is_none());
    let mut oldest = Director::parse(&test_fixture("opening-after01-complete-v5.json")).unwrap();
    oldest.seek("after-story.19001170").unwrap();
    until(&mut oldest, |d| d.gate == Gate::Finished);
    d.restore(oldest.snapshot(), "after-story.19001170")
        .unwrap();
    assert_eq!(d.gate, Gate::Ready);
    until(&mut d, |d| {
        d.is_message() && d.state.message.as_deref() == Some("after-story.19001190")
    });
    assert_eq!(d.state.date, "After Story · 4月5日");
    for id in ["misae.10027710"] {
        let mut previous = old.clone();
        previous.seek(id).unwrap();
        until(&mut previous, |d| d.gate == Gate::Finished);
        let saved = previous.snapshot();
        d.restore(saved.clone(), id).unwrap();
        assert_eq!(d.gate, Gate::Finished);
        assert_eq!(d.state, saved.state);
    }
}
#[test]
fn after11_new_park_room_and_family_scenes_restore_with_date_hidden() {
    let mut d = base();
    for (id, background) in [
        ("after-story.19005210", "BG038"),
        ("after-story.19007440", "BG044Z"),
        ("after-story.19007780", "BG002N1"),
        ("after-story.19008220", "BG007"),
        ("after-story.19009060", "BG002"),
    ] {
        d.seek(id).unwrap();
        assert_eq!(d.state.date, "After Story · 开始工作的契机");
        assert_eq!(d.state.resource, background);
        assert!(d.state.calendar.is_none());
        assert_eq!(d.state.flags.get("@日付表示"), Some(&0));
        assert!(!d.state.date_visible());
        let saved = d.snapshot();
        d.restore(saved.clone(), id).unwrap();
        assert_eq!(d.snapshot(), saved);
        export(&d, id);
    }
}
#[test]
fn after11_new_profiles_replay_actual_school_choices_through_nagisa_ending() {
    let profiles: Vec<crate::profile::Progress> = serde_json::from_str(include_str!(
        "../../assets/direction/after11-review-profiles.json")).unwrap();
    let proof: serde_json::Value = serde_json::from_str(include_str!(
        "../../assets/direction/after11-profile-witnesses.json")).unwrap();
    let school = Director::parse(&test_fixture("opening-school-routes-complete-v5.json")).unwrap();
    for (index, row) in proof["additional_profiles"].as_array().unwrap().iter().enumerate() {
        let mut d = school.clone();
        // New-game source defaults are overlaid by the real persistent profile,
        // including its round counter, exactly as in the witness construction.
        let mut flags: std::collections::HashMap<String, i32> =
            serde_json::from_value(proof["school_initial_flags"].clone()).unwrap();
        flags.extend(profiles[0].flags.clone());
        d.reset_with_flags(flags);
        let mut choices = row["choices"].as_array().unwrap().iter();
        for _ in 0..100_000 {
            if d.gate == Gate::Finished { break; }
            if d.gate == Gate::Choice {
                d.choose(choices.next().expect("recorded original choice").as_u64().unwrap() as usize).unwrap();
            } else { tick(&mut d); }
        }
        assert_eq!(d.gate, Gate::Finished);
        assert_eq!(d.state.message.as_deref(), Some("chapter31.nagisa.18149930"));
        assert!(choices.next().is_none());
        for (key, value) in &profiles[index + 4].flags {
            assert_eq!(d.state.flags.get(key), Some(value), "{index}: {key}");
        }
    }
}
