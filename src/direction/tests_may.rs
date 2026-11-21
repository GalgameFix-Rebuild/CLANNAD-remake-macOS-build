use super::*;
use std::collections::{BTreeMap, HashSet};
const OLD_END: usize = 104095;

fn next(d: &mut Director) -> Vec<Cue> {
    match d.gate {
        Gate::Message => d.advance(),
        Gate::Time { until_ms, .. } => d.tick(until_ms - d.now_ms),
        Gate::Ready => d.pump(),
        ref gate => panic!("Unexpected gate: {gate:?}"),
    }
}
fn export_scene(d: &Director, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_MAY_SCENES") {
        let folder = std::path::Path::new(&folder);
        std::fs::create_dir_all(folder).unwrap();
        let id = d.state.message.as_ref().unwrap();
        let mut engine =
            crate::story::Engine::parse(&test_story_fixture("opening-may02-complete-v5.json")).unwrap();
        engine.seek(id).unwrap();
        let mut slot = engine.snapshot();
        slot.direction = Some(d.snapshot());
        slot.direction_pending = None;
        crate::persistence::write_snapshot(&folder.join(format!("{name}.json")), &slot).unwrap();
    }
}
fn until(d: &mut Director, test: impl Fn(&Director) -> bool) {
    for _ in 0..1000 {
        if test(d) {
            return;
        }
        next(d);
    }
    panic!("Missing effect");
}

#[test]
fn may01_02_witnesses_execute_all_new_messages_and_restore_each_new_menu() {
    let base = Director::parse(&test_fixture("opening-may02-complete-v5.json")).unwrap();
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
    assert_eq!(needed.len(), 5970);
    let mut paths = BTreeMap::new();
    for id in &needed {
        let r = &base.score.review_routes[id];
        let mut f: Vec<_> = r
            .initial_flags
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        f.sort();
        paths.insert((f, r.choices.clone()), r.clone());
    }
    let mut seen = HashSet::new();
    let mut menus = HashSet::new();
    for route in paths.values() {
        let mut d = base.clone();
        d.state.flags = route.initial_flags.clone();
        let mut choices = route.choices.iter().copied();
        let mut cues = d.pump();
        for _ in 0..70000 {
            for cue in cues {
                if let Cue::Message(id) = cue {
                    if needed.contains(&id) {
                        assert!(
                            d.state.date.starts_with("5月1日")
                                || d.state.date.starts_with("5月2日")
                        );
                        seen.insert(id);
                    }
                }
            }
            cues = match d.gate {
                Gate::Choice => {
                    if d.cursor >= OLD_END {
                        let saved = d.snapshot();
                        let id = d.state.message.clone().unwrap();
                        d.restore(saved.clone(), &id).unwrap();
                        assert_eq!(d.snapshot(), saved);
                        menus.insert(d.cursor);
                    }
                    let Some(index) = choices.next() else { break };
                    d.choose(index).unwrap()
                }
                Gate::Finished => break,
                _ => next(&mut d),
            };
        }
    }
    assert_eq!(seen, needed);
    assert_eq!(menus.len(), 7);
}

#[test]
fn may01_02_april30_finished_saves_continue_with_their_live_state() {
    let old = Director::parse(&test_fixture("opening-april30-complete-v5.json")).unwrap();
    let current = Director::parse(&test_fixture("opening-may02-complete-v5.json")).unwrap();
    let revision = current
        .score
        .compatible_revisions
        .iter()
        .find(|r| r.fingerprint == "603301d2bfb9a683")
        .unwrap();
    assert_eq!(old.fingerprint, "603301d2bfb9a683");
    assert_eq!(revision.finished_cursors.len(), 18);
    for id in revision.finished_cursors.keys() {
        let mut before = old.clone();
        before.seek(id).unwrap();
        let pending = before.snapshot();
        let mut resumed = current.clone();
        resumed.restore(pending.clone(), id).unwrap();
        assert_eq!(resumed.state, pending.state);
        until(&mut before, |d| d.gate == Gate::Finished);
        let saved = before.snapshot();
        resumed.restore(saved.clone(), id).unwrap();
        assert_eq!(resumed.state, saved.state);
        assert_eq!(resumed.now_ms, saved.now_ms);
        until(&mut resumed, |d| d.state.message.as_deref() != Some(id));
        let target = resumed.state.message.clone().unwrap();
        assert_eq!(resumed.state.date, "5月1日 · 第十八章");
        let after = resumed.snapshot();
        resumed.restore(after.clone(), &target).unwrap();
        assert_eq!(resumed.snapshot(), after);
        if let Ok(folder) = std::env::var("CLANNAD_EXPORT_MAY_SAVES") {
            let folder = std::path::Path::new(&folder);
            std::fs::create_dir_all(folder).unwrap();
            let mut engine =
                crate::story::Engine::parse(&test_story_fixture("opening-may02-complete-v5.json"))
                    .unwrap();
            engine.seek(id).unwrap();
            let mut slot = engine.snapshot();
            slot.direction = Some(saved);
            slot.direction_pending = Some(pending);
            crate::persistence::write_snapshot(&folder.join(format!("{id}.json")), &slot).unwrap();
            println!("MAY_RESUME {id} -> {target}");
        }
    }
}

#[test]
fn may01_02_op_first_view_rewatch_and_saved_clock_return_to_fantasy_viii() {
    let base = Director::parse(&test_fixture("opening-may02-complete-v5.json")).unwrap();
    let movie_pc = base
        .score
        .steps
        .iter()
        .position(|s| matches!(s, Step::Movie { show: true, .. }))
        .unwrap();
    let id = base.score.steps[..movie_pc]
        .iter()
        .rev()
        .find_map(|s| {
            if let Step::Message { node_id, .. } = s {
                Some(node_id.clone())
            } else {
                None
            }
        })
        .unwrap();
    for rewatch in [false, true] {
        let mut d = base.clone();
        d.seek(&id).unwrap();
        d.state
            .flags
            .insert("@ＯＰムービーを見た".into(), i32::from(rewatch));
        until(&mut d, |d| d.state.effects.movie.is_some());
        assert_eq!(d.state.music.resource.as_deref(), Some("OP00"));
        assert!(!d.state.music.looping);
        assert!(d.state.effects.cursor_hidden);
        assert!(matches!(d.gate,Gate::Time{interruptible,..} if interruptible==rewatch));
        d.tick(15000);
        let saved = d.snapshot();
        d.restore(saved.clone(), &id).unwrap();
        assert_eq!(saved, d.snapshot());
        export_scene(
            &d,
            if rewatch {
                "op-rewatch"
            } else {
                "op-first-view"
            },
        );
        d.advance();
        if !rewatch {
            assert!(d.state.effects.movie.is_some());
            if let Gate::Time { until_ms, .. } = d.gate {
                d.tick(until_ms - d.now_ms);
            }
        }
        until(&mut d, |d| {
            d.state.message.as_deref() == Some("fantasy.01005160")
        });
        assert!(d.state.effects.movie.is_none());
        assert!(!d.state.effects.cursor_hidden);
        assert_eq!(d.state.window.style, "fantasy");
        assert_eq!(d.state.flags["@日付表示"], 0);
        assert_eq!(d.state.date, "5月2日 · 第十九章");
    }
}

#[test]
fn may01_02_mei_credits_light_and_completion_survive_save_restore() {
    let base = Director::parse(&test_fixture("opening-may02-complete-v5.json")).unwrap();
    let id = "mei.07054750";
    for watched in [false, true] {
        let mut d = base.clone();
        d.seek(id).unwrap();
        d.state
            .flags
            .insert("@スタッフロール見た".into(), i32::from(watched));
        let old_light = *d.state.flags.get("@光").unwrap_or(&0);
        until(&mut d, |d| d.state.effects.route_credits.is_some());
        assert!(matches!(d.gate,Gate::Time{interruptible,..} if interruptible==watched));
        d.tick(5000);
        if !watched {
            export_scene(&d, "mei-credits-intro");
        }
        d.tick(40000);
        let saved = d.snapshot();
        d.restore(saved.clone(), id).unwrap();
        assert_eq!(saved, d.snapshot());
        export_scene(
            &d,
            if watched {
                "mei-credits-rewatch"
            } else {
                "mei-credits"
            },
        );
        if watched {
            d.advance();
        } else {
            if let Gate::Time { until_ms, .. } = d.gate {
                d.tick(until_ms - d.now_ms);
            }
        }
        until(&mut d, |d| d.state.effects.light_gain.is_some());
        assert_eq!(d.state.flags["@春原・芽衣シナリオをクリアした"], 1);
        assert_eq!(d.state.flags["@光"], old_light + 1);
        assert!(!d.state.effects.cursor_hidden);
        d.tick(3000);
        let gain = d.snapshot();
        d.restore(gain.clone(), id).unwrap();
        assert_eq!(gain, d.snapshot());
        if !watched {
            export_scene(&d, "mei-light-gain");
        }
        until(&mut d, |d| d.gate == Gate::Finished);
        assert_eq!(d.state.flags["@光"], old_light + 1);
        assert!(d.state.effects.light_gain.is_none());
        assert!(d.state.effects.route_credits.is_none());
        assert_eq!(d.state.resource, "SIRO");
        if !watched {
            export_scene(&d, "mei-ending-finished");
        }
    }
    let mut again = base.clone();
    again.seek(id).unwrap();
    again.state.flags.insert("@スタッフロール見た".into(), 1);
    again
        .state
        .flags
        .insert("@春原・芽衣シナリオをクリアした".into(), 1);
    again.state.flags.insert("@光".into(), 7);
    until(&mut again, |d| d.gate == Gate::Finished);
    assert_eq!(again.state.flags["@光"], 7);
}

#[test]
fn may01_02_calendar_and_hidden_yukine_days_restore_their_actual_month() {
    assert_eq!(calendar_day("0430"), Some(30));
    assert_eq!(calendar_day("0501"), Some(31));
    assert_eq!(calendar_day("0502"), Some(32));
    assert_eq!(calendar_day("0503"), Some(33));
    assert_eq!(calendar_day("😭"), None);
    let mut d = Director::parse(&test_fixture("opening-may02-complete-v5.json")).unwrap();
    for (calendar, id, day) in [
        ("0501", "chapter18.fuko.04063990", 1),
        ("0502", "chapter19.fuko.04067910", 2),
    ] {
        d.seek_calendar(calendar).unwrap();
        assert_eq!(d.state.calendar.as_ref().unwrap().id, calendar);
        assert_eq!(d.state.flags["@日付月"], 5);
        assert_eq!(d.state.flags["@日付日"], day);
        assert!(d.state.date.starts_with(&format!("5月{day}日")));
        let s = d.snapshot();
        // A date card still belongs to the preceding message until the first
        // new line appears; save/restore keeps that existing engine position.
        let previous = s.state.message.clone().unwrap();
        d.restore(s.clone(), &previous).unwrap();
        assert_eq!(s, d.snapshot());
        until(&mut d, |d| d.state.message.as_deref() == Some(id));
        assert!(d.state.date.starts_with(&format!("5月{day}日")));
    }
    for (id, day) in [
        ("chapter17.yukine.08032310", 31),
        ("chapter17.yukine.08037770", 32),
    ] {
        d.seek_on_day(id, day).unwrap();
        assert_eq!(d.state.flags["@日付月"], 5);
        assert_eq!(d.state.flags["@日付日"], day - 30);
        assert_eq!(d.state.flags["@日付表示"], 0);
        assert!(!d.state.date_visible());
        assert!(d.state.date.starts_with(&date_label(day)));
    }
}
