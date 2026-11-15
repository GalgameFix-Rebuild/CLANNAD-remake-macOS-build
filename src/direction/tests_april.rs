use super::*;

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
