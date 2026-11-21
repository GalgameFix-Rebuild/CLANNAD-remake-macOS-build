use super::*;
use std::collections::HashSet;
const OLD_END: usize = 167559;
fn base() -> Director {
    Director::parse(&test_fixture("opening-after01-complete-v5.json")).unwrap()
}
fn next(d: &mut Director) -> Vec<Cue> {
    match d.gate {
        Gate::Message => d.advance(),
        Gate::Time { until_ms, .. } => d.tick(until_ms.saturating_sub(d.now_ms)),
        Gate::Ready => d.pump(),
        ref g => panic!("Unexpected After Story gate {g:?}"),
    }
}
fn until(d: &mut Director, test: impl Fn(&Director) -> bool) {
    for _ in 0..1500 {
        if test(d) {
            return;
        }
        next(d);
    }
    panic!("Missing After Story state {:?}", d.state.message);
}
fn export(d: &Director, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_AFTER01_SAVES") {
        let path = std::path::Path::new(&folder);
        std::fs::create_dir_all(path).unwrap();
        let id = d.state.message.as_deref().unwrap_or("fantasy.01007910");
        let mut engine =
            crate::story::Engine::parse(&test_story_fixture("opening-after01-complete-v5.json"))
                .unwrap();
        engine.seek(id).unwrap();
        let mut saved = engine.snapshot();
        saved.direction = Some(d.snapshot());
        saved.direction_pending = Some(d.snapshot());
        saved.review = true;
        crate::persistence::write_snapshot(&path.join(format!("{name}.json")), &saved).unwrap();
    }
}
fn profiles() -> Vec<crate::profile::Progress> {
    serde_json::from_str(include_str!(
        "../../assets/direction/after01-review-profiles.json"
    ))
    .unwrap()
}
#[test]
fn after01_both_real_profiles_cover_all_150_messages_and_restore() {
    let base = base();
    println!("AFTER01_FINGERPRINT {}", base.fingerprint);
    let story =
        crate::story::Engine::parse(&test_story_fixture("opening-after01-complete-v5.json"))
            .unwrap();
    assert!(story.validate_reachable());
    base.validate_nodes(
        &story
            .story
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
    assert_eq!(needed.len(), 150);
    let mut seen = HashSet::new();
    let mut verifier = base.clone();
    for (i, profile) in profiles().into_iter().enumerate() {
        assert!(profile.after_story_unlocked());
        let mut d = base.clone();
        let mut local = HashSet::new();
        let mut cues = d.reset_entry("after-story", profile.start_flags()).unwrap();
        for _ in 0..2000 {
            for cue in cues {
                if let Cue::Message(id) = cue {
                    assert!(needed.contains(&id));
                    local.insert(id.clone());
                    seen.insert(id.clone());
                    let saved = d.take_message_snapshot(&id).unwrap();
                    verifier.restore(saved.clone(), &id).unwrap();
                    assert_eq!(verifier.snapshot(), saved);
                    assert_eq!(d.state.date, "After Story · 开篇");
                }
            }
            if d.gate == Gate::Finished {
                break;
            }
            cues = next(&mut d);
        }
        assert_eq!(d.gate, Gate::Finished);
        assert_eq!(d.state.message.as_deref(), Some("after-story.19001170"));
        assert_eq!(d.state.flags.get("@編目"), Some(&1));
        assert_eq!(local.contains("fantasy.01008100"), i == 1);
        assert_eq!(local.contains("fantasy.01008220"), i == 0);
        assert_eq!(
            d.state.flags.get("@芳野に学生編で出会った"),
            profile.flags.get("@@芳野に学生編で出会った")
        );
        export(&d, &format!("after01-profile-{i}-finished"));
    }
    assert_eq!(seen, needed);
}
#[test]
fn after01_notice_title_pending_save_and_bakery_shots_restore() {
    let base = base();
    let profile = profiles().remove(0);
    let mut d = base.clone();
    d.reset_entry("after-story", profile.start_flags()).unwrap();
    d.tick(400);
    assert!(d.state.message.is_none());
    let saved = d.snapshot();
    d.restore(saved.clone(), "fantasy.01007910").unwrap();
    assert_eq!(d.snapshot(), saved);
    export(&d, "after01-before-first-message");
    until(&mut d, |d| {
        d.state
            .effects
            .graphic_captions
            .iter()
            .any(|c| c.resource == "AFTER_INHERIT")
    });
    assert!(matches!(
        d.gate,
        Gate::Time {
            interruptible: false,
            ..
        }
    ));
    export(&d, "after01-inherit-notice");
    let saved = d.snapshot();
    assert!(d.advance().is_empty());
    d.restore(saved.clone(), "fantasy.01007910").unwrap();
    assert_eq!(d.snapshot(), saved);
    until(&mut d, |d| {
        d.state
            .effects
            .fantasy_title
            .as_ref()
            .is_some_and(|t| t.number == 11 && t.text_started_ms.is_some())
    });
    let saved = d.snapshot();
    assert!(!saved.state.return_stack.is_empty());
    d.restore(saved.clone(), "fantasy.01007910").unwrap();
    assert_eq!(d.snapshot(), saved);
    export(&d, "after01-fantasy-title");
    for id in [
        "fantasy.01007910",
        "after-story.19000030",
        "after-story.19000050",
        "after-story.19000220",
        "after-story.19000590",
        "after-story.19000870",
        "after-story.19001170",
    ] {
        let mut d = base.clone();
        d.seek(id).unwrap();
        let saved = d.snapshot();
        d.restore(saved.clone(), id).unwrap();
        assert_eq!(d.snapshot(), saved);
        export(&d, id);
    }
}
#[test]
fn after01_all_school_ends_stay_closed_and_live_school_saves_keep_their_stage() {
    let old = Director::parse(&test_fixture("opening-school-routes-complete-v5.json")).unwrap();
    let base = base();
    for id in [
        "misae.10027710",
        "kappei.11032260",
        "yukimura-ending.09002590",
        "chapter31.nagisa.18149930",
    ] {
        let mut d = old.clone();
        d.seek(id).unwrap();
        until(&mut d, |d| d.gate == Gate::Finished);
        let saved = d.snapshot();
        let mut now = base.clone();
        now.restore(saved.clone(), id).unwrap();
        assert_eq!(now.gate, Gate::Finished);
        assert_eq!(now.state, saved.state);
        export(&d, &format!("after01-closed-{id}"));
    }
    let mut d = old;
    d.seek("chapter35.fuko.04106690").unwrap();
    let saved = d.snapshot();
    let mut now = base;
    now.restore(saved.clone(), "chapter35.fuko.04106690")
        .unwrap();
    assert_eq!(now.state, saved.state);
    assert_eq!(now.gate, saved.gate);
    assert_eq!(now.now_ms, saved.now_ms);
}
