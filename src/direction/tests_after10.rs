use super::*;
use std::collections::HashSet;
const OLD_END: usize = 168621;
fn base() -> Director {
    Director::parse(&test_fixture("opening-after10-complete-v5.json")).unwrap()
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
    panic!("Missing undated Nagisa-later state {:?}", d.state.message)
}
fn export(d: &Director, name: &str) {
    export_pending(d, &d.snapshot(), name);
}
fn export_pending(d: &Director, pending: &PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_AFTER10_SAVES") {
        let path = std::path::Path::new(&folder);
        std::fs::create_dir_all(path).unwrap();
        let id = d.state.message.as_deref().unwrap_or("fantasy.01007910");
        let mut e =
            crate::story::Engine::parse(&test_story_fixture("opening-after10-complete-v5.json"))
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
fn after10_four_real_profiles_cover_and_restore_all_24_new_messages() {
    let base = base();
    println!("AFTER10_FINGERPRINT {}", base.fingerprint);
    let e = crate::story::Engine::parse(&test_story_fixture("opening-after10-complete-v5.json"))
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
    assert_eq!(needed.len(), 24);
    let profiles: Vec<crate::profile::Progress> = serde_json::from_str(include_str!(
        "../../assets/direction/after02-review-profiles.json"
    ))
    .unwrap();
    assert_eq!(profiles.len(), 4);
    let mut covered = HashSet::new();
    let mut verifier = base.clone();
    for (index, profile) in profiles.into_iter().enumerate() {
        assert!(profile.after_story_unlocked());
        let mut d = base.clone();
        let mut seen = HashSet::new();
        let mut cues = d.reset_entry("after-story", profile.start_flags()).unwrap();
        for _ in 0..2500 {
            for cue in cues {
                if let Cue::Message(id) = cue {
                    if needed.contains(&id) {
                        covered.insert(id.clone());
                        seen.insert(id.clone());
                        assert_eq!(d.state.date, "After Story · 渚·后日");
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
        assert_eq!(d.state.message.as_deref(), Some("after-story.19004880"));
        assert_eq!(seen, needed);

        export(&d, &format!("after10-profile-{index}-finished"));
    }
    assert_eq!(covered, needed);
}
#[test]
fn after10_previous_opening_saves_continue_and_original_school_endings_stay_closed() {
    let old = Director::parse(&test_fixture("opening-after09-complete-v5.json")).unwrap();
    let base = base();
    let mut previous = old.clone();
    previous.seek("after-story.19004630").unwrap();
    let live = previous.snapshot();
    let mut d = base.clone();
    d.restore(live.clone(), "after-story.19004630").unwrap();
    assert_eq!(d.state, live.state);
    assert_eq!(d.now_ms, live.now_ms);
    export(&previous, "after10-old-live-opening");
    until(&mut previous, |d| d.gate == Gate::Finished);
    let saved = previous.snapshot();
    export_pending(&previous, &live, "after10-old-finished-opening");
    d.restore(saved.clone(), "after-story.19004630").unwrap();
    assert_eq!(d.gate, Gate::Ready);
    assert_eq!(d.now_ms, saved.now_ms);
    assert_eq!(d.state, saved.state);
    until(&mut d, |d| {
        d.is_message() && d.state.message.as_deref() == Some("after-story.19004650")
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
fn after10_undated_farewell_restores_without_leaking_the_previous_date_badge() {
    let mut d = base();
    for (id, background) in [
        ("after-story.19004650", "BG007"),
        ("after-story.19004800", "BG001"),
        ("after-story.19004880", "KURO"),
    ] {
        d.seek(id).unwrap();
        assert_eq!(d.state.date, "After Story · 渚·后日");
        assert_eq!(d.state.resource, background);
        assert!(d.state.calendar.is_none());
        assert_eq!(d.state.flags.get("@日付表示"), Some(&0));
        assert!(!d.state.date_visible());
        let saved = d.snapshot();
        d.restore(saved.clone(), id).unwrap();
        assert_eq!(d.snapshot(), saved);
        export(&d, id);
    }
    assert!(d.seek_calendar("B0415").is_err());
}
