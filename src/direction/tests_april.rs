use super::*;

#[test]
fn shared_review_routes_restore_the_requested_day_and_complete_snapshot() {
    let mut d = Director::embedded().unwrap();
    let routes: Vec<_> = d.score.dated_review_routes.keys().cloned().collect();
    assert!(!routes.is_empty());
    for key in routes {
        let (day, id) = key.split_once(':').unwrap();
        let day: i32 = day.parse().unwrap();
        d.seek_on_day(id, day).unwrap();
        assert_eq!(d.state.message.as_deref(), Some(id));
        assert!(d.state.date.starts_with(&format!("4月{day}日")), "{key}");
        let saved = d.snapshot();
        d.seek("chapter1.00700").unwrap();
        d.restore(saved.clone(), id).unwrap();
        assert_eq!(d.snapshot(), saved, "{key}");
    }
    d.seek_on_day("chapter5.yukine.08000010", 18).unwrap();
    assert_eq!(d.state.resource, "BG019");
    d.seek_on_day("chapter5.yukine.08000010", 19).unwrap();
    assert_eq!(d.state.resource, "BG019C");
}

#[test]
fn a_skipped_day_variant_does_not_change_the_active_background() {
    // seen5418 uses separate April-18/19 branches, then changes expressions.
    let mut d = Director::parse(
        r#"{"steps":[
      {"kind":"assign","variable":"day","value":{"literal":18}},
      {"kind":"prepare_scene","resource":"BG019","filter_mode":"none"},
      {"kind":"scene","resource":"CURRENT","duration_ms":0,"inherit_filter":true},
      {"kind":"branch","left":{"variable":"day"},"op":"==","right":{"literal":19},"false_target":6},
      {"kind":"prepare_scene","resource":"BG019C","filter_mode":"none"},
      {"kind":"scene","resource":"CURRENT","duration_ms":0,"inherit_filter":true},
      {"kind":"scene","resource":"CURRENT","duration_ms":0,"inherit_filter":true},
      {"kind":"message","node_id":"a"}
    ]}"#,
    )
    .unwrap();
    d.reset();
    assert_eq!(d.state.resource, "BG019");
    let saved = d.snapshot();
    d.restore(saved.clone(), "a").unwrap();
    assert_eq!(d.snapshot(), saved);
}

#[test]
fn automatic_lines_keep_separate_replayable_entry_snapshots() {
    let mut d = Director::parse(
        r#"{"steps":[
      {"kind":"message","node_id":"a","wait_for_input":false},
      {"kind":"wait","duration_ms":50},
      {"kind":"message","node_id":"b","wait_for_input":false},
      {"kind":"wait","duration_ms":50},
      {"kind":"message","node_id":"c"}
    ]}"#,
    )
    .unwrap();
    d.reset();
    let a = d.take_message_snapshot("a").unwrap();
    d.tick(100);
    let b = d.take_message_snapshot("b").unwrap();
    let c = d.take_message_snapshot("c").unwrap();
    assert_eq!((a.now_ms, b.now_ms, c.now_ms), (0, 50, 100));
    d.restore(b, "b").unwrap();
    assert!(d.is_message());
    d.advance();
    d.tick(50);
    assert_eq!(d.state.message.as_deref(), Some("c"));
    d.seek("b").unwrap();
    assert!(d.is_message());
    assert_eq!(d.now_ms, 50);
}

#[test]
fn new_comedy_motion_gates_can_be_saved_and_restored() {
    for (motion, duration) in [
        ("dropkick", 280),
        ("giant_swing", 800),
        ("fly", 1000),
        ("bounce", 2700),
    ] {
        let json = serde_json::json!({"steps":[
          {"kind":"message","node_id":"a","wait_for_input":false},
          {"kind":"portrait_motion","motion":motion,"duration_ms":duration},
          {"kind":"message_gate"}
        ]})
        .to_string();
        let mut d = Director::parse(&json).unwrap();
        d.reset();
        let saved = d.snapshot();
        d.restore(saved.clone(), "a").unwrap();
        assert_eq!(d.snapshot(), saved);
    }
}

#[test]
fn the_completed_april15_save_continues_with_the_correct_new_date() {
    let mut old = Director::parse(include_str!(
        "../../assets/direction/opening-april15-complete-v5.json"
    ))
    .unwrap();
    old.reset();
    for _ in 0..10000 {
        match old.gate {
            Gate::Message => {
                old.advance();
            }
            Gate::Time { until_ms, .. } => {
                old.tick(until_ms - old.now_ms);
            }
            Gate::Choice => {
                old.choose(0).unwrap();
            }
            Gate::Ready => {
                old.pump();
            }
            Gate::Finished => break,
        }
    }
    assert_eq!(old.gate, Gate::Finished);
    let saved = old.snapshot();
    let node = saved.state.message.clone().unwrap();
    let mut current = Director::embedded().unwrap();
    current.restore(saved, &node).unwrap();
    assert_eq!(current.gate, Gate::Ready);
    assert!(current.state.date.contains("4月16日"));
}

#[test]
fn rain_envelopes_and_botan_animation_survive_mid_scene_restore() {
    let mut d = Director::parse(
        r#"{"steps":[
      {"kind":"ambient","resource":"AME","channel":0,"fade_ms":2000},
      {"kind":"botan","resource":"CGBT13","gan_set":9,"looping":true},
      {"kind":"message","node_id":"a"},
      {"kind":"ambient_fade","channel":0,"duration_ms":3000},
      {"kind":"botan_stop"},
      {"kind":"message","node_id":"b"}] }"#,
    )
    .unwrap();
    d.reset();
    d.tick(1000);
    assert_eq!(d.state.effects.ambient[&0].gain(d.now_ms), 0.5);
    assert_eq!(d.state.portraits, ["CGBT13"]);
    assert_eq!(d.state.effects.botan.as_ref().unwrap().gan_set, 9);
    let saved = d.snapshot();
    d.advance();
    d.tick(1500);
    assert_eq!(d.state.effects.ambient[&0].gain(d.now_ms), 0.25);
    assert_eq!(d.state.effects.botan.as_ref().unwrap().gan_set, 12);
    let bytes = serde_json::to_string(&saved).unwrap();
    let restored: PlaybackSnapshot = serde_json::from_str(&bytes).unwrap();
    assert_eq!(restored, saved);
    d.restore(restored, "a").unwrap();
    assert_eq!(d.snapshot(), saved);
}

#[test]
fn the_completed_april18_save_continues_into_april19() {
    let mut old = Director::parse(include_str!(
        "../../assets/direction/opening-april18-complete-v5.json"
    ))
    .unwrap();
    old.reset();
    for _ in 0..30000 {
        match old.gate {
            Gate::Message => {
                old.advance();
            }
            Gate::Time { until_ms, .. } => {
                old.tick(until_ms - old.now_ms);
            }
            Gate::Choice => {
                old.choose(0).unwrap();
            }
            Gate::Ready => {
                old.pump();
            }
            Gate::Finished => break,
        }
    }
    assert_eq!(old.gate, Gate::Finished);
    let saved = old.snapshot();
    let node = saved.state.message.clone().unwrap();
    let mut current = Director::embedded().unwrap();
    current.restore(saved, &node).unwrap();
    assert_eq!(current.gate, Gate::Ready);
    assert!(current.state.date.contains("4月19日"));
}

#[test]
fn the_completed_april21_save_continues_into_fantasy_four_and_april22() {
    let mut current = Director::embedded().unwrap();
    let route = current.score.review_routes["chapter9.39910"].clone();
    let mut old = Director::parse(include_str!(
        "../../assets/direction/opening-april21-complete-v5.json"
    ))
    .unwrap();
    old.state.flags = route.initial_flags;
    let mut choices = route.choices.into_iter();
    old.pump();
    for _ in 0..40000 {
        match old.gate {
            Gate::Message => {
                old.advance();
            }
            Gate::Time { until_ms, .. } => {
                old.tick(until_ms - old.now_ms);
            }
            Gate::Choice => {
                old.choose(choices.next().unwrap()).unwrap();
            }
            Gate::Ready => {
                old.pump();
            }
            Gate::Finished => break,
        }
    }
    assert_eq!(old.gate, Gate::Finished);
    assert_eq!(old.state.flags.get("@日付日"), Some(&21));
    let flags = old.state.flags.clone();
    let node = old.state.message.clone().unwrap();
    current.restore(old.snapshot(), &node).unwrap();
    assert_eq!(current.state.flags, flags);
    for _ in 0..1000 {
        if current.state.message.as_deref() == Some("chapter9.39910") {
            break;
        }
        match current.gate {
            Gate::Message => {
                current.advance();
            }
            Gate::Time { until_ms, .. } => {
                current.tick(until_ms - current.now_ms);
            }
            Gate::Ready => {
                current.pump();
            }
            other => panic!("Unexpected continuation gate: {other:?}"),
        }
    }
    assert_eq!(current.state.message.as_deref(), Some("chapter9.39910"));
    assert_eq!(current.state.flags.get("@日付日"), Some(&22));
    assert_eq!(current.state.flags.get("@日付曜日"), Some(&2));
}

#[test]
fn skill_levels_and_new_effects_survive_snapshot_restore() {
    let json = r#"{"steps":[
        {"kind":"assign","variable":"nose","value":{"literal":1}},
        {"kind":"choice","variable":"pick","options":[
            {"text":"nose","level_variable":"nose"},{"text":"leave","level_variable":"leave"}]},
        {"kind":"screen_negative"},
        {"kind":"horizontal_beam","duration_ms":352},
        {"kind":"skill_master","text":"习得","text_id":4000640,"japanese":"習得"},
        {"kind":"wait","duration_ms":1000,"interruptible":true},
        {"kind":"skill_master_end"},{"kind":"message","node_id":"a"}
    ]}"#;
    let mut d = Director::parse(json).unwrap();
    d.pump();
    assert_eq!(d.choice_options()[0].level_suffix(&d.state.flags), " Lv2");
    assert_eq!(d.choice_options()[1].level_suffix(&d.state.flags), " Lv1");
    let saved = d.snapshot();
    d.choose(0).unwrap();
    d.tick(400);
    let active = d.snapshot();
    assert_eq!(d.state.filter_mode, "negative");
    assert!(d.state.effects.skill_master.is_some());
    let mut restored = Director::parse(json).unwrap();
    restored.restore(active.clone(), "a").unwrap();
    assert_eq!(restored.snapshot(), active);
    d.tick(600);
    assert!(d.state.effects.skill_master.is_none());
    restored.restore(saved, "a").unwrap();
    assert_eq!(
        restored.choice_options()[0].level_suffix(&restored.state.flags),
        " Lv2"
    );
}

#[test]
fn waiting_with_nagisa_reaches_the_sunset_cafeteria_through_real_choices() {
    let mut d = Director::embedded().unwrap();
    let route = d.score.review_routes["chapter9.nagisa.18040810"].clone();
    d.state.flags = route.initial_flags;
    let mut choices = route.choices.into_iter();
    d.pump();
    for _ in 0..40000 {
        if d.state.message.as_deref() == Some("fuko-prank2.04001270") {
            break;
        }
        match d.gate {
            Gate::Message => {
                d.advance();
            }
            Gate::Time { until_ms, .. } => {
                d.tick(until_ms - d.now_ms);
            }
            Gate::Choice => {
                let planned = choices.next().unwrap_or(1);
                let id = d.choice_options()[0].text_id;
                d.choose(if id == Some(4000020) || id == Some(4000380) {
                    1
                } else {
                    planned
                })
                .unwrap();
            }
            Gate::Ready => {
                d.pump();
            }
            Gate::Finished => panic!("Sunset waiting route ended early"),
        }
    }
    assert_eq!(d.state.message.as_deref(), Some("fuko-prank2.04001270"));
    assert_eq!(d.state.resource, "BG025BY");
    assert_eq!(d.state.flags.get("@２１日渚の涙パン食べた"), Some(&1));
    let saved = d.snapshot();
    d.restore(saved.clone(), "fuko-prank2.04001270").unwrap();
    assert_eq!(d.snapshot(), saved);
    if let Ok(path) = std::env::var("CLANNAD_APRIL22_SHOT") {
        let mut engine =
            crate::story::Engine::parse(include_str!("../../assets/story/opening.json")).unwrap();
        engine.visit("fuko-prank2.04001270").unwrap();
        let mut snapshot = engine.snapshot();
        snapshot.history.clear();
        snapshot.review = true;
        snapshot.direction = Some(saved);
        crate::persistence::write_snapshot(std::path::Path::new(&path), &snapshot).unwrap();
    }
}

#[test]
fn april22_teacher_shake_uses_all_six_original_held_frames() {
    let s = Shake {
        pattern: 5,
        started_ms: 100,
    };
    for (elapsed, y) in [
        (0, 10.),
        (31, 10.),
        (32, -10.),
        (64, 10.),
        (96, -10.),
        (128, 10.),
        (152, -10.),
        (168, 0.),
    ] {
        assert_eq!(s.offset(100 + elapsed), [0., y]);
    }
}

#[test]
fn wave_sound_is_a_nonlooping_channel_with_a_three_second_saved_fade() {
    let mut d = Director::parse(
        r#"{"steps":[
      {"kind":"sound","resource":"TUNAMI","channel":0},
      {"kind":"message","node_id":"a"},
      {"kind":"ambient_fade","channel":0,"duration_ms":3000},
      {"kind":"wait","duration_ms":3000},
      {"kind":"message","node_id":"b"}]}"#,
    )
    .unwrap();
    d.reset();
    assert!(!d.state.effects.ambient[&0].looping);
    d.advance();
    d.tick(1500);
    assert_eq!(d.state.effects.ambient[&0].gain(d.now_ms), 0.5);
    let saved = d.snapshot();
    d.restore(saved.clone(), "a").unwrap();
    assert_eq!(d.snapshot(), saved);
    d.tick(1500);
    assert_eq!(d.state.effects.ambient[&0].gain(d.now_ms), 0.);
}
