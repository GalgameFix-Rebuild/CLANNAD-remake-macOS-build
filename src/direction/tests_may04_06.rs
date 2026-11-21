use super::*;
use std::collections::{BTreeMap, HashSet};
const OLD_END: usize = 119956;
fn next(d: &mut Director) -> Vec<Cue> {
    match d.gate {
        Gate::Message => d.advance(),
        Gate::Time { until_ms, .. } => d.tick(until_ms.saturating_sub(d.now_ms)),
        Gate::Ready => d.pump(),
        ref g => panic!("Unexpected gate {g:?}"),
    }
}
fn until(d: &mut Director, test: impl Fn(&Director) -> bool) {
    for _ in 0..2500 {
        if test(d) {
            return;
        }
        next(d);
    }
    panic!("Missing new effect at {:?}", d.state.message);
}
fn previous(d: &Director, pc: usize) -> String {
    d.score.steps[..pc]
        .iter()
        .rev()
        .find_map(|s| match s {
            Step::Message { node_id, .. } => Some(node_id.clone()),
            _ => None,
        })
        .unwrap()
}
fn export(d: &Director, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_MAY04_06_SCENES") {
        let folder = std::path::Path::new(&folder);
        std::fs::create_dir_all(folder).unwrap();
        let id = d.state.message.as_ref().unwrap();
        let mut engine =
            crate::story::Engine::parse(&test_story_fixture("opening-may06-complete-v5.json")).unwrap();
        engine.seek(id).unwrap();
        let mut slot = engine.snapshot();
        slot.direction = Some(d.snapshot());
        slot.direction_pending = None;
        crate::persistence::write_snapshot(&folder.join(format!("{name}.json")), &slot).unwrap();
    }
}
#[test]
fn may04_06_all_added_witnesses_and_twelve_reachable_menus_execute_and_restore() {
    let base = Director::parse(&test_fixture("opening-may06-complete-v5.json")).unwrap();
    println!("MAY04_06_FINGERPRINT {}", base.fingerprint);
    let story =
        crate::story::Engine::parse(&test_story_fixture("opening-may06-complete-v5.json")).unwrap();
    let mut ids: Vec<_> = story.story.nodes.iter().map(|n| n.id.clone()).collect();
    base.validate_nodes(&ids).unwrap();
    let count = ids.len();
    ids.swap(count - 1, count - 2);
    assert!(base.validate_nodes(&ids).is_err());
    ids.pop();
    assert!(base.validate_nodes(&ids).is_err());
    let needed: HashSet<_> = base.score.steps[OLD_END..]
        .iter()
        .filter_map(|s| match s {
            Step::Message { node_id, .. } => Some(node_id.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(needed.len(), 6935);
    let mut paths = BTreeMap::new();
    let old_ids: HashSet<_> = base.score.steps[..OLD_END]
        .iter()
        .filter_map(|s| match s {
            Step::Message { node_id, .. } => Some(node_id.as_str()),
            _ => None,
        })
        .collect();
    // Shared files retain old definitions even when a copied branch is
    // dormant in this later-day context. Only observed new-day visits are
    // new replay requirements; every newly defined message is required.
    let dated: HashSet<_> = base
        .score
        .dated_review_routes
        .keys()
        .filter_map(|key| {
            let (day, id) = key.split_once(':').unwrap();
            (34..=36)
                .contains(&day.parse::<i32>().unwrap())
                .then_some(id)
        })
        .collect();
    let needed: HashSet<_> = needed
        .into_iter()
        .filter(|id| !old_ids.contains(id.as_str()) || dated.contains(id.as_str()))
        .collect();
    assert_eq!(needed.len(), 6861);
    let routes = base
        .score
        .review_routes
        .iter()
        .filter(|(id, _)| needed.contains(id.as_str()) && !old_ids.contains(id.as_str()))
        .map(|(_, r)| r)
        .chain(
            base.score
                .dated_review_routes
                .iter()
                .filter(|(key, _)| {
                    let (day, id) = key.split_once(':').unwrap();
                    (34..=36).contains(&day.parse::<i32>().unwrap()) && needed.contains(id)
                })
                .map(|(_, r)| r),
        );
    for r in routes {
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
        for _ in 0..90000 {
            for c in cues {
                if let Cue::Message(id) = c {
                    if d.cursor > OLD_END && needed.contains(&id) {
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
                    let Some(i) = choices.next() else { break };
                    d.choose(i).unwrap()
                }
                Gate::Finished => break,
                _ => next(&mut d),
            };
        }
    }
    assert!(
        seen == needed,
        "Missing new-day witnesses: {:?}",
        needed.difference(&seen).collect::<Vec<_>>()
    );
    assert_eq!(menus.len(), 12);
}
#[test]
fn may04_06_ten_previous_finished_saves_and_live_tomoyo_dispatch_continue() {
    let old = Director::parse(
        &std::fs::read_to_string("assets/direction/opening-may03-complete-v5.json").unwrap(),
    )
    .unwrap();
    let base = Director::parse(&test_fixture("opening-may06-complete-v5.json")).unwrap();
    assert_eq!(old.fingerprint, "2b19d53e9a250b9f");
    let revision = base
        .score
        .compatible_revisions
        .iter()
        .find(|r| r.fingerprint == old.fingerprint)
        .unwrap();
    assert_eq!(revision.finished_cursors.len(), 10);
    for id in revision.finished_cursors.keys() {
        let mut before = old.clone();
        before.seek(id).unwrap();
        let pending = before.snapshot();
        let mut d = base.clone();
        d.restore(pending.clone(), id).unwrap();
        assert_eq!(d.state, pending.state);
        until(&mut before, |d| d.gate == Gate::Finished);
        let saved = before.snapshot();
        d.restore(saved.clone(), id).unwrap();
        assert_eq!(d.state, saved.state);
        assert_eq!(d.now_ms, saved.now_ms);
        until(&mut d, |d| d.state.message.as_deref() != Some(id));
        let target = d.state.message.clone().unwrap();
        let after = d.snapshot();
        d.restore(after.clone(), &target).unwrap();
        assert_eq!(d.snapshot(), after);
        if let Ok(folder) = std::env::var("CLANNAD_EXPORT_MAY04_06_SAVES") {
            let folder = std::path::Path::new(&folder);
            std::fs::create_dir_all(folder).unwrap();
            let mut e =
                crate::story::Engine::parse(&test_story_fixture("opening-may06-complete-v5.json"))
                    .unwrap();
            e.seek(id).unwrap();
            let mut slot = e.snapshot();
            slot.direction = Some(saved);
            slot.direction_pending = Some(pending);
            crate::persistence::write_snapshot(&folder.join(format!("{id}.json")), &slot).unwrap();
        }
        println!("MAY04_06_RESUME {id} -> {target}");
    }
    let id = "chapter20.tomoyo.05053810";
    for (flag, date) in [(0, "5月4日"), (1, "5月5日")] {
        let mut d = old.clone();
        d.seek(id).unwrap();
        until(&mut d, |d| d.gate == Gate::Finished);
        let mut saved = d.snapshot();
        saved
            .state
            .flags
            .insert("@シミュレーションしなかった".into(), flag);
        let mut now = base.clone();
        now.restore(saved, id).unwrap();
        until(&mut now, |d| d.state.message.as_deref() != Some(id));
        assert!(
            now.state.date.starts_with(date),
            "{flag}: {}",
            now.state.date
        );
    }
}
#[test]
fn may04_06_older_may02_nagisa_loss_save_keeps_route_and_clock() {
    let mut old = Director::parse(&test_fixture("opening-may02-complete-v5.json")).unwrap();
    assert_eq!(old.fingerprint, "f485aeb85a0fbc48");
    let id = "nagisa-may-departure.18111700";
    old.seek(id).unwrap();
    let pending = old.snapshot();
    until(&mut old, |d| d.gate == Gate::Finished);
    let saved = old.snapshot();
    let mut now = Director::parse(&test_fixture("opening-may06-complete-v5.json")).unwrap();
    now.restore(saved.clone(), id).unwrap();
    assert_eq!(now.state, saved.state);
    assert_eq!(now.now_ms, saved.now_ms);
    until(&mut now, |d| d.state.message.as_deref() != Some(id));
    assert_eq!(
        now.state.message.as_deref(),
        Some("nagisa-may-departure.18111720")
    );
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_MAY04_06_SAVES") {
        let folder = std::path::Path::new(&folder);
        std::fs::create_dir_all(folder).unwrap();
        let mut e =
            crate::story::Engine::parse(&test_story_fixture("opening-may06-complete-v5.json")).unwrap();
        e.seek(id).unwrap();
        let mut slot = e.snapshot();
        slot.direction = Some(saved);
        slot.direction_pending = Some(pending);
        crate::persistence::write_snapshot(&folder.join("may02-nagisa-loss.json"), &slot).unwrap();
    }
    println!("MAY04_06_RESUME_OLDER may02-nagisa-loss -> nagisa-may-departure.18111720");
}
#[test]
fn may04_06_fuko_teaser_and_finite_violin_shake_keep_saved_clocks() {
    let base = Director::parse(&test_fixture("opening-may06-complete-v5.json")).unwrap();
    let mut d = base.clone();
    let pc = (OLD_END..base.score.steps.len())
        .find(|&i| matches!(base.score.steps[i], Step::FukoTeaser { show: true, .. }))
        .unwrap();
    let id = previous(&base, pc);
    d.seek(&id).unwrap();
    until(&mut d, |d| d.state.effects.fuko_teaser.is_some());
    let title = d.state.effects.fuko_teaser.as_ref().unwrap();
    assert!(title.japanese.contains("ファイナルヒトデ使い"));
    assert_eq!(title.duration_ms, 640);
    d.tick(640);
    assert_eq!(d.gate, Gate::Message);
    assert!(!d.state.window.shown);
    let saved = d.snapshot();
    d.restore(saved.clone(), &id).unwrap();
    assert_eq!(d.snapshot(), saved);
    export(&d, "fuko-teaser");
    until(&mut d, |d| d.state.effects.fuko_teaser.is_none());
    for occurrence in 0..5 {
        let pc = (OLD_END..base.score.steps.len())
            .filter(|&i| matches!(base.score.steps[i], Step::ViolinOneShot { .. }))
            .nth(occurrence)
            .unwrap();
        let expected = match base.score.steps[pc] {
            Step::ViolinOneShot { amplitude, .. } => amplitude,
            _ => unreachable!(),
        };
        let id = previous(&base, pc);
        d.seek(&id).unwrap();
        until(&mut d, |d| {
            d.cursor > pc
                && d.state
                    .effects
                    .continuous_shake
                    .is_some_and(|(_, x, _)| x == expected)
        });
        let (start, x, period) = d.state.effects.continuous_shake.unwrap();
        assert_eq!(period, 50);
        assert_eq!(x, expected);
        assert_eq!(
            d.state.effects.continuous_shake_stop,
            Some((start + 850, 250))
        );
        let saved = d.snapshot();
        let message = d.state.message.clone().unwrap();
        d.restore(saved.clone(), &message).unwrap();
        assert_eq!(d.snapshot(), saved);
        d.tick(925);
        assert!(d.state.effects.continuous_shake.is_some());
        if occurrence == 0 {
            export(&d, "violin-shake-decay");
        }
        d.tick(175);
        assert!(d.state.effects.continuous_shake.is_none());
    }
}
#[test]
fn may04_06_ghost_sound_envelopes_and_fantasy_ix_restore() {
    let base = Director::parse(&test_fixture("opening-may06-complete-v5.json")).unwrap();
    let mut d = base.clone();
    for resource in ["SENRITU", "KYOFU", "UOO"] {
        let pc = (OLD_END..base.score.steps.len())
            .find(|&i| matches!(&base.score.steps[i],Step::Sound{resource:r,..} if r==resource))
            .unwrap();
        let id = previous(&base, pc);
        d.seek(&id).unwrap();
        until(&mut d, |d| {
            d.state
                .effects
                .ambient
                .values()
                .any(|a| a.resource.as_deref() == Some(resource))
        });
        let (channel, a) = d
            .state
            .effects
            .ambient
            .iter()
            .find(|(_, a)| a.resource.as_deref() == Some(resource))
            .unwrap();
        assert!(a.started_ms <= d.now_ms);
        let channel = *channel;
        let saved = d.snapshot();
        let msg = d.state.message.clone().unwrap();
        d.restore(saved.clone(), &msg).unwrap();
        assert_eq!(d.snapshot(), saved);
        if resource == "UOO" {
            until(&mut d, |d| {
                d.state
                    .effects
                    .ambient
                    .get(&channel)
                    .is_some_and(|a| a.fade_duration_ms == 100 && a.fade_to == 0.)
            });
            let a = &d.state.effects.ambient[&channel];
            assert_eq!(a.fade_duration_ms, 100);
            export(&d, "ghost-sound-fade");
        }
    }
    // The historical gamebook UOO remains a normal one-shot cue.
    let mut legacy = base.clone();
    legacy.cursor = base.score.steps[..OLD_END]
        .iter()
        .position(|s| matches!(s,Step::Sound{resource,resumable:false,..} if resource=="UOO"))
        .unwrap();
    legacy.gate = Gate::Ready;
    let cues = legacy.pump();
    assert!(
        cues.iter()
            .any(|c| matches!(c,Cue::Sound{resource,..} if resource=="UOO"))
    );
    assert!(
        !legacy
            .state
            .effects
            .ambient
            .values()
            .any(|a| a.resource.as_deref() == Some("UOO"))
    );
    // IX is called before May 6's calendar; its real predecessor is the
    // Nagisa May-5 ending, not the preceding compiled shared-file block.
    d.seek("chapter22.nagisa.18130490").unwrap();
    until(&mut d, |d| {
        d.state
            .effects
            .fantasy_title
            .as_ref()
            .is_some_and(|f| f.number == 9)
    });
    for phase in 0..3 {
        let saved = d.snapshot();
        let msg = d.state.message.clone().unwrap();
        d.restore(saved.clone(), &msg).unwrap();
        assert_eq!(d.snapshot(), saved);
        if phase == 2 {
            export(&d, "fantasy-ix");
        }
        next(&mut d);
    }
}
#[test]
fn may04_06_yukine_light_is_once_only_and_both_route_credits_restore() {
    let base = Director::parse(&test_fixture("opening-may06-complete-v5.json")).unwrap();
    for (id, route) in [
        ("chapter22.ryou.02073920", "ryou"),
        ("chapter17.yukine.08052890", "yukine"),
    ] {
        let mut d = base.clone();
        d.seek(id).unwrap();
        until(&mut d, |d| d.state.effects.route_credits.is_some());
        d.tick(1750);
        let saved = d.snapshot();
        let msg = d.state.message.clone().unwrap();
        d.restore(saved.clone(), &msg).unwrap();
        assert_eq!(d.snapshot(), saved);
        export(&d, &format!("{route}-credits"));
    }
    let pc = (OLD_END..base.score.steps.len())
        .find(|&i| matches!(base.score.steps[i], Step::LightGain { show: true, .. }))
        .unwrap();
    let id = previous(&base, pc);
    for already in [0, 1] {
        let mut d = base.clone();
        d.seek(&id).unwrap();
        d.state
            .flags
            .insert("@有紀寧の光ゲットした".into(), already);
        let start = d.state.flags.get("@光").copied().unwrap_or(0);
        let mut saw = false;
        for _ in 0..500 {
            if d.state.effects.light_gain.is_some() {
                let first_frame = !saw;
                saw = true;
                let saved = d.snapshot();
                let msg = d.state.message.clone().unwrap();
                d.restore(saved.clone(), &msg).unwrap();
                assert_eq!(d.snapshot(), saved);
                // Native playback must begin before the one-shot HGET cue;
                // a later snapshot correctly does not replay an old cue.
                if first_frame {
                    export(&d, "yukine-light-gain");
                }
            }
            if d.state.effects.route_credits.is_some() {
                break;
            }
            next(&mut d);
        }
        assert_eq!(saw, already == 0);
        assert_eq!(
            d.state.flags.get("@光").copied().unwrap_or(0),
            start + 1 - already
        );
        assert_eq!(d.state.flags["@有紀寧の光ゲットした"], 1);
    }
}
