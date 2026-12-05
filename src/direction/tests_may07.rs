use super::*;
use std::collections::{BTreeMap, HashSet};
const OLD_END: usize = 132910;
fn next(d: &mut Director) -> Vec<Cue> {
    match d.gate {
        Gate::Message => d.advance(),
        Gate::Time { until_ms, .. } => d.tick(until_ms.saturating_sub(d.now_ms)),
        Gate::Ready => d.pump(),
        ref gate => panic!("Unexpected gate {gate:?}"),
    }
}
fn until(d: &mut Director, test: impl Fn(&Director) -> bool) {
    for _ in 0..2500 {
        if test(d) {
            return;
        }
        next(d);
    }
    panic!("Missing May 7 position {:?}", d.state.message);
}
fn export_old(d: &Director, pending: PlaybackSnapshot, name: &str) {
    if let Ok(folder) = std::env::var("CLANNAD_EXPORT_MAY07_SAVES") {
        let folder = std::path::Path::new(&folder);
        std::fs::create_dir_all(folder).unwrap();
        let id = d.state.message.as_ref().unwrap();
        let mut engine =
            crate::story::Engine::parse(&test_story_fixture("opening-may07-complete-v5.json")).unwrap();
        engine.seek(id).unwrap();
        let mut slot = engine.snapshot();
        slot.direction = Some(d.snapshot());
        slot.direction_pending = Some(pending);
        crate::persistence::write_snapshot(&folder.join(format!("{name}.json")), &slot).unwrap();
    }
}
#[test]
fn may07_all_1017_messages_and_the_choice_execute_and_restore() {
    let base = Director::parse(&test_fixture("opening-may07-complete-v5.json")).unwrap();
    println!("MAY07_FINGERPRINT {}", base.fingerprint);
    let story =
        crate::story::Engine::parse(&test_story_fixture("opening-may07-complete-v5.json")).unwrap();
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
        .filter_map(|s| match s {
            Step::Message { node_id, .. } => Some(node_id.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(needed.len(), 1017);
    // Check the changed linker interface with both new art files and one
    // unchanged shared sprite; no historical image decoding is needed.
    for resource in ["BG029", "CGKY30A", "CGSH10"] {
        let art = crate::assets::art(resource).unwrap();
        assert_eq!(art.bytes.load().unwrap().as_ref(), std::fs::read(art.path).unwrap().as_slice());
    }
    let mut paths = BTreeMap::new();
    for (id, r) in &base.score.review_routes {
        if !needed.contains(id) {
            continue;
        }
        let mut flags: Vec<_> = r
            .initial_flags
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        flags.sort();
        paths.insert((flags, r.choices.clone()), r.clone());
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
                    if needed.contains(&id) {
                        assert!(d.state.date.starts_with("5月7日"));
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
    assert_eq!(seen, needed);
    assert_eq!(menus.len(), 1);
}
#[test]
fn may07_six_previous_finished_saves_continue_and_two_skipped_days_stay_closed() {
    let old = Director::parse(&test_fixture("opening-may06-complete-v5.json")).unwrap();
    assert_eq!(old.fingerprint, "6ed313a3ca6fa895");
    let base = Director::parse(&test_fixture("opening-may07-complete-v5.json")).unwrap();
    let revision = base
        .score
        .compatible_revisions
        .iter()
        .find(|r| r.fingerprint == old.fingerprint)
        .unwrap();
    assert_eq!(revision.finished_cursors.len(), 6);
    for id in revision.finished_cursors.keys() {
        let mut before = old.clone();
        if id == "chapter23.ryou.02079130" {
            // The first visit to this shared line belongs to the kiss path.
            // Recreate the authored no-kiss choice to obtain its actual
            // finished save, rather than changing a flag on a fake history.
            let route = before.score.review_routes[id].clone();
            before.state.flags = route.initial_flags;
            let mut choices = route.choices.into_iter();
            before.pump();
            for _ in 0..90000 {
                if before.is_message() && before.state.message.as_deref() == Some(id) {
                    break;
                }
                if before.gate == Gate::Choice {
                    let recorded = choices.next().unwrap();
                    let no_kiss = matches!(&before.score.steps[before.cursor-1],Step::Choice{options,..} if options.iter().any(|o|o.text_id==Some(2072140)));
                    before.choose(if no_kiss { 1 } else { recorded }).unwrap();
                } else {
                    next(&mut before);
                }
            }
            assert_eq!(before.state.message.as_deref(), Some(id.as_str()));
            assert_eq!(
                before
                    .state
                    .flags
                    .get("@椋とキスをした")
                    .copied()
                    .unwrap_or(0),
                0
            );
        } else {
            before.seek(id).unwrap();
        }
        let pending = before.snapshot();
        let mut now = base.clone();
        now.restore(pending.clone(), id).unwrap();
        assert_eq!(now.state, pending.state);
        until(&mut before, |d| d.gate == Gate::Finished);
        assert_eq!(before.state.message.as_deref(), Some(id.as_str()));
        export_old(&before, pending, id);
        let saved = before.snapshot();
        now.restore(saved.clone(), id).unwrap();
        assert_eq!(now.state, saved.state);
        assert_eq!(now.now_ms, saved.now_ms);
        until(&mut now, |d| d.state.message.as_deref() != Some(id));
        let target = now.state.message.clone().unwrap();
        assert!(target.starts_with("chapter24."));
        assert!(now.state.date.starts_with("5月7日"));
        let resumed = now.snapshot();
        now.restore(resumed.clone(), &target).unwrap();
        assert_eq!(now.snapshot(), resumed);
        println!("MAY07_RESUME {id} -> {target}");
    }
    for id in ["chapter23.tomoyo.05059480", "chapter23.tomoyo.05063210"] {
        let mut before = old.clone();
        before.seek(id).unwrap();
        let pending = before.snapshot();
        until(&mut before, |d| d.gate == Gate::Finished);
        export_old(&before, pending, id);
        let saved = before.snapshot();
        let mut now = base.clone();
        now.restore(saved.clone(), id).unwrap();
        assert_eq!(now.gate, Gate::Finished);
        assert_eq!(now.state, saved.state);
        assert_eq!(now.cursor, base.score.steps.len());
        println!("MAY07_CLOSED {id}");
    }
}
#[test]
fn may07_two_sports_hits_keep_effect_voices_and_saved_clocks_separate_from_narration() {
    let base = Director::parse(&test_fixture("opening-may07-complete-v5.json")).unwrap();
    let hits: Vec<_> = (OLD_END..base.score.steps.len())
        .filter(|&i| matches!(&base.score.steps[i],Step::Combo{action,..} if action=="medium"))
        .collect();
    assert_eq!(hits.len(), 2);
    for (pc, voice) in hits.into_iter().zip(["250700260", "250700740"]) {
        let id = base.score.steps[..pc]
            .iter()
            .rev()
            .find_map(|s| match s {
                Step::Message { node_id, .. } => Some(node_id.clone()),
                _ => None,
            })
            .unwrap();
        let mut d = base.clone();
        d.seek(&id).unwrap();
        let mut cues = Vec::new();
        for _ in 0..100 {
            if d.cursor > pc && d.state.effects.combo.visible {
                break;
            }
            cues.extend(next(&mut d));
        }
        assert!(d.state.effects.combo.visible);
        assert_eq!(d.state.effects.combo.hits, 1);
        assert!(cues.iter().any(|c| matches!(c,Cue::Voice(id) if id==voice)));
        assert!(
            cues.iter()
                .any(|c| matches!(c,Cue::Sound{resource,..} if resource=="DOGUSI"))
        );
        assert_eq!(d.state.effects.pending_voice, None);
        d.tick(120);
        let saved = d.snapshot();
        d.restore(saved.clone(), &id).unwrap();
        assert_eq!(d.snapshot(), saved);
        until(&mut d, |d| d.state.message.as_deref() != Some(id.as_str()));
        assert!(!d.state.effects.combo.visible);
        if voice == "250700740" {
            assert_eq!(
                d.state.message.as_deref(),
                Some("chapter24.tomoyo.05064970")
            );
            assert_eq!(d.state.effects.message_voice, None);
            export_old(&d, d.snapshot(), "narration-after-kendo");
        }
    }
}
