use super::*;

#[test]
fn conditional_voice_selection_is_bound_to_the_message_and_its_saved_snapshot() {
    let json = r#"{"steps":[
      {"kind":"branch","left":{"variable":"named"},"op":"==","right":{"literal":0},"false_target":3},
      {"kind":"voice","clip_id":"041400080"},{"kind":"goto","target":4},
      {"kind":"voice","clip_id":"041400100"},
      {"kind":"message","node_id":"spoken"},
      {"kind":"message","node_id":"narration"}
    ]}"#;
    for (named, expected) in [(0, "041400080"), (1, "041400100")] {
        let mut d = Director::parse(json).unwrap();
        d.state.flags.insert("named".into(), named);
        d.pump();
        assert_eq!(d.state.effects.message_voice.as_deref(), Some(expected));
        assert!(d.state.effects.message_voice_bound);
        assert!(d.state.effects.pending_voice.is_none());
        let saved = d.snapshot();
        d.advance();
        assert!(d.state.effects.message_voice.is_none());
        d.restore(saved.clone(), "spoken").unwrap();
        assert_eq!(d.snapshot(), saved);
        assert_eq!(d.state.effects.message_voice.as_deref(), Some(expected));
    }
    let mut d = Director::parse(
        r#"{"steps":[
      {"kind":"voice","clip_id":"241801560","source":{"file":"seen9071.ss","line":599}},
      {"kind":"message","node_id":"narration"}
    ]}"#,
    )
    .unwrap();
    let cues = d.pump();
    assert!(
        cues.iter()
            .any(|c| matches!(c,Cue::Voice(id) if id=="241801560"))
    );
    assert!(d.state.effects.message_voice_bound);
    assert!(d.state.effects.message_voice.is_none());
}

#[test]
fn a_route_calendar_advances_the_date_without_a_main_script_chapter() {
    let mut d=Director::parse(r#"{"steps":[
      {"kind":"chapter","date":"4月24日 · 第十一章"},
      {"kind":"calendar_start","id":"0425","label":"4月25日（周五）","illustration":"SCLAP04","date_resource":"SCLA0425_ZH"},
      {"kind":"message","node_id":"a"}
    ]}"#).unwrap();
    d.reset();
    assert_eq!(d.state.date, "4月25日 · 第十二章");
    let saved = d.snapshot();
    d.restore(saved.clone(), "a").unwrap();
    assert_eq!(d.snapshot(), saved);
}

fn finish_with_choices(d: &mut Director, choices: &mut impl Iterator<Item = usize>) {
    for _ in 0..100000 {
        match d.gate {
            Gate::Message => {
                d.advance();
            }
            Gate::Time { until_ms, .. } => {
                d.tick(until_ms - d.now_ms);
            }
            Gate::Choice => {
                d.choose(choices.next().unwrap_or(0)).unwrap();
            }
            Gate::Ready => {
                d.pump();
            }
            Gate::Finished => return,
        }
    }
    panic!("Route failed to terminate");
}

#[test]
fn completed_april22_saves_resume_their_own_main_or_misae_route() {
    let mut current = Director::parse(&test_fixture("opening-april25-complete-v5.json")).unwrap();
    let route = current.score.review_routes["chapter10.45060"].clone();
    let mut old = Director::parse(&test_fixture("opening-april22-complete-v5.json")).unwrap();
    old.state.flags = route.initial_flags;
    let mut choices = route.choices.into_iter();
    finish_with_choices(&mut old, &mut choices);
    assert_eq!(old.state.flags.get("@日付日"), Some(&22));
    let before = old.snapshot();
    let node = before.state.message.clone().unwrap();
    current.restore(before.clone(), &node).unwrap();
    assert_eq!(current.state.flags, before.state.flags);
    assert_eq!(current.gate, Gate::Ready);
    for _ in 0..2000 {
        if current.state.message.as_deref() == Some("chapter10.45060") {
            break;
        }
        match current.gate {
            Gate::Message => {
                current.advance();
            }
            Gate::Time { until_ms, .. } => {
                current.tick(until_ms - current.now_ms);
            }
            Gate::Choice => {
                current.choose(choices.next().unwrap()).unwrap();
            }
            Gate::Ready => {
                current.pump();
            }
            gate => panic!("Unexpected continuation gate: {gate:?}"),
        }
    }
    assert_eq!(current.state.message.as_deref(), Some("chapter10.45060"));
    assert_eq!(current.state.flags.get("@日付日"), Some(&23));

    let last = old
        .score
        .steps
        .iter()
        .rev()
        .find_map(|step| match step {
            Step::Message { node_id, .. } if node_id.starts_with("misae.") => Some(node_id.clone()),
            _ => None,
        })
        .unwrap();
    old.seek(&last).unwrap();
    finish_with_choices(&mut old, &mut std::iter::empty());
    current.restore(old.snapshot(), &last).unwrap();
    assert_eq!(current.gate, Gate::Ready);
    assert_eq!(current.state.flags.get("@日付日"), Some(&21));
    reach_misae_april22(&mut current);
}

fn reach_misae_april22(d: &mut Director) {
    for _ in 0..100 {
        if d.state.message.as_deref() == Some("misae.10006220") {
            assert_eq!(d.state.flags.get("@日付日"), Some(&22));
            assert_eq!(d.state.flags.get("@日付曜日"), Some(&2));
            assert!(d.state.date.starts_with("4月22日"));
            assert_eq!(d.state.resource, "BG043");
            return;
        }
        match d.gate.clone() {
            Gate::Message => {
                d.advance();
            }
            Gate::Time { until_ms, .. } => {
                d.tick(until_ms - d.now_ms);
            }
            Gate::Ready => {
                d.pump();
            }
            gate => panic!("Misae continuation took another route: {gate:?}"),
        }
    }
    panic!("Misae April 22 continuation was not reached");
}

#[test]
fn released_misae_end_and_transition_saves_continue_without_resetting_live_state() {
    let mut old = Director::parse(&test_fixture("opening-april25-before-misae-v5.json")).unwrap();
    old.seek("misae.10006200").unwrap();
    old.state.flags.insert("preserved-player-state".into(), 93);
    old.advance();
    assert!(matches!(old.gate, Gate::Time { .. }));
    let transition = old.snapshot();
    let mut current = Director::parse(&test_fixture("opening-april25-complete-v5.json")).unwrap();
    current
        .restore(transition.clone(), "misae.10006200")
        .unwrap();
    assert_eq!(current.state, transition.state);
    assert_eq!(current.gate, transition.gate);
    assert_eq!(current.now_ms, transition.now_ms);
    reach_misae_april22(&mut current);
    assert_eq!(current.state.flags.get("preserved-player-state"), Some(&93));

    finish_with_choices(&mut old, &mut std::iter::empty());
    let finished = old.snapshot();
    assert_eq!(finished.gate, Gate::Finished);
    current.restore(finished.clone(), "misae.10006200").unwrap();
    assert_eq!(current.gate, Gate::Ready);
    assert_eq!(current.state, finished.state);
    assert_eq!(current.now_ms, finished.now_ms);
    reach_misae_april22(&mut current);

    // The source's real bad end and the new date-bounded end remain terminal.
    for id in ["misae.10014620", "misae.10014760"] {
        current.seek_on_day(id, 25).unwrap();
        finish_with_choices(&mut current, &mut std::iter::empty());
        let saved = current.snapshot();
        assert_eq!(saved.gate, Gate::Finished);
        current.restore(saved.clone(), id).unwrap();
        assert_eq!(current.snapshot(), saved);
        assert_eq!(current.state.flags.get("@日付日"), Some(&25));
    }
    old.seek_on_day("sunohara-ending.06001960", 23).unwrap();
    finish_with_choices(&mut old, &mut std::iter::empty());
    let short_end = old.snapshot();
    current
        .restore(short_end.clone(), "sunohara-ending.06001960")
        .unwrap();
    assert_eq!(current.gate, Gate::Finished);
    assert_eq!(current.state, short_end.state);
    assert_eq!(current.now_ms, short_end.now_ms);
}

#[test]
fn april25_stage_effects_restore_their_clocks_and_voice_policy_stack() {
    let mut d = Director::parse(r#"{"steps":[
      {"kind":"voice_scene_policy","action":"push"},
      {"kind":"voice_scene_policy","action":"preserve"},
      {"kind":"transfer_student","show":true,"text":"神秘的转校生","japanese":"謎の転校生","duration_ms":4544},
      {"kind":"diagonal_beam","direction":-1,"duration_ms":352},
      {"kind":"continuous_shake","amplitude":10,"period_ms":100},
      {"kind":"message","node_id":"a"},
      {"kind":"continuous_shake","amplitude":0,"period_ms":100},
      {"kind":"transfer_student","show":false,"text":"","japanese":"","duration_ms":4544},
      {"kind":"voice_scene_policy","action":"pop"},
      {"kind":"message","node_id":"b"}
    ]}"#).unwrap();
    d.reset();
    d.tick(175);
    let saved = d.snapshot();
    assert!(saved.state.effects.preserve_scene_voice);
    assert_eq!(saved.state.effects.voice_scene_policy_stack, vec![false]);
    assert_eq!(saved.state.effects.diagonal_beam, Some((0, 352, -1)));
    d.advance();
    assert!(d.state.effects.continuous_shake.is_none());
    assert!(d.state.effects.transfer_student.is_none());
    assert!(!d.state.effects.preserve_scene_voice);
    assert!(d.state.effects.voice_scene_policy_stack.is_empty());
    d.restore(saved.clone(), "a").unwrap();
    assert_eq!(d.snapshot(), saved);
}

#[test]
fn april24_cupboard_crash_keeps_all_fifteen_held_shake_frames() {
    let shake = Shake {
        pattern: 9,
        started_ms: 250,
    };
    let frames = [
        (120., 160.),
        (-80., -120.),
        (-100., 80.),
        (80., -60.),
        (-60., 40.),
        (40., -30.),
        (20., 20.),
        (-15., -15.),
        (-5., 10.),
        (10., -7.),
        (-2., 5.),
        (7., -3.),
        (2., 2.),
        (-2., -1.),
        (1., 1.),
    ];
    for (i, (x, y)) in frames.into_iter().enumerate() {
        for within in [0, 79] {
            assert_eq!(shake.offset(250 + i as u64 * 80 + within), [x, y]);
        }
    }
    assert_eq!(shake.offset(1450), [0., 0.]);
}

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
        assert!(d.state.date.starts_with(&date_label(day)), "{key}");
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
    let mut old = Director::parse(&test_fixture("opening-april15-complete-v5.json")).unwrap();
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
    let mut old = Director::parse(&test_fixture("opening-april18-complete-v5.json")).unwrap();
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
    let mut old = Director::parse(&test_fixture("opening-april21-complete-v5.json")).unwrap();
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

#[test]
fn every_april25_release_ending_resumes_its_own_route_or_stays_a_real_ending() {
    let old_base = Director::parse(&test_fixture("opening-april25-complete-v5.json")).unwrap();
    let current_base = Director::parse(&test_fixture("opening-april26-complete-v5.json")).unwrap();
    for id in &old_base.score.terminal_messages {
        let mut old = old_base.clone();
        old.seek(id).unwrap();
        old.state.flags.insert("preserved-april25-save".into(), 826);
        finish_with_choices(&mut old, &mut std::iter::empty());
        assert_eq!(old.gate, Gate::Finished, "{id}");
        let saved = old.snapshot();
        let mut current = current_base.clone();
        current.restore(saved.clone(), id).unwrap();
        assert_eq!(current.now_ms, saved.now_ms);
        assert_eq!(current.state.flags, saved.state.flags);
        assert_eq!(current.state.music, saved.state.music);
        if current.score.terminal_messages.contains(id) {
            assert_eq!(current.gate, Gate::Finished, "{id}");
            assert_eq!(current.state, saved.state);
            continue;
        }
        assert_eq!(current.gate, Gate::Ready, "{id}");
        for _ in 0..100 {
            if current.state.message.as_deref() != Some(id.as_str()) {
                break;
            }
            match current.gate.clone() {
                Gate::Ready => {
                    current.pump();
                }
                Gate::Time { until_ms, .. } => {
                    current.tick(until_ms - current.now_ms);
                }
                Gate::Message => {
                    current.advance();
                }
                gate => panic!("Route continuation ended early: {id}: {gate:?}"),
            }
        }
        let next = current.state.message.clone().unwrap();
        assert_ne!(&next, id, "{id}");
        assert!(
            current.state.date.starts_with("4月26日"),
            "{id}: {next}: {}",
            current.state.date
        );
        let expected = if id.starts_with("chapter12.tomoyo.") {
            "chapter13.tomoyo."
        } else if id.starts_with("chapter12.ryou.") {
            "chapter13.ryou."
        } else if id.starts_with("chapter12.kotomi.") {
            "chapter13.kotomi."
        } else if id.starts_with("chapter12.yukine.") {
            "chapter13.yukine."
        } else if id.starts_with("kappei.") {
            "kappei.11006600"
        } else if id.starts_with("mei.") {
            "mei.07012810"
        } else {
            "fantasy.01003740"
        };
        assert!(
            next.starts_with(expected),
            "{id}: expected {expected}, got {next}"
        );
        assert_eq!(
            current.state.flags.get("preserved-april25-save"),
            Some(&826)
        );
        let round_trip = current.snapshot();
        current.restore(round_trip.clone(), &next).unwrap();
        assert_eq!(current.snapshot(), round_trip);
    }
}

#[test]
fn sunohara_tremble_levels_loop_the_original_gan_and_round_trip_their_clocks() {
    let bank = AnimationBank::embedded().unwrap();
    for (name, set, period, amplitude) in [("tremble1", 3, 512, 6), ("tremble2", 4, 384, 10)] {
        let json = format!(
            r#"{{"steps":[{{"kind":"portrait_motion","motion":"{name}","duration_ms":{period}}},{{"kind":"message","node_id":"shaking"}}]}}"#
        );
        let mut d = Director::parse(&json).unwrap();
        d.reset();
        for time in [
            0,
            31,
            32,
            63,
            64,
            period - 1,
            period,
            period + 32,
            period * 7 + 32,
        ] {
            d.tick(time - d.now_ms);
            let motion = d.state.portrait_motion.as_ref().unwrap();
            let (actual_set, elapsed) = motion.gan_sample(d.now_ms - motion.started_ms);
            assert_eq!((actual_set, elapsed), (set, time % period));
            let frame = bank.sample("sshren00", actual_set, elapsed).unwrap();
            assert_eq!(
                frame.x,
                if (time / 32) % 2 == 0 {
                    -amplitude
                } else {
                    amplitude
                }
            );
            let saved = d.snapshot();
            d.restore(saved.clone(), "shaking").unwrap();
            assert_eq!(d.snapshot(), saved);
        }
    }
}

#[test]
fn april27_continuations_restore_the_five_affected_april26_saves() {
    let old_base = Director::parse(&test_fixture("opening-april26-complete-v5.json")).unwrap();
    let current_base = Director::parse(&test_fixture("opening-april28-complete-v5.json")).unwrap();
    let april28 = current_base
        .score
        .compatible_revisions
        .iter()
        .find(|r| r.fingerprint == "71957f3b0a5b1c3b")
        .unwrap();
    let mut resumed = 0;
    for id in &old_base.score.terminal_messages {
        if current_base.score.terminal_messages.contains(id)
            || april28.finished_cursors.contains_key(id)
        {
            continue;
        }
        let mut old = old_base.clone();
        old.seek(id).unwrap();
        old.state.flags.insert("preserved-april26-save".into(), 827);
        finish_with_choices(&mut old, &mut std::iter::empty());
        let saved = old.snapshot();
        let mut current = current_base.clone();
        current.restore(saved.clone(), id).unwrap();
        assert_eq!(current.now_ms, saved.now_ms, "{id}");
        assert_eq!(current.state.flags, saved.state.flags, "{id}");
        assert_eq!(current.state.music, saved.state.music, "{id}");
        resumed += 1;
        for _ in 0..100 {
            if current.state.message.as_deref() != Some(id.as_str()) {
                break;
            }
            match current.gate.clone() {
                Gate::Ready => {
                    current.pump();
                }
                Gate::Time { until_ms, .. } => {
                    current.tick(until_ms - current.now_ms);
                }
                Gate::Message => {
                    current.advance();
                }
                gate => panic!("April 27 continuation ended early: {id}: {gate:?}"),
            }
        }
        let next = current.state.message.clone().unwrap();
        let expected = if id.starts_with("chapter13.kotomi.") {
            "chapter14.kotomi."
        } else if id.starts_with("chapter13.fuko.") {
            "chapter14.fuko."
        } else if id.starts_with("nagisa-mei.") {
            "nagisa-mei27."
        } else if id.starts_with("mei.") {
            "mei.07018670"
        } else {
            "chapter14.nagisa."
        };
        assert!(
            next.starts_with(expected),
            "{id}: expected {expected}, got {next}"
        );
        assert_eq!(current.state.date, "4月27日 · 第十四章");
        assert_eq!(current.state.flags.get("@日付日"), Some(&27));
        assert_eq!(current.state.flags.get("@日付曜日"), Some(&0));
        assert_eq!(
            current.state.flags.get("preserved-april26-save"),
            Some(&827)
        );
        let round_trip = current.snapshot();
        current.restore(round_trip.clone(), &next).unwrap();
        assert_eq!(current.snapshot(), round_trip);
    }
    assert_eq!(resumed, 5);
}

#[test]
fn april28_restores_day26_saves_that_skipped_sunday() {
    let old = Director::parse(&test_fixture("opening-april26-complete-v5.json")).unwrap();
    let current = Director::parse(&test_fixture("opening-april28-complete-v5.json")).unwrap();
    for (previous, target) in [
        ("chapter13.68070", "chapter15.68140"),
        ("chapter13.tomoyo.05041680", "chapter15.tomoyo.05041720"),
        ("chapter13.ryou.02042810", "chapter15.ryou.02043650"),
        ("chapter13.yukine.08025470", "chapter15.yukine.08025600"),
        ("chapter13.yukine.08025580", "chapter15.yukine.08025600"),
    ] {
        let mut before = old.clone();
        before.seek(previous).unwrap();
        if previous == "chapter13.yukine.08025470" {
            before
                .state
                .flags
                .insert("@芽衣が来ることになった".into(), 0);
        }
        finish_with_choices(&mut before, &mut std::iter::empty());
        let snapshot = before.snapshot();
        assert_eq!(snapshot.state.message.as_deref(), Some(previous));
        let mut resumed = current.clone();
        resumed.restore(snapshot.clone(), previous).unwrap();
        assert_eq!(resumed.state, snapshot.state);
        assert_eq!(resumed.now_ms, snapshot.now_ms);
        assert_eq!(resumed.gate, Gate::Ready);

        resumed.tick(0);
        for _ in 0..300 {
            if resumed.state.calendar.is_some() {
                break;
            }
            match resumed.gate {
                Gate::Message => {
                    resumed.advance();
                }
                Gate::Time { until_ms, .. } => {
                    resumed.tick(until_ms - resumed.now_ms);
                }
                Gate::Ready => {
                    resumed.pump();
                }
                ref gate => panic!("Calendar not reached: {gate:?}"),
            }
        }
        assert_eq!(resumed.state.calendar.as_ref().unwrap().id, "0428");
        assert_eq!(resumed.state.date, "4月28日 · 第十五章");
        assert_eq!(resumed.state.flags.get("@日付曜日"), Some(&1));
        for _ in 0..1000 {
            if resumed.state.message.as_deref() == Some(target) && resumed.gate == Gate::Message {
                break;
            }
            match resumed.gate {
                Gate::Message => {
                    resumed.advance();
                }
                Gate::Time { until_ms, .. } => {
                    resumed.tick(until_ms - resumed.now_ms);
                }
                Gate::Ready => {
                    resumed.pump();
                }
                ref gate => panic!("Day 28 entry not reached: {gate:?}"),
            }
        }
        assert_eq!(resumed.state.message.as_deref(), Some(target));
        assert_eq!(resumed.gate, Gate::Message);
    }
}

#[test]
fn april27_witness_paths_cover_every_added_message_and_restore_new_choices() {
    use std::collections::{BTreeMap, HashSet};
    let base = Director::parse(&test_fixture("opening-april27-complete-v5.json")).unwrap();
    let mut paths = BTreeMap::new();
    let catalogue: serde_json::Value =
        serde_json::from_str(&test_fixture("opening-april27-complete-v5.json")).unwrap();
    let needed: HashSet<_> = catalogue["review_routes"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, route)| route["day"] == 27)
        .map(|(id, _)| id.clone())
        .collect();
    assert_eq!(needed.len(), 2125);
    for (id, route) in &base.score.review_routes {
        if !needed.contains(id) {
            continue;
        }
        let mut flags: Vec<_> = route
            .initial_flags
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        flags.sort();
        paths.insert((flags, route.choices.clone()), route.clone());
    }
    let mut seen = HashSet::new();
    for route in paths.values() {
        let mut d = base.clone();
        d.state.flags = route.initial_flags.clone();
        let mut choices = route.choices.iter().copied();
        let mut cues = d.pump();
        for _ in 0..40000 {
            for cue in cues {
                if let Cue::Message(id) = cue {
                    if needed.contains(&id) {
                        assert_eq!(d.state.flags.get("@日付日"), Some(&27));
                        seen.insert(id);
                    }
                }
            }
            cues = match d.gate {
                Gate::Message => d.advance(),
                Gate::Time { until_ms, .. } => d.tick(until_ms - d.now_ms),
                Gate::Choice => {
                    if d.state.flags.get("@日付日") == Some(&27) {
                        let saved = d.snapshot();
                        let id = d.state.message.clone().unwrap();
                        d.restore(saved.clone(), &id).unwrap();
                        assert_eq!(d.snapshot(), saved);
                    }
                    d.choose(choices.next().unwrap_or(0)).unwrap()
                }
                Gate::Ready => d.pump(),
                Gate::Finished => break,
            };
        }
        assert_eq!(d.gate, Gate::Finished);
        assert_eq!(d.state.flags.get("@日付日"), Some(&27));
    }
    assert_eq!(seen, needed);
}

#[test]
fn april28_violin_fade_and_botan_spin_round_trip_and_finish() {
    let mut d = Director::parse(
        r#"{"steps":[
      {"kind":"continuous_shake","amplitude":40,"vertical_amplitude":-16,"period_ms":50},
      {"kind":"message","node_id":"violin"},
      {"kind":"continuous_shake","amplitude":0,"period_ms":50,"stop_duration_ms":500},
      {"kind":"message","node_id":"fade"},
      {"kind":"portrait_motion","motion":"spin","duration_ms":540},
      {"kind":"message","node_id":"botan"},
      {"kind":"portrait_motion","motion":"reset","duration_ms":0}
    ]}"#,
    )
    .unwrap();
    d.reset();
    d.tick(123);
    let saved = d.snapshot();
    d.restore(saved.clone(), "violin").unwrap();
    assert_eq!(saved, d.snapshot());
    d.advance();
    d.tick(499);
    assert!(d.state.effects.continuous_shake.is_some());
    let fade = d.snapshot();
    d.restore(fade.clone(), "fade").unwrap();
    assert_eq!(fade, d.snapshot());
    d.tick(1);
    assert!(d.state.effects.continuous_shake.is_none());
    assert!(d.state.effects.continuous_shake_stop.is_none());
    d.advance();
    let spin = d.snapshot();
    d.restore(spin.clone(), "botan").unwrap();
    assert_eq!(spin, d.snapshot());
    assert!(
        d.tick(540)
            .iter()
            .any(|cue| matches!(cue,Cue::Sound{resource,..} if resource=="SWING"))
    );
    d.advance();
    assert!(d.state.portrait_motion.is_none());
    assert_eq!(d.gate, Gate::Finished);
}

#[test]
fn april28_witness_paths_cover_every_added_message_and_restore_new_choices() {
    use std::collections::{BTreeMap, HashSet};
    let base = Director::parse(&test_fixture("opening-april28-complete-v5.json")).unwrap();
    let needed: HashSet<_> = base.score.steps[75963..]
        .iter()
        .filter_map(|s| match s {
            Step::Message { node_id, .. } => Some(node_id.clone()),
            _ => None,
        })
        .collect();
    assert!(needed.len() > 4500);
    let mut paths = BTreeMap::new();
    for id in &needed {
        let route = &base.score.review_routes[id];
        let mut flags: Vec<_> = route
            .initial_flags
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        flags.sort();
        paths.insert((flags, route.choices.clone()), route.clone());
    }
    let mut seen = HashSet::new();
    let mut menus = 0;
    for route in paths.values() {
        let mut d = base.clone();
        d.state.flags = route.initial_flags.clone();
        let mut choices = route.choices.iter().copied();
        let mut cues = d.pump();
        for _ in 0..60000 {
            for cue in cues {
                if let Cue::Message(id) = cue {
                    if needed.contains(&id) {
                        seen.insert(id);
                    }
                }
            }
            cues = match d.gate {
                Gate::Message => d.advance(),
                Gate::Time { until_ms, .. } => d.tick(until_ms - d.now_ms),
                Gate::Choice => {
                    if d.cursor >= 75963 {
                        let saved = d.snapshot();
                        let id = d.state.message.clone().unwrap();
                        d.restore(saved.clone(), &id).unwrap();
                        assert_eq!(saved, d.snapshot());
                        menus += 1;
                    }
                    let Some(chosen) = choices.next() else {
                        break;
                    };
                    d.choose(chosen).unwrap()
                }
                Gate::Ready => d.pump(),
                Gate::Finished => break,
            };
        }
        assert!(matches!(d.gate, Gate::Finished | Gate::Choice));
    }
    assert_eq!(seen, needed);
    assert!(menus > 10);
}

#[test]
fn april28_restores_all_fourteen_previous_boundaries_and_keeps_live_snapshots() {
    let old = Director::parse(&test_fixture("opening-april27-complete-v5.json")).unwrap();
    let current = Director::parse(&test_fixture("opening-april28-complete-v5.json")).unwrap();
    let revision = current
        .score
        .compatible_revisions
        .iter()
        .find(|r| r.fingerprint == "71957f3b0a5b1c3b")
        .unwrap();
    assert_eq!(revision.finished_cursors.len(), 14);
    let mut engine =
        crate::story::Engine::parse(include_str!("../../assets/story/opening.json")).unwrap();
    for id in revision.finished_cursors.keys() {
        let mut before = old.clone();
        before.seek(id).unwrap();
        if id == "chapter13.yukine.08025470" {
            before
                .state
                .flags
                .insert("@芽衣が来ることになった".into(), 0);
        }
        let pending = before.snapshot();
        let mut resumed = current.clone();
        resumed.restore(pending.clone(), id).unwrap();
        assert_eq!(pending.state, resumed.state);
        finish_with_choices(&mut before, &mut std::iter::empty());
        let saved = before.snapshot();
        assert_eq!(saved.state.message.as_deref(), Some(id.as_str()));
        resumed.restore(saved.clone(), id).unwrap();
        assert_eq!(saved.state, resumed.state);
        assert_eq!(saved.now_ms, resumed.now_ms);
        assert_eq!(resumed.gate, Gate::Ready);
        for _ in 0..300 {
            if resumed.state.message.as_deref() != Some(id.as_str()) {
                break;
            }
            match resumed.gate {
                Gate::Message => {
                    resumed.advance();
                }
                Gate::Time { until_ms, .. } => {
                    resumed.tick(until_ms - resumed.now_ms);
                }
                Gate::Ready => {
                    resumed.pump();
                }
                ref gate => panic!("Continuation failed: {id}: {gate:?}"),
            }
        }
        let target = resumed.state.message.clone().unwrap();
        assert_ne!(&target, id);
        assert_eq!(resumed.state.date, "4月28日 · 第十五章");
        let after = resumed.snapshot();
        resumed.restore(after.clone(), &target).unwrap();
        assert_eq!(after, resumed.snapshot());
        if let Ok(folder) = std::env::var("CLANNAD_EXPORT_APRIL28_SAVES") {
            let folder = std::path::Path::new(&folder);
            std::fs::create_dir_all(folder).unwrap();
            engine.seek(id).unwrap();
            let mut slot = engine.snapshot();
            slot.direction = Some(saved);
            slot.direction_pending = Some(pending);
            crate::persistence::write_snapshot(&folder.join(format!("{id}.json")), &slot).unwrap();
            println!("APRIL28_RESUME {id} -> {target}");
        }
    }
}

#[test]
fn april28_local_preview_saves_restart_real_content_and_normalize_history() {
    let mut d = Director::parse(&test_fixture("opening-april28-complete-v5.json")).unwrap();
    d.seek("chapter15.68140").unwrap();
    let mut saved = d.snapshot();
    saved.fingerprint = "108397a8ee0380d3".into();
    saved.state.message = Some("chapter15.main.b".into());
    saved.gate = Gate::Finished;
    saved.cursor = 76072;
    let flags = saved.state.flags.clone();
    let now = saved.now_ms;
    d.restore(saved, "chapter15.68140").unwrap();
    assert_eq!(d.gate, Gate::Ready);
    assert_eq!(d.now_ms, now);
    assert_eq!(d.state.flags, flags);
    let mut engine =
        crate::story::Engine::parse(include_str!("../../assets/story/opening.json")).unwrap();
    let mut snapshot = engine.snapshot();
    snapshot.node_id = "chapter15.main.b".into();
    snapshot.history = vec!["chapter15.main.entry".into()];
    engine.restore(snapshot).unwrap();
    assert_eq!(engine.node().id, "chapter15.68140");
    assert_eq!(engine.snapshot().history, vec!["chapter15.68140"]);
}

#[test]
fn april29_witness_paths_cover_every_added_message_and_restore_new_choices() {
    use std::collections::{BTreeMap, HashSet};
    let base = Director::parse(&test_fixture("opening-april29-complete-v5.json")).unwrap();
    let needed: HashSet<_> = base.score.steps[86070..95074]
        .iter()
        .filter_map(|s| match s {
            Step::Message { node_id, .. } => Some(node_id.clone()),
            _ => None,
        })
        .collect();
    assert!(needed.len() > 4400);
    let mut paths = BTreeMap::new();
    for id in &needed {
        let route = &base.score.review_routes[id];
        let mut flags: Vec<_> = route
            .initial_flags
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        flags.sort();
        paths.insert((flags, route.choices.clone()), route.clone());
    }
    let mut seen = HashSet::new();
    let mut menus = 0;
    for route in paths.values() {
        let mut d = base.clone();
        d.state.flags = route.initial_flags.clone();
        let mut choices = route.choices.iter().copied();
        let mut cues = d.pump();
        for _ in 0..60000 {
            for cue in cues {
                if let Cue::Message(id) = cue {
                    if needed.contains(&id) {
                        seen.insert(id);
                    }
                }
            }
            cues = match d.gate {
                Gate::Message => d.advance(),
                Gate::Time { until_ms, .. } => d.tick(until_ms - d.now_ms),
                Gate::Choice => {
                    if d.cursor >= 86070 {
                        let saved = d.snapshot();
                        let id = d.state.message.clone().unwrap();
                        d.restore(saved.clone(), &id).unwrap();
                        assert_eq!(saved, d.snapshot());
                        menus += 1;
                    }
                    let Some(chosen) = choices.next() else {
                        break;
                    };
                    d.choose(chosen).unwrap()
                }
                Gate::Ready => d.pump(),
                Gate::Finished => break,
            };
        }
        assert!(matches!(d.gate, Gate::Finished | Gate::Choice));
    }
    assert_eq!(seen, needed);
    assert!(menus > 5);
}

#[test]
fn april29_restores_all_twelve_previous_boundaries_and_keeps_live_snapshots() {
    let old = Director::parse(&test_fixture("opening-april28-complete-v5.json")).unwrap();
    let current = Director::parse(&test_fixture("opening-april29-complete-v5.json")).unwrap();
    let revision = current
        .score
        .compatible_revisions
        .iter()
        .find(|r| r.fingerprint == "8be357cb808e568e")
        .unwrap();
    assert!(revision.finished_cursors.len() >= 12);
    let mut engine =
        crate::story::Engine::parse(include_str!("../../assets/story/opening.json")).unwrap();
    for id in revision.finished_cursors.keys().filter(|id| {
        !["chapter15.tomoyo.05042600", "chapter15.yukine.08028490"].contains(&id.as_str())
    }) {
        let mut before = old.clone();
        before.seek(id).unwrap();
        if id == "chapter13.yukine.08025470" {
            before
                .state
                .flags
                .insert("@芽衣が来ることになった".into(), 0);
        }
        let pending = before.snapshot();
        let mut resumed = current.clone();
        resumed.restore(pending.clone(), id).unwrap();
        assert_eq!(pending.state, resumed.state);
        finish_with_choices(&mut before, &mut std::iter::empty());
        let saved = before.snapshot();
        assert_eq!(saved.state.message.as_deref(), Some(id.as_str()));
        resumed.restore(saved.clone(), id).unwrap();
        assert_eq!(saved.state, resumed.state);
        assert_eq!(saved.now_ms, resumed.now_ms);
        assert_eq!(resumed.gate, Gate::Ready);
        for _ in 0..300 {
            if resumed.state.message.as_deref() != Some(id.as_str()) {
                break;
            }
            match resumed.gate {
                Gate::Message => {
                    resumed.advance();
                }
                Gate::Time { until_ms, .. } => {
                    resumed.tick(until_ms - resumed.now_ms);
                }
                Gate::Ready => {
                    resumed.pump();
                }
                ref gate => panic!("Continuation failed: {id}: {gate:?}"),
            }
        }
        let target = resumed.state.message.clone().unwrap();
        assert_ne!(&target, id);
        assert_eq!(resumed.state.date, "4月29日 · 第十六章");
        let after = resumed.snapshot();
        resumed.restore(after.clone(), &target).unwrap();
        assert_eq!(after, resumed.snapshot());
        if let Ok(folder) = std::env::var("CLANNAD_EXPORT_APRIL29_SAVES") {
            let folder = std::path::Path::new(&folder);
            std::fs::create_dir_all(folder).unwrap();
            engine.seek(id).unwrap();
            let mut slot = engine.snapshot();
            slot.direction = Some(saved);
            slot.direction_pending = Some(pending);
            crate::persistence::write_snapshot(&folder.join(format!("{id}.json")), &slot).unwrap();
            println!("APRIL29_RESUME {id} -> {target}");
        }
    }
}

#[test]
fn april29_baseball_credits_and_light_release_restore_their_clocks() {
    let current = Director::parse(&test_fixture("opening-april29-complete-v5.json")).unwrap();
    let mut engine =
        crate::story::Engine::parse(include_str!("../../assets/story/opening.json")).unwrap();
    for (id, ending) in [
        ("chapter16.90400", true),
        ("chapter16.nagisa.18083840", false),
    ] {
        let mut d = current.clone();
        d.seek(id).unwrap();
        d.advance();
        for _ in 0..30 {
            if if ending {
                d.state.effects.baseball_credits.is_some()
            } else {
                d.state.effects.light_release.is_some()
            } {
                break;
            }
            match d.gate {
                Gate::Ready => {
                    d.pump();
                }
                Gate::Time { until_ms, .. } => {
                    d.tick(until_ms - d.now_ms);
                }
                Gate::Message => {
                    d.advance();
                }
                ref gate => panic!("Missing new effect: {id} {gate:?}"),
            }
        }
        if ending {
            assert!(d.state.effects.baseball_credits.is_some());
            assert_eq!(d.state.music.resource.as_deref(), Some("BGM33"));
            assert!(!d.state.music.looping);
            d.tick(44000);
        } else {
            assert!(d.state.effects.light_release.is_some());
            assert_eq!(d.state.flags["@光"], 0);
            assert_eq!(d.state.flags["@風子のために光を使った"], 1);
            d.tick(650);
        }
        let saved = d.snapshot();
        let mut invalid = saved.clone();
        if let Gate::Time {
            ref mut until_ms, ..
        } = invalid.gate
        {
            *until_ms = invalid.now_ms + 140000;
        }
        assert!(current.clone().restore(invalid, id).is_err());
        let mut restored = current.clone();
        restored.restore(saved.clone(), id).unwrap();
        assert_eq!(saved, restored.snapshot());
        if let Ok(folder) = std::env::var("CLANNAD_EXPORT_APRIL29_SCENES") {
            let folder = std::path::Path::new(&folder);
            std::fs::create_dir_all(folder).unwrap();
            engine.seek(id).unwrap();
            let mut slot = engine.snapshot();
            slot.direction = Some(saved);
            slot.direction_pending = None;
            crate::persistence::write_snapshot(
                &folder.join(if ending {
                    "baseball-credits.json"
                } else {
                    "light-release.json"
                }),
                &slot,
            )
            .unwrap();
        }
        finish_with_choices(&mut restored, &mut std::iter::empty());
        if ending {
            assert_eq!(restored.state.flags["@野球エンド見た"], 1);
        }
        assert!(restored.state.effects.baseball_credits.is_none());
        assert!(restored.state.effects.light_release.is_none());
    }
}

#[test]
fn april30_witness_paths_cover_every_added_message_and_restore_new_choices() {
    use std::collections::{BTreeMap, HashSet};
    let base = Director::parse(&test_fixture("opening-april30-complete-v5.json")).unwrap();
    let needed: HashSet<_> = base.score.steps[95074..]
        .iter()
        .filter_map(|s| match s {
            Step::Message { node_id, .. } => Some(node_id.clone()),
            _ => None,
        })
        .collect();
    assert!(needed.len() > 4500);
    let mut paths = BTreeMap::new();
    for id in &needed {
        let route = &base.score.review_routes[id];
        let mut flags: Vec<_> = route
            .initial_flags
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        flags.sort();
        paths.insert((flags, route.choices.clone()), route.clone());
    }
    let mut seen = HashSet::new();
    let mut menus = 0;
    for route in paths.values() {
        let mut d = base.clone();
        d.state.flags = route.initial_flags.clone();
        let mut choices = route.choices.iter().copied();
        let mut cues = d.pump();
        for _ in 0..60000 {
            for cue in cues {
                if let Cue::Message(id) = cue {
                    if needed.contains(&id) {
                        seen.insert(id);
                    }
                }
            }
            cues = match d.gate {
                Gate::Message => d.advance(),
                Gate::Time { until_ms, .. } => d.tick(until_ms - d.now_ms),
                Gate::Choice => {
                    if d.cursor >= 95074 {
                        let saved = d.snapshot();
                        let id = d.state.message.clone().unwrap();
                        d.restore(saved.clone(), &id).unwrap();
                        assert_eq!(saved, d.snapshot());
                        menus += 1;
                    }
                    let Some(chosen) = choices.next() else {
                        break;
                    };
                    d.choose(chosen).unwrap()
                }
                Gate::Ready => d.pump(),
                Gate::Finished => break,
            };
        }
        assert!(matches!(d.gate, Gate::Finished | Gate::Choice));
    }
    assert_eq!(seen, needed);
    assert!(menus > 5);
}

#[test]
fn april30_restores_all_ten_previous_boundaries_and_keeps_live_snapshots() {
    let old = Director::parse(&test_fixture("opening-april29-complete-v5.json")).unwrap();
    let current = Director::parse(&test_fixture("opening-april30-complete-v5.json")).unwrap();
    let revision = current
        .score
        .compatible_revisions
        .iter()
        .find(|r| r.fingerprint == "9f8ebe35efad268f")
        .unwrap();
    assert_eq!(revision.finished_cursors.len(), 10);
    let mut engine =
        crate::story::Engine::parse(include_str!("../../assets/story/opening.json")).unwrap();
    for id in revision.finished_cursors.keys() {
        let mut before = old.clone();
        before.seek(id).unwrap();
        if id == "chapter13.yukine.08025470" {
            before
                .state
                .flags
                .insert("@芽衣が来ることになった".into(), 0);
        }
        let pending = before.snapshot();
        let mut resumed = current.clone();
        resumed.restore(pending.clone(), id).unwrap();
        assert_eq!(pending.state, resumed.state);
        finish_with_choices(&mut before, &mut std::iter::empty());
        let saved = before.snapshot();
        assert_eq!(saved.state.message.as_deref(), Some(id.as_str()));
        resumed.restore(saved.clone(), id).unwrap();
        assert_eq!(saved.state, resumed.state);
        assert_eq!(saved.now_ms, resumed.now_ms);
        assert_eq!(resumed.gate, Gate::Ready);
        for _ in 0..300 {
            if resumed.state.message.as_deref() != Some(id.as_str()) {
                break;
            }
            match resumed.gate {
                Gate::Message => {
                    resumed.advance();
                }
                Gate::Time { until_ms, .. } => {
                    resumed.tick(until_ms - resumed.now_ms);
                }
                Gate::Ready => {
                    resumed.pump();
                }
                ref gate => panic!("Continuation failed: {id}: {gate:?}"),
            }
        }
        let target = resumed.state.message.clone().unwrap();
        assert_ne!(&target, id);
        assert_eq!(resumed.state.date, "4月30日 · 第十七章");
        let after = resumed.snapshot();
        resumed.restore(after.clone(), &target).unwrap();
        assert_eq!(after, resumed.snapshot());
        if let Ok(folder) = std::env::var("CLANNAD_EXPORT_APRIL30_SAVES") {
            let folder = std::path::Path::new(&folder);
            std::fs::create_dir_all(folder).unwrap();
            engine.seek(id).unwrap();
            let mut slot = engine.snapshot();
            slot.direction = Some(saved);
            slot.direction_pending = Some(pending);
            crate::persistence::write_snapshot(&folder.join(format!("{id}.json")), &slot).unwrap();
            println!("APRIL30_RESUME {id} -> {target}");
        }
    }
}

#[test]
fn april30_facial_gan_variants_and_clocks_survive_restore() {
    let bank = AnimationBank::embedded().unwrap();
    let mut d = Director::parse(&test_fixture("opening-april30-complete-v5.json")).unwrap();
    d.seek("chapter17.fuko.04059080").unwrap();
    let motion = d.state.portrait_motion.as_ref().unwrap();
    assert_eq!(motion.motion, "facial2");
    for (elapsed, resource) in [
        (0, "CGSH23"),
        (96, "CGSH23F1"),
        (192, "CGSH23F2"),
        (288, "CGSH23F3"),
        (384, "CGSH23"),
    ] {
        assert_eq!(motion.facial_resource(&bank, elapsed), Some(resource));
        assert!(crate::assets::art(resource).is_some());
        assert_eq!(motion.gan_sample(elapsed), (4, elapsed % 384));
    }
    d.tick(173);
    let saved = d.snapshot();
    d.restore(saved.clone(), "chapter17.fuko.04059080").unwrap();
    assert_eq!(saved, d.snapshot());
    let mut before = d.clone();
    before.tick(221);
    d.tick(221);
    assert_eq!(before.snapshot(), d.snapshot());
}

#[test]
fn april30_continues_skipped_holiday_saves_without_fabricating_a_calendar() {
    let old = Director::parse(&test_fixture("opening-april28-complete-v5.json")).unwrap();
    let current = Director::parse(&test_fixture("opening-april30-complete-v5.json")).unwrap();
    for (id, next, calendar) in [
        (
            "chapter15.tomoyo.05042600",
            "chapter17.tomoyo.05042640",
            true,
        ),
        (
            "chapter15.yukine.08028490",
            "chapter17.yukine.08028510",
            false,
        ),
    ] {
        let mut before = old.clone();
        before.seek(id).unwrap();
        finish_with_choices(&mut before, &mut std::iter::empty());
        assert_eq!(before.gate, Gate::Finished);
        let saved = before.snapshot();
        let mut resumed = current.clone();
        resumed.restore(saved.clone(), id).unwrap();
        assert_eq!(saved.now_ms, resumed.now_ms);
        for _ in 0..200 {
            if resumed.state.message.as_deref() == Some(next) {
                break;
            }
            match resumed.gate {
                Gate::Ready => {
                    resumed.pump();
                }
                Gate::Message => {
                    resumed.advance();
                }
                Gate::Time { until_ms, .. } => {
                    resumed.tick(until_ms - resumed.now_ms);
                }
                ref gate => panic!("Skipped-day continuation failed: {gate:?}"),
            }
        }
        assert_eq!(resumed.state.message.as_deref(), Some(next));
        assert_eq!(resumed.state.date, "4月30日 · 第十七章");
        assert_eq!(resumed.state.flags["@日付日"], 30);
        assert_eq!(resumed.state.flags["@日付表示"] != 0, calendar);
    }
}
