use super::*;
use serde::Deserialize;
use std::sync::LazyLock;

pub(super) const REVIEW_GROUP_LABELS: [&str; 35] = [
    "4月14日",
    "4月15日",
    "4月16日",
    "4月17日",
    "4月18日",
    "早期分支",
    "立绘检查",
    "4月19日",
    "4月20日",
    "4月21日",
    "4月22日",
    "4月23日",
    "4月24日",
    "4月25日",
    "4月26日",
    "4月27日",
    "4月28日",
    "4月29日",
    "4月30日",
    "5月1日",
    "5月2日",
    "5月3日",
    "5月4日",
    "5月5日",
    "5月6日",
    "5月7日",
    "5月8日",
    "5月9日",
    "5月10日",
    "5月11日",
    "5月12日",
    "5月13日",
    "5月14日",
    "5月15日",
    "5月16日",
];

pub(super) fn review_day(group: usize) -> Option<i32> {
    match group {
        0..=4 => Some(14 + group as i32),
        7..=34 => Some(12 + group as i32),
        _ => None,
    }
}

#[derive(Deserialize)]
struct Checkpoint {
    group: usize,
    label: String,
    detail: String,
    node_id: String,
    #[serde(default)]
    calendar: Option<String>,
}
static CHECKPOINTS: LazyLock<Vec<Checkpoint>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/story/checkpoints.json"))
        .expect("chapter checkpoints")
});

pub(super) fn review_layout_offset() -> f32 {
    (REVIEW_GROUP_LABELS.len().div_ceil(11).saturating_sub(2) as f32 * 44.).min(80.)
}

impl Ui {
    /// Inspection entries must not replace the player's normal continue slot.
    pub fn autosave(&mut self) {
        self.record_read();
        self.flush_read_progress();
        if !self.review_mode && self.director.state.message.is_some() {
            self.save(0);
        }
    }

    pub(super) fn review_page_count(&self) -> usize {
        CHECKPOINTS
            .iter()
            .filter(|c| c.group == self.review_group)
            .count()
            .div_ceil(6)
    }

    pub(super) fn draw_continuation(&mut self, f: &mut Frame) {
        self.button(
            f,
            "resume_last",
            "继续上次",
            [110., 175., 220., 46.],
            Action::Continue,
            self.slot(0).exists(),
            true,
        );
        self.button(
            f,
            "browse_saves",
            "读取存档",
            [350., 175., 190., 46.],
            Action::Open(View::Load),
            true,
            false,
        );
        f.text(
            "review_note",
            "选择下方段落检查；正常游戏进度会保留。",
            [600., 184., 550., 32.],
            17.,
            MUTED,
        );
        for (position, i) in (0..=4)
            .chain(7..REVIEW_GROUP_LABELS.len())
            .chain(5..=6)
            .enumerate()
        {
            let label = REVIEW_GROUP_LABELS[i];
            let rect = [
                110. + (position % 11) as f32 * 97.,
                235. + (position / 11) as f32 * 44.,
                91.,
                39.,
            ];
            if self.review_group == i {
                f.rect(rect, [0.72, 0.80, 0.82, 0.35]);
            }
            self.button(
                f,
                &format!("review_group{i}"),
                label,
                rect,
                Action::ReviewGroup(i),
                true,
                false,
            );
        }
        let entries: Vec<_> = CHECKPOINTS
            .iter()
            .filter(|c| c.group == self.review_group)
            .skip(self.review_page * 6)
            .take(6)
            .collect();
        for (i, entry) in entries.iter().enumerate() {
            let x = 110. + (i % 2) as f32 * 535.;
            let y = 332. + review_layout_offset() + (i / 2) as f32 * 82.;
            let rect = [x, y, 515., 72.];
            let hover = contains(rect, self.menu.local_point(false, self.cursor));
            f.rect(rect, [0.17, 0.31, 0.40, if hover { 0.17 } else { 0.065 }]);
            let node = self
                .engine
                .story
                .nodes
                .iter()
                .find(|n| n.id == entry.node_id)
                .expect("checkpoint node");
            if entry.calendar.is_some() {
                f.rect([x + 8., y + 6., 112., 60.], [1., 1., 1., 1.]);
                f.text(
                    format!("calendar_thumbnail{i}"),
                    format!(
                        "{} / {}",
                        entry.calendar.as_deref().unwrap_or("0414")[..2]
                            .parse::<u32>()
                            .unwrap_or(4),
                        entry.calendar.as_deref().unwrap_or("0414")[2..]
                            .parse::<u32>()
                            .unwrap_or(14)
                    ),
                    [x + 24., y + 24., 96., 36.],
                    22.,
                    MUTED,
                );
            } else if node.background == "AKA" {
                f.rect([x + 8., y + 6., 112., 60.], [1., 0., 0., 1.]);
            } else if let Some(art) = clannad_remake::assets::art(&node.background) {
                f.image([x + 8., y + 6., 112., 60.], art.texture, 1.);
            } else {
                let scene = if node.background.is_empty() {
                    node.scene
                } else {
                    resource_scene(&node.background)
                };
                f.image(
                    [x + 8., y + 6., 112., 60.],
                    crate::render::scene_texture(scene),
                    1.,
                );
            }
            f.text(
                format!("checkpoint{i}"),
                &entry.label,
                [x + 138., y + 6., 365., 32.],
                21.,
                if hover { ROSE } else { INK },
            );
            f.text(
                format!("checkpoint_detail{i}"),
                &entry.detail,
                [x + 138., y + 39., 365., 27.],
                15.,
                MUTED,
            );
            self.buttons.push(Button {
                rect,
                action: entry.calendar.as_ref().map_or_else(
                    || Action::Jump(entry.node_id.clone()),
                    |id| Action::Calendar(id.clone()),
                ),
            });
        }
        let pages = self.review_page_count();
        self.button(
            f,
            "review_prev",
            "上一页",
            [110., 605. + review_layout_offset().min(52.), 160., 43.],
            Action::ReviewPage(-1),
            self.review_page > 0,
            false,
        );
        f.text(
            "review_page",
            format!("{} / {}", self.review_page + 1, pages),
            [545., 615. + review_layout_offset().min(52.), 160., 30.],
            18.,
            MUTED,
        );
        self.button(
            f,
            "review_next",
            "下一页",
            [1000., 605. + review_layout_offset().min(52.), 160., 43.],
            Action::ReviewPage(1),
            self.review_page + 1 < pages,
            false,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ui(name: &str) -> (Ui, PathBuf) {
        let p =
            std::env::temp_dir().join(format!("clannad-continue-{name}-{}", std::process::id()));
        (Ui::new(p.clone()).unwrap(), p)
    }
    #[test]
    fn daily_checkpoints_restore_the_selected_day_including_shared_events() {
        let (mut ui, path) = ui("daily-routes");
        for entry in CHECKPOINTS.iter().filter(|entry| entry.calendar.is_none()) {
            let Some(day) = review_day(entry.group) else {
                continue;
            };
            ui.view = View::Continue;
            ui.review_group = entry.group;
            ui.perform(Action::Jump(entry.node_id.clone()));
            assert_eq!(ui.engine.node().id, entry.node_id);
            assert!(
                ui.director
                    .state
                    .date
                    .starts_with(&clannad_remake::direction::date_label(day)),
                "{}",
                entry.node_id
            );
            let saved = ui.director.snapshot();
            ui.director
                .validate_snapshot(&saved, &entry.node_id)
                .unwrap();
        }
        if path.exists() {
            std::fs::remove_dir_all(path).unwrap();
        }
    }
    #[test]
    fn continue_lists_all_checkpoints_and_nested_back_returns_to_hub() {
        let (mut ui, _) = ui("navigation");
        ui.perform(Action::Open(View::Continue));
        assert!(ui.title_background());
        for group in 0..=CHECKPOINTS.iter().map(|c| c.group).max().unwrap() {
            ui.perform(Action::ReviewGroup(group));
            let mut shown = 0;
            for _ in 0..ui.review_page_count() {
                ui.frame();
                shown += ui
                    .buttons
                    .iter()
                    .filter(|b| matches!(b.action, Action::Jump(_) | Action::Calendar(_)))
                    .count();
                ui.perform(Action::ReviewPage(1));
            }
            assert_eq!(
                shown,
                CHECKPOINTS.iter().filter(|c| c.group == group).count()
            );
        }
        ui.perform(Action::Open(View::Load));
        ui.perform(Action::Back);
        assert_eq!(ui.view, View::Continue);
        ui.perform(Action::Back);
        assert_eq!(ui.view, View::Title);
        for c in CHECKPOINTS.iter() {
            if let Some(id) = &c.calendar {
                ui.perform(Action::Calendar(id.clone()));
                assert_eq!(ui.director.state.calendar.as_ref().unwrap().id, *id);
            } else {
                ui.perform(Action::Jump(c.node_id.clone()));
                assert_eq!(ui.engine.node().id, c.node_id);
            }
            ui.frame();
        }
    }
    #[test]
    fn inspection_does_not_overwrite_normal_progress_and_choices_round_trip() {
        let (mut ui, p) = ui("progress");
        ui.perform(Action::Start(false));
        let cues = ui.director.tick(10000);
        ui.apply_cues(cues);
        ui.autosave();
        let normal = std::fs::read(ui.slot(0)).unwrap();
        ui.perform(Action::Jump("chapter1.02520".into()));
        ui.perform(Action::Advance);
        assert_eq!(ui.director.choice_options().len(), 2);
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.perform(Action::Choice(1));
        assert_eq!(ui.engine.node().id, "chapter1.02610");
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        assert!(ui.review_mode);
        ui.perform(Action::Choice(0));
        assert_eq!(ui.engine.node().id, "chapter1.02900");
        ui.perform(Action::Jump("chapter2.ryou.02003200".into()));
        ui.perform(Action::Open(View::Title));
        ui.autosave();
        assert_eq!(normal, std::fs::read(ui.slot(0)).unwrap());
        ui.perform(Action::Continue);
        assert!(!ui.review_mode);
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn calendar_entries_render_dates_restore_mid_animation_and_keep_previous_progress() {
        let (mut ui, p) = ui("calendar");
        for (id, label) in [
            ("0414", "4月14日（周一）"),
            ("0415", "4月15日（周二）"),
            ("0416", "4月16日（周三）"),
            ("0417", "4月17日（周四）"),
            ("0418", "4月18日（周五）"),
            ("0419", "4月19日（周六）"),
            ("0420", "4月20日（周日）"),
            ("0421", "4月21日（周一）"),
            ("0422", "4月22日（周二）"),
            ("0423", "4月23日（周三）"),
            ("0424", "4月24日（周四）"),
            ("0425", "4月25日（周五）"),
            ("0426", "4月26日（周六）"),
            ("0427", "4月27日（周日）"),
        ] {
            ui.perform(Action::Calendar(id.into()));
            let cues = ui.director.tick(2400);
            ui.apply_cues(cues);
            let saved = ui.director.snapshot();
            ui.save(1);
            let frame = ui.frame();
            assert_eq!(
                frame
                    .text
                    .iter()
                    .find(|t| t.id == "calendar.date")
                    .unwrap()
                    .value,
                label
            );
            let cues = ui.director.tick(2200);
            ui.apply_cues(cues);
            ui.load(1);
            assert_eq!(ui.director.snapshot(), saved);
            assert!(ui.review_mode);
            ui.autosave();
            assert!(!ui.slot(0).exists());
            ui.perform(Action::Open(View::Pause));
            assert!(
                ui.frame()
                    .text
                    .iter()
                    .all(|t| !t.id.starts_with("calendar."))
            );
        }
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn loading_pre_calendar_save_migrates_history_and_preserves_live_choice_flags() {
        let (mut ui, p) = ui("legacy-calendar");
        let mut old =
            Director::parse(include_str!("../../assets/direction/opening-v5.json")).unwrap();
        let history = ["chapter1.00700", "chapter1.01490", "chapter1.02390"];
        let mut snapshot = ui.engine.snapshot();
        snapshot.history = history.iter().map(|s| s.to_string()).collect();
        snapshot.direction_history = history
            .iter()
            .map(|id| {
                old.seek(id).unwrap();
                old.snapshot()
            })
            .collect();
        old.seek("chapter1.02520").unwrap();
        old.advance();
        snapshot.node_id = "chapter1.02520".into();
        snapshot.direction = Some(old.snapshot());
        persistence::write_snapshot(&ui.slot(1), &snapshot).unwrap();
        ui.load(1);
        assert_eq!(ui.view, View::Play);
        assert_eq!(ui.director.choice_options().len(), 2);
        assert_eq!(ui.engine.node().id, "chapter1.02520");
        assert_eq!(ui.direction_history.len(), 3);
        ui.perform(Action::Choice(1));
        assert_eq!(ui.engine.node().id, "chapter1.02610");
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn complete_normal_route_with_calendar_history_remains_loadable() {
        use clannad_remake::direction::Gate;
        let (mut ui, p) = ui("whole-route-save");
        ui.perform(Action::Start(false));
        for _ in 0..20000 {
            if ui.view == View::End {
                break;
            }
            match ui.director.gate {
                Gate::Message => {
                    ui.reveal_all = true;
                    ui.perform(Action::Advance);
                }
                Gate::Choice => {
                    ui.perform(Action::Choice(0));
                }
                Gate::Time { until_ms, .. } => {
                    let cues = ui.director.tick(until_ms - ui.director.now_ms);
                    ui.apply_cues(cues);
                }
                _ => panic!("unexpected chapter gate"),
            }
        }
        assert_eq!(ui.view, View::End);
        assert!(std::fs::metadata(ui.slot(0)).unwrap().len() <= persistence::MAX_SAVE_BYTES);
        let saved = persistence::read_snapshot(&ui.slot(0)).unwrap();
        assert!(saved.history.len() > 350);
        ui.perform(Action::Start(false));
        ui.load(0);
        assert_eq!(ui.view, View::End);
        assert_eq!(ui.engine.node().id, saved.node_id);
        assert_eq!(ui.direction_history.len(), saved.history.len());
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn april27_route_with_a_full_rollback_history_fits_and_restores_the_save() {
        use clannad_remake::direction::Gate;
        let score: serde_json::Value =
            serde_json::from_str(include_str!("../../assets/direction/opening.json")).unwrap();
        let route = score["review_routes"]
            .as_object()
            .unwrap()
            .values()
            .filter(|r| r["day"] == 27)
            .max_by_key(|r| r["choices"].as_array().unwrap().len())
            .unwrap();
        let mut choices = serde_json::from_value::<Vec<usize>>(route["choices"].clone())
            .unwrap()
            .into_iter();
        let (mut ui, path) = ui("april27-history");
        ui.view = View::Play;
        ui.director.state.flags = serde_json::from_value(route["initial_flags"].clone()).unwrap();
        let cues = ui.director.tick(0);
        ui.apply_cues(cues);
        for _ in 0..40000 {
            if ui.view == View::End {
                break;
            }
            match ui.director.gate {
                Gate::Message => {
                    ui.reveal_all = true;
                    ui.perform(Action::Advance);
                }
                Gate::Choice => {
                    let fallback = ui
                        .director
                        .choice_options()
                        .iter()
                        .position(|o| o.text_id == Some(4013310))
                        .or_else(|| {
                            ui.director.choice_options().iter().position(|o| {
                                o.level_variable.as_ref().is_some_and(|v| {
                                    *ui.director.state.flags.get(v).unwrap_or(&0) < 2
                                })
                            })
                        })
                        .unwrap_or(0);
                    ui.perform(Action::Choice(choices.next().unwrap_or(fallback)));
                }
                Gate::Time { until_ms, .. } => {
                    let cues = ui.director.tick(until_ms - ui.director.now_ms);
                    ui.apply_cues(cues);
                }
                _ => panic!("unexpected April-27 gate"),
            }
        }
        assert_eq!(ui.view, View::End);
        assert_eq!(ui.director.state.flags.get("@日付日"), Some(&27));
        assert!(std::fs::metadata(ui.slot(0)).unwrap().len() <= persistence::MAX_SAVE_BYTES);
        let saved = persistence::read_snapshot(&ui.slot(0)).unwrap();
        assert_eq!(saved.history.len(), 1000);
        assert_eq!(saved.node_id, ui.engine.node().id);
        assert_eq!(saved.direction.as_ref(), Some(&ui.director.snapshot()));
        ui.perform(Action::Start(false));
        ui.load(0);
        assert_eq!(ui.view, View::End);
        assert_eq!(ui.engine.node().id, saved.node_id);
        assert_eq!(ui.direction_history.len(), saved.history.len());
        assert_eq!(ui.director.snapshot(), saved.direction.unwrap());
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn april27_calendar_and_navigation_restore_the_new_sunday() {
        let (mut ui, path) = ui("april27-calendar");
        ui.view = View::Continue;
        ui.perform(Action::ReviewGroup(15));
        assert!(ui.frame().text.iter().any(|t| t.value == "4月27日"));
        ui.perform(Action::Calendar("0427".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert_eq!(ui.director.state.date, "4月27日 · 第十四章");
        assert_eq!(
            ui.frame()
                .text
                .iter()
                .find(|t| t.id == "calendar.date")
                .unwrap()
                .value,
            "4月27日（周日）"
        );
        let saved = ui.director.snapshot();
        ui.save(1);
        let cues = ui.director.tick(2500);
        ui.apply_cues(cues);
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn april27_choice_save_restores_its_real_gate_and_options() {
        use clannad_remake::direction::Gate;
        let (mut ui, path) = ui("april27-choice");
        ui.view = View::Continue;
        ui.perform(Action::ReviewGroup(15));
        ui.perform(Action::Jump("chapter14.nagisa.18063710".into()));
        ui.reveal_all = true;
        ui.perform(Action::Advance);
        assert_eq!(ui.director.gate, Gate::Choice);
        let labels: Vec<_> = ui
            .director
            .choice_options()
            .iter()
            .map(|o| o.text.clone())
            .collect();
        assert_eq!(labels, ["来当顾客", "来帮忙的"]);
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.perform(Action::Choice(0));
        let first_branch = ui.director.snapshot();
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        assert!(ui.review_mode);
        ui.perform(Action::Choice(1));
        assert_ne!(ui.director.snapshot(), first_branch);
        assert_eq!(ui.director.state.flags.get("@日付日"), Some(&27));
        std::fs::remove_dir_all(path).unwrap();
    }
}

#[cfg(test)]
mod may_tests {
    use super::*;
    #[test]
    fn may01_02_new_checkpoints_and_calendar_thumbnails_use_may_dates() {
        let path =
            std::env::temp_dir().join(format!("clannad-may-continue-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        let mut checked = 0;
        for entry in CHECKPOINTS
            .iter()
            .filter(|e| [19, 20].contains(&e.group) && e.calendar.is_none())
        {
            ui.view = View::Continue;
            ui.review_group = entry.group;
            ui.perform(Action::Jump(entry.node_id.clone()));
            let label = clannad_remake::direction::date_label(review_day(entry.group).unwrap());
            assert!(
                ui.director.state.date.starts_with(&label),
                "{}",
                entry.node_id
            );
            assert_eq!(ui.engine.node().id, entry.node_id);
            checked += 1;
        }
        assert_eq!(checked, 140);
        for (group, thumbnail) in [(19, "5 / 1"), (20, "5 / 2")] {
            ui.perform(Action::Open(View::Continue));
            ui.perform(Action::ReviewGroup(group));
            ui.review_page = 0;
            let frame = ui.frame();
            assert!(
                frame
                    .text
                    .iter()
                    .any(|t| t.id == "calendar_thumbnail0" && t.value == thumbnail)
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS.len(), 28);
        if path.exists() {
            std::fs::remove_dir_all(path).unwrap();
        }
    }
    #[test]
    fn may03_checkpoints_and_saturday_thumbnail_use_the_new_chapter() {
        let path = std::env::temp_dir().join(format!("clannad-may03-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        assert_eq!(review_day(21), Some(33));
        assert_eq!(REVIEW_GROUP_LABELS[21], "5月3日");
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(21));
        ui.review_page = 0;
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 3")
        );
        ui.perform(Action::Calendar("0503".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月3日（周六）")
        );
        for entry in CHECKPOINTS
            .iter()
            .filter(|e| e.group == 21 && e.calendar.is_none())
        {
            ui.perform(Action::Jump(entry.node_id.clone()));
            assert!(ui.director.state.date.starts_with("5月3日"));
            assert_eq!(ui.engine.node().id, entry.node_id);
        }
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may04_06_tests {
    use super::*;
    #[test]
    fn may04_06_three_date_rows_cards_and_pager_do_not_overlap() {
        let path = std::env::temp_dir().join(format!("clannad-may04-06-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        assert_eq!(REVIEW_GROUP_LABELS.len(), 28);
        assert_eq!(review_layout_offset(), 44.);
        for (group, day, thumbnail) in [(22, 34, "5 / 4"), (23, 35, "5 / 5"), (24, 36, "5 / 6")] {
            assert_eq!(review_day(group), Some(day));
            ui.perform(Action::Open(View::Continue));
            ui.perform(Action::ReviewGroup(group));
            ui.review_page = 0;
            let frame = ui.frame();
            assert!(
                frame
                    .text
                    .iter()
                    .any(|t| t.id == "calendar_thumbnail0" && t.value == thumbnail)
            );
            let labels: Vec<_> = ui
                .buttons
                .iter()
                .filter(|b| matches!(b.action, Action::ReviewGroup(_)))
                .collect();
            let cards: Vec<_> = ui
                .buttons
                .iter()
                .filter(|b| matches!(b.action, Action::Jump(_) | Action::Calendar(_)))
                .collect();
            assert_eq!(labels.len(), 25);
            assert_eq!(cards.len(), 6);
            let bottom = labels
                .iter()
                .map(|b| b.rect[1] + b.rect[3])
                .fold(0., f32::max);
            let first = cards.iter().map(|b| b.rect[1]).fold(720., f32::min);
            assert!(bottom < first);
            let bottom = cards
                .iter()
                .map(|b| b.rect[1] + b.rect[3])
                .fold(0., f32::max);
            for b in ui
                .buttons
                .iter()
                .filter(|b| matches!(b.action, Action::ReviewPage(_)))
            {
                assert!(b.rect[1] > bottom);
                assert!(b.rect[1] + b.rect[3] <= 720.);
            }
        }
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may07_tests {
    use super::*;
    #[test]
    fn may07_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may07-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["150700000", "250700740", "241801560"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS.len(), 28);
        assert_eq!(REVIEW_GROUP_LABELS[25], "5月7日");
        assert_eq!(review_day(25), Some(37));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(25));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 7")
        );
        assert_eq!(
            ui.buttons
                .iter()
                .filter(|b| matches!(b.action, Action::ReviewGroup(_)))
                .count(),
            28
        );
        assert_eq!(review_layout_offset(), 44.);
        ui.perform(Action::Calendar("0507".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月7日（周三）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may08_tests {
    use super::*;
    #[test]
    fn may08_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may08-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["150800000", "450800000", "650800000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS.len(), 28);
        assert_eq!(REVIEW_GROUP_LABELS[26], "5月8日");
        assert_eq!(review_day(26), Some(38));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(26));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 8")
        );
        assert_eq!(
            ui.buttons
                .iter()
                .filter(|b| matches!(b.action, Action::ReviewGroup(_)))
                .count(),
            28
        );
        assert_eq!(review_layout_offset(), 44.);
        ui.perform(Action::Calendar("0508".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月8日（周四）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may09_tests {
    use super::*;
    #[test]
    fn may09_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may09-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["250900000", "350900000", "450900000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS.len(), 28);
        assert_eq!(REVIEW_GROUP_LABELS[27], "5月9日");
        assert_eq!(review_day(27), Some(39));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(27));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 9")
        );
        assert_eq!(
            ui.buttons
                .iter()
                .filter(|b| matches!(b.action, Action::ReviewGroup(_)))
                .count(),
            28
        );
        assert_eq!(review_layout_offset(), 44.);
        ui.perform(Action::Calendar("0509".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月9日（周五）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may10_tests {
    use super::*;
    #[test]
    fn may10_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may10-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["251000000", "351000000", "651000000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS.len(), 29);
        assert_eq!(REVIEW_GROUP_LABELS[28], "5月10日");
        assert_eq!(review_day(28), Some(40));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(28));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 10")
        );
        assert_eq!(
            ui.buttons
                .iter()
                .filter(|b| matches!(b.action, Action::ReviewGroup(_)))
                .count(),
            29
        );
        assert_eq!(review_layout_offset(), 44.);
        ui.perform(Action::Calendar("0510".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月10日（周六）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may11_tests {
    use super::*;
    #[test]
    fn may11_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may11-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["151100000", "251100000", "651100000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS.len(), 30);
        assert_eq!(REVIEW_GROUP_LABELS[29], "5月11日");
        assert_eq!(review_day(29), Some(41));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(29));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 11")
        );
        assert_eq!(
            ui.buttons
                .iter()
                .filter(|b| matches!(b.action, Action::ReviewGroup(_)))
                .count(),
            30
        );
        assert_eq!(review_layout_offset(), 44.);
        ui.perform(Action::Calendar("0511".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月11日（周日）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may12_tests {
    use super::*;
    #[test]
    fn may12_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may12-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["151200000", "351200000", "651200000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS.len(), 31);
        assert_eq!(REVIEW_GROUP_LABELS[30], "5月12日");
        assert_eq!(review_day(30), Some(42));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(30));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 12")
        );
        assert_eq!(
            ui.buttons
                .iter()
                .filter(|b| matches!(b.action, Action::ReviewGroup(_)))
                .count(),
            31
        );
        assert_eq!(review_layout_offset(), 44.);
        ui.perform(Action::Calendar("0512".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月12日（周一）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may13_tests {
    use super::*;
    #[test]
    fn may13_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may13-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["151300000", "351300000", "651300000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS.len(), 32);
        assert_eq!(REVIEW_GROUP_LABELS[31], "5月13日");
        assert_eq!(review_day(31), Some(43));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(31));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 13")
        );
        assert_eq!(
            ui.buttons
                .iter()
                .filter(|b| matches!(b.action, Action::ReviewGroup(_)))
                .count(),
            32
        );
        assert_eq!(review_layout_offset(), 44.);
        ui.perform(Action::Calendar("0513".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月13日（周二）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may14_tests {
    use super::*;
    #[test]
    fn may14_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may14-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["151400020", "351400000", "651400000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS.len(), 33);
        assert_eq!(REVIEW_GROUP_LABELS[32], "5月14日");
        assert_eq!(review_day(32), Some(44));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(32));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 14")
        );
        assert_eq!(
            ui.buttons
                .iter()
                .filter(|b| matches!(b.action, Action::ReviewGroup(_)))
                .count(),
            33
        );
        assert_eq!(review_layout_offset(), 44.);
        ui.perform(Action::Calendar("0514".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月14日（周三）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may15_tests {
    use super::*;
    #[test]
    fn may15_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may15-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["151500000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS.len(), 34);
        assert_eq!(REVIEW_GROUP_LABELS[33], "5月15日");
        assert_eq!(review_day(33), Some(45));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(33));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 15")
        );
        assert_eq!(
            ui.buttons
                .iter()
                .filter(|b| matches!(b.action, Action::ReviewGroup(_)))
                .count(),
            34
        );
        assert_eq!(review_layout_offset(), 80.);
        let content_bottom = ui
            .buttons
            .iter()
            .filter(|b| matches!(b.action, Action::Jump(_) | Action::Calendar(_)))
            .map(|b| b.rect[1] + b.rect[3])
            .fold(0., f32::max);
        let pagination: Vec<_> = ui
            .buttons
            .iter()
            .filter(|b| matches!(b.action, Action::ReviewPage(_)))
            .collect();
        assert!(!pagination.is_empty());
        for b in pagination {
            assert!(b.rect[1] >= content_bottom + 8.);
            assert!(b.rect[1] + b.rect[3] <= 704.);
        }
        ui.perform(Action::Calendar("0515".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月15日（周四）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may16_tests {
    use super::*;
    #[test]
    fn may16_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may16-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["151600000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS.len(), 35);
        assert_eq!(REVIEW_GROUP_LABELS[34], "5月16日");
        assert_eq!(review_day(34), Some(46));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(34));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 16")
        );
        assert_eq!(
            ui.buttons
                .iter()
                .filter(|b| matches!(b.action, Action::ReviewGroup(_)))
                .count(),
            35
        );
        assert_eq!(review_layout_offset(), 80.);
        let content_bottom = ui
            .buttons
            .iter()
            .filter(|b| matches!(b.action, Action::Jump(_) | Action::Calendar(_)))
            .map(|b| b.rect[1] + b.rect[3])
            .fold(0., f32::max);
        let pagination: Vec<_> = ui
            .buttons
            .iter()
            .filter(|b| matches!(b.action, Action::ReviewPage(_)))
            .collect();
        assert!(!pagination.is_empty());
        for b in pagination {
            assert!(b.rect[1] >= content_bottom + 8.);
            assert!(b.rect[1] + b.rect[3] <= 704.);
        }
        ui.perform(Action::Calendar("0516".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月16日（周五）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}
