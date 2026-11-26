use super::*;
use clannad_remake::profile::Progress;

pub(super) fn load(path: &std::path::Path, director: &Director) -> Progress {
    let mut progress: Progress = crate::settings::read_json(path)
        .ok()
        .flatten()
        .unwrap_or_default();
    progress.normalize(director.persistent_flags());
    if !path.exists() {
        if let Some(parent) = path.parent() {
            if let Ok(entries) = std::fs::read_dir(parent) {
                let mut files: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
                files.sort_by_key(|file| {
                    (
                        file.metadata().and_then(|m| m.modified()).ok(),
                        file.clone(),
                    )
                });
                for file in files {
                    let name = file.file_name().unwrap_or_default().to_string_lossy();
                    if name == "progress.json"
                        || (name.starts_with("slot-") && name.ends_with(".json"))
                    {
                        if let Ok(saved) = clannad_remake::persistence::read_snapshot(&file) {
                            if !saved.review {
                                if let Some(stage) = saved.direction {
                                    progress
                                        .observe(&stage.state.flags, director.persistent_flags());
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if !path.exists() && !progress.flags.is_empty() {
        let _ = crate::settings::write_json(path, &progress);
    }
    progress
}
impl Ui {
    pub(super) fn install_story_globals(&mut self) {
        if self.review_mode || self.story_progress.flags.is_empty() {
            return;
        }
        self.director
            .state
            .flags
            .extend(self.story_progress.start_flags());
    }
    pub(super) fn sync_story_progress(&mut self) {
        if self.review_mode {
            return;
        }
        if self
            .story_progress
            .observe(&self.director.state.flags, self.director.persistent_flags())
        {
            self.write_story_progress();
        }
    }

    pub(super) fn restore_ending_progress(&mut self) {
        if self.review_mode { return; }
        // The finished script will not run again. Keep its snapshot intact and
        // prefer newer profile values (especially light counts) when importing it.
        let mut flags = self.director.state.flags.clone();
        flags.extend(self.story_progress.flags.clone());
        if self.director.state.flags.get("@トゥルーエンドを見た") == Some(&1) {
            flags.insert("@トゥルーエンドを見た".into(), 1);
        }
        if self.story_progress.observe(&flags, self.director.persistent_flags()) {
            self.write_story_progress();
        }
    }

    fn write_story_progress(&mut self) {
        self.achievements.observe_progress(&self.story_progress, true);
        if let Err(error) = crate::settings::write_json(&self.story_progress_path, &self.story_progress) {
            self.notify(format!("通关进度保存失败：{error}"));
        }
    }

    pub(super) fn start_after_story(&mut self) -> Signal {
        let Some(first) = self.director.entry_first_message("after-story").map(str::to_owned) else {
            self.notify("缺少 After Story 剧情入口");
            return Signal::None;
        };
        self.stop_skipping();
        self.review_mode = false;
        self.timeline.journal.cursor = None;
        self.automatic = false;
        self.navigation.clear();
        self.engine.seek(&first).expect("After Story entry");
        self.direction_history.clear();
        self.departure = None;
        self.audio.play_voice(None);
        self.audio.stop_ambient();
        self.audio.stop_music();
        self.hidden = false;
        self.view = View::Play;
        self.last_tick = Instant::now();
        let cues = self
            .director
            .reset_entry("after-story", self.story_progress.start_flags())
            .expect("After Story score");
        self.apply_cues(cues);
        Signal::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clannad_remake::direction::Gate;
    fn tick(ui: &mut Ui) {
        let cues = match ui.director.gate {
            Gate::Message => ui.director.advance(),
            Gate::Time { until_ms, .. } => ui
                .director
                .tick(until_ms.saturating_sub(ui.director.now_ms)),
            Gate::Ready => ui.director.tick(0),
            ref g => panic!("Unexpected {g:?}"),
        };
        ui.apply_cues(cues);
    }
    #[test]
    fn after01_title_starts_after_story_with_empty_progress() {
        let (mut ui, path) = super::super::tests::temporary_ui("after-story-fresh");
        assert!(ui.story_progress.flags.is_empty());
        ui.title.finish();
        ui.frame();
        ui.perform(ui.after_story_button());
        ui.tick_title(1000);
        assert_eq!(ui.view, View::Play);
        assert!(!ui.review_mode);
        for _ in 0..1500 {
            if ui.director.state.message.as_deref() == Some("after-story.19000030") {
                break;
            }
            tick(&mut ui);
        }
        assert_eq!(ui.director.state.message.as_deref(), Some("after-story.19000030"));
        assert!(!ui.story_progress.after_story_unlocked());
        if path.exists() {
            std::fs::remove_dir_all(path).unwrap();
        }
    }
    #[test]
    fn after01_title_inherits_existing_progress_and_early_saves_survive_restart() {
        let path =
            std::env::temp_dir().join(format!("clannad-after01-title-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        let mut profiles: Vec<Progress> = serde_json::from_str(include_str!(
            "../../assets/direction/after01-review-profiles.json"
        ))
        .unwrap();
        ui.story_progress = profiles.remove(1);
        crate::settings::write_json(&ui.story_progress_path, &ui.story_progress).unwrap();
        drop(ui);
        let mut ui = Ui::new(path.clone()).unwrap();
        ui.title.finish();
        let f = ui.frame();
        let after_word = crate::title_lettering::Word::AfterStory.layout();
        assert!(after_word.letters.iter().all(|letter| f.quads.iter().any(|q|
            q.texture == crate::render::TITLE_LETTERS_TEXTURE && q.uv == letter.uv)));
        ui.perform(ui.after_story_button());
        ui.tick_title(1000);
        assert_eq!(ui.view, View::Play);
        assert!(!ui.review_mode);
        assert!(ui.director.state.message.is_none());
        let pending = ui.director.snapshot();
        ui.save(1);
        ui.load(1);
        assert_eq!(ui.director.snapshot(), pending);
        for _ in 0..1500 {
            if ui.director.state.message.as_deref() == Some("after-story.19000030") {
                break;
            }
            tick(&mut ui);
        }
        assert_eq!(ui.engine.node().id, "after-story.19000030");
        assert_eq!(
            ui.director.state.flags.get("@ヒトデは親父にあげた"),
            Some(&1)
        );
        let saved = ui.director.snapshot();
        ui.save(2);
        ui.perform(Action::Start(false));
        assert_eq!(
            ui.director.state.flags.get("@美佐枝シナリオをクリアした"),
            Some(&1)
        );
        ui.load(2);
        assert_eq!(ui.director.snapshot(), saved);
        for _ in 0..3 {
            tick(&mut ui);
        }
        // A later original global assignment must survive a history rollback.
        ui.director
            .state
            .flags
            .insert("@ヒトデは親父にあげた".into(), 0);
        ui.sync_story_progress();
        ui.perform(Action::Rollback);
        assert_eq!(
            ui.director.state.flags.get("@ヒトデは親父にあげた"),
            Some(&0)
        );
        assert_eq!(ui.story_progress.flags["@ヒトデは親父にあげた"], 0);
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after01_inspection_does_not_grant_unlock_progress_and_sidebar_stays_inside() {
        let path =
            std::env::temp_dir().join(format!("clannad-after01-review-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));
        ui.menu.tick(1000, true);
        let frame = ui.frame();
        let button = ui
            .buttons
            .iter()
            .find(|b| matches!(b.action, Action::ReviewGroup(37)))
            .unwrap();
        assert!(button.rect[1] + button.rect[3] <= 654.);
        assert!(frame.text.iter().any(|t| t.value == "After Story"));
        ui.perform(Action::ReviewGroup(37));
        assert!(ui.frame().text.iter().any(|t| t.value == "After Story · 章节目录"));
        ui.perform(Action::Jump("fantasy.01007910".into()));
        assert!(ui.review_mode);
        // Exercise an actual completion now that later chapters follow the opening.
        ui.perform(Action::Jump("after-story.19141800".into()));
        for _ in 0..1500 {
            if ui.director.gate == Gate::Finished {
                break;
            }
            tick(&mut ui);
        }
        assert_eq!(ui.view, View::Title);
        assert_eq!(ui.title_art().resource, "STT_BG10");
        assert!(ui.story_progress.flags.is_empty());
        assert!(!ui.story_progress_path.exists());
        ui.save(2);
        drop(ui);
        let ui = Ui::new(path.clone()).unwrap();
        assert!(ui.story_progress.flags.is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after01_legacy_migration_keeps_latest_normal_values_and_ignores_inspection() {
        let path =
            std::env::temp_dir().join(format!("clannad-after01-migrate-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        ui.perform(Action::Jump("hill.question".into()));
        let mut saved = ui.engine.snapshot();
        let mut stage = ui.director.snapshot();
        stage.state.flags.insert("@ヒトデは親父にあげた".into(), 1);
        stage.state.flags.insert("@光".into(), 7);
        saved.direction = Some(stage.clone());
        saved.review = false;
        clannad_remake::persistence::write_snapshot(&ui.save_dir.join("slot-1.json"), &saved)
            .unwrap();
        stage.state.flags.insert("@ヒトデは親父にあげた".into(), 0);
        stage.state.flags.insert("@光".into(), 6);
        saved.direction = Some(stage.clone());
        clannad_remake::persistence::write_snapshot(&ui.save_dir.join("slot-2.json"), &saved)
            .unwrap();
        stage.state.flags.insert("@ヒトデは親父にあげた".into(), 1);
        stage.state.flags.insert("@光".into(), 10);
        saved.direction = Some(stage);
        saved.review = true;
        clannad_remake::persistence::write_snapshot(&ui.save_dir.join("slot-3.json"), &saved)
            .unwrap();
        let progress = load(&ui.story_progress_path, &ui.director);
        assert_eq!(progress.flags["@ヒトデは親父にあげた"], 0);
        assert_eq!(progress.flags["@光"], 6);
        assert!(ui.story_progress_path.exists());
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after_story_completed_play_returns_to_ushio_title_and_saves_final_progress() {
        let (mut ui, path) = super::super::tests::temporary_ui("after-story-complete");
        let last = "after-story.19141800";
        ui.perform(Action::Jump(last.into()));
        ui.review_mode = false;
        ui.director.state.flags.insert("@トゥルーエンドを見た".into(), 0);
        for _ in 0..100 {
            if ui.director.gate == Gate::Finished {
                break;
            }
            tick(&mut ui);
        }
        assert_eq!(ui.view, View::Title);
        assert_eq!(ui.title_art().resource, "STT_BG10");
        assert_eq!(ui.story_progress.flags.get("@トゥルーエンドを見た"), Some(&1));
        let saved = clannad_remake::persistence::read_snapshot(&ui.slot(0)).unwrap();
        assert_eq!(saved.node_id, last);
        assert_eq!(saved.direction.unwrap().gate, Gate::Finished);
        ui.story_progress.flags.insert("@トゥルーエンドを見た".into(), 0);
        ui.load(0);
        assert_eq!(load(&ui.story_progress_path, &ui.director).flags["@トゥルーエンドを見た"], 1);
        assert_eq!(ui.view, View::Title);
        assert_eq!(ui.title_art().resource, "STT_BG10");
        std::fs::remove_dir_all(path).unwrap();
    }
    fn open_after_calendar(ui: &mut Ui, chapter: usize, calendar: &str) {
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(37));
        ui.perform(Action::ReviewChapter(Some(chapter)));
        ui.menu.tick(1000, true);
        ui.frame();
        let button = ui.buttons.iter().find(|button| {
            matches!(&button.action, Action::Calendar(id) if id == calendar)
        }).expect("calendar card in its After Story chapter");
        ui.perform(button.action.clone());
    }

    #[test]
    fn after02_calendar_thumbnail_history_and_save_keep_the_after_story_date() {
        let path = std::env::temp_dir().join(format!("clannad-after02-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        open_after_calendar(&mut ui, 1, "B0405");
        assert!(ui.review_mode);
        assert_eq!(ui.director.state.date, "After Story · 4月5日");
        ui.director.tick(1370);
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        ui.perform(Action::Jump("after-story.19001740".into()));
        ui.perform(Action::Open(View::History));
        let f = ui.frame();
        assert!(f.text.iter().any(|t| t.id == "history_date"
            && t.value.contains("4月5日")
            && t.value.contains("星期一")));
        assert!(ui.story_progress.flags.is_empty());
        assert!(!ui.story_progress_path.exists());
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after03_tuesday_calendar_history_and_save_keep_the_new_day() {
        let path = std::env::temp_dir().join(format!("clannad-after03-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        open_after_calendar(&mut ui, 2, "B0406");
        assert_eq!(ui.director.state.date, "After Story · 4月6日");
        ui.director.tick(1370);
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        ui.perform(Action::Jump("after-story.19002570".into()));
        ui.perform(Action::Open(View::History));
        let f = ui.frame();
        assert!(f.text.iter().any(|t| t.id == "history_date"
            && t.value.contains("4月6日")
            && t.value.contains("星期二")));
        assert!(ui.story_progress.flags.is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after04_wednesday_calendar_history_and_save_keep_the_new_day() {
        let path = std::env::temp_dir().join(format!("clannad-after04-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        open_after_calendar(&mut ui, 3, "B0407");
        assert_eq!(ui.director.state.date, "After Story · 4月7日");
        ui.director.tick(1370);
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        ui.perform(Action::Jump("after-story.19003040".into()));
        ui.perform(Action::Open(View::History));
        let f = ui.frame();
        assert!(f.text.iter().any(|t| t.id == "history_date"
            && t.value.contains("4月7日")
            && t.value.contains("星期三")));
        assert!(ui.story_progress.flags.is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after05_thursday_calendar_history_and_save_keep_the_new_day() {
        let path = std::env::temp_dir().join(format!("clannad-after05-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        open_after_calendar(&mut ui, 4, "B0408");
        assert_eq!(ui.director.state.date, "After Story · 4月8日");
        ui.director.tick(1370);
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        ui.perform(Action::Jump("after-story.19003370".into()));
        ui.perform(Action::Open(View::History));
        let f = ui.frame();
        assert!(f.text.iter().any(|t| t.id == "history_date"
            && t.value.contains("4月8日")
            && t.value.contains("星期四")));
        assert!(ui.story_progress.flags.is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after06_saturday_calendar_history_and_save_keep_the_new_day() {
        let path = std::env::temp_dir().join(format!("clannad-after06-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        open_after_calendar(&mut ui, 5, "B0410");
        assert_eq!(ui.director.state.date, "After Story · 4月10日");
        ui.director.tick(1370);
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        ui.perform(Action::Jump("after-story.19003890".into()));
        ui.perform(Action::Open(View::History));
        let f = ui.frame();
        assert!(f.text.iter().any(|t| t.id == "history_date"
            && t.value.contains("4月10日")
            && t.value.contains("星期六")));
        assert!(ui.story_progress.flags.is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after07_monday_calendar_history_and_save_keep_the_new_day() {
        let path = std::env::temp_dir().join(format!("clannad-after07-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        open_after_calendar(&mut ui, 6, "B0412");
        assert_eq!(ui.director.state.date, "After Story · 4月12日");
        ui.director.tick(1370);
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        ui.perform(Action::Jump("after-story.19004270".into()));
        ui.perform(Action::Open(View::History));
        let f = ui.frame();
        assert!(f.text.iter().any(|t| t.id == "history_date"
            && t.value.contains("4月12日")
            && t.value.contains("星期一")));
        assert!(ui.story_progress.flags.is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after08_narration_save_and_history_retain_tuesday_without_a_calendar() {
        let path = std::env::temp_dir().join(format!("clannad-after08-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        let entries: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../assets/story/checkpoints.json")).unwrap();
        assert!(entries.iter().any(|e| e["group"] == 37
            && e["node_id"] == "after-story.19004320" && e.get("calendar").is_none()));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(37));
        ui.perform(Action::Jump("after-story.19004320".into()));
        assert_eq!(ui.director.state.date, "After Story · 4月13日");
        assert!(ui.director.state.calendar.is_none());
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        ui.perform(Action::Open(View::History));
        let f = ui.frame();
        assert!(f.text.iter().any(|t| t.id == "history_date"
            && t.value.contains("4月13日") && t.value.contains("星期二")));
        assert!(ui.story_progress.flags.is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after09_deadline_save_and_history_retain_wednesday_without_a_calendar() {
        let path = std::env::temp_dir().join(format!("clannad-after09-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        let entries: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../assets/story/checkpoints.json")).unwrap();
        assert!(entries.iter().any(|e| e["group"] == 37
            && e["node_id"] == "after-story.19004340" && e.get("calendar").is_none()));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(37));
        ui.perform(Action::Jump("after-story.19004340".into()));
        assert_eq!(ui.director.state.date, "After Story · 4月14日");
        assert!(ui.director.state.calendar.is_none());
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        ui.perform(Action::Open(View::History));
        let f = ui.frame();
        assert!(f.text.iter().any(|t| t.id == "history_date"
            && t.value.contains("4月14日") && t.value.contains("星期三")));
        assert!(ui.story_progress.flags.is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after10_undated_save_and_history_hide_the_previous_day() {
        let path = std::env::temp_dir().join(format!("clannad-after10-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        let entries: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../assets/story/checkpoints.json")).unwrap();
        assert!(entries.iter().any(|e| e["group"] == 37
            && e["node_id"] == "after-story.19004650" && e.get("calendar").is_none()));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(37));
        ui.perform(Action::Jump("after-story.19004650".into()));
        assert_eq!(ui.director.state.date, "After Story · 渚·后日");
        assert!(ui.director.state.calendar.is_none());
        assert!(!ui.director.state.date_visible());
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        ui.perform(Action::Open(View::History));
        let f = ui.frame();
        assert!(f.text.iter().any(|t| t.id == "history_date"
            && t.value.contains("渚·后日") && !t.value.contains("4月14日")));
        assert!(ui.story_progress.flags.is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after11_undated_save_and_history_hide_the_previous_day() {
        let path = std::env::temp_dir().join(format!("clannad-after11-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        let entries: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../assets/story/checkpoints.json")).unwrap();
        assert!(entries.iter().any(|e| e["group"] == 37
            && e["node_id"] == "after-story.19004900" && e.get("calendar").is_none()));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(37));
        ui.perform(Action::Jump("after-story.19007440".into()));
        assert_eq!(ui.director.state.date, "After Story · 开始工作的契机");
        assert!(ui.director.state.calendar.is_none());
        assert!(!ui.director.state.date_visible());
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        ui.perform(Action::Open(View::History));
        let f = ui.frame();
        assert!(f.text.iter().any(|t| t.id == "history_date"
            && t.value.contains("开始工作的契机") && !t.value.contains("4月14日")));
        assert!(ui.story_progress.flags.is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after12_undated_save_and_history_hide_the_previous_day() {
        let path = std::env::temp_dir().join(format!("clannad-after12-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        let entries: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../assets/story/checkpoints.json")).unwrap();
        assert!(entries.iter().any(|e| e["group"] == 37
            && e["node_id"] == "after-story.19009070" && e.get("calendar").is_none()));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(37));
        ui.perform(Action::Jump("after-story.19010920".into()));
        assert_eq!(ui.director.state.date, "After Story · 翌日的坦白");
        assert!(ui.director.state.calendar.is_none());
        assert!(!ui.director.state.date_visible());
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        ui.perform(Action::Open(View::History));
        let f = ui.frame();
        assert!(f.text.iter().any(|t| t.id == "history_date"
            && t.value.contains("翌日的坦白") && !t.value.contains("4月14日")));
        assert!(ui.story_progress.flags.is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after13_calendar_choice_save_and_history_keep_wednesday() {
        let path = std::env::temp_dir().join(format!("clannad-after13-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(37));
        ui.perform(Action::Calendar("B0505".into()));
        assert_eq!(ui.director.state.date, "After Story · 5月5日");
        ui.director.tick(1370);
        let saved = ui.director.snapshot(); ui.save(1); ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        ui.perform(Action::Jump("after-story.19012370".into()));
        ui.perform(Action::Advance);
        ui.perform(Action::Advance);
        assert_eq!(ui.director.gate, Gate::Choice);
        let saved = ui.director.snapshot(); ui.save(1);
        ui.perform(Action::Choice(1));
        assert_eq!(ui.director.state.message.as_deref(), Some("after-story.19012620"));
        ui.load(1); assert_eq!(ui.director.snapshot(), saved);
        ui.perform(Action::Choice(0));
        assert_eq!(ui.director.state.message.as_deref(), Some("after-story.19012420"));
        ui.perform(Action::Open(View::History));
        assert!(ui.frame().text.iter().any(|t| t.id == "history_date" && t.value.contains("5月5日") && t.value.contains("星期三")));
        assert!(ui.story_progress.flags.is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after14_thursday_sunset_lut_and_nested_choice_saves_keep_the_stage() {
        let path = std::env::temp_dir().join(format!("clannad-after14-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue)); ui.perform(Action::ReviewGroup(37));
        ui.perform(Action::Calendar("B0506".into())); ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        ui.perform(Action::Jump("after-story.19015280".into()));
        assert_eq!(ui.director.state.flags.get("@キャラ色"),Some(&7));
        assert!(ui.frame().quads.iter().any(|q|q.shape==24.));
        ui.perform(Action::Open(View::History));
        assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月6日")&&t.value.contains("星期四")));
        for owner in ["after-story.19015810","after-story.19016140"] {
            ui.perform(Action::Jump(owner.into()));ui.perform(Action::Advance);ui.perform(Action::Advance);
            assert_eq!(ui.director.gate,Gate::Choice);let saved=ui.director.snapshot();ui.save(1);
            ui.perform(Action::Choice(1));ui.load(1);assert_eq!(ui.director.snapshot(),saved);ui.perform(Action::Choice(0));
        }
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after15_friday_calendar_and_history_keep_the_new_date() {
        let path=std::env::temp_dir().join(format!("clannad-after15-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0507".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        ui.perform(Action::Jump("after-story.19017820".into()));ui.save(1);ui.load(1);assert_eq!(ui.director.state.resource,"BG044N2");
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月7日")&&t.value.contains("星期五")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after16_saturday_calendar_and_history_keep_the_new_date() {
        let path=std::env::temp_dir().join(format!("clannad-after16-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0508".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        ui.perform(Action::Jump("after-story.19018610".into()));ui.save(1);ui.load(1);assert_eq!(ui.director.state.resource,"BG044N1");
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月8日")&&t.value.contains("星期六")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after17_sunday_zero_calendar_history_and_both_choice_saves_keep_the_stage() {
        let path=std::env::temp_dir().join(format!("clannad-after17-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0509".into()));ui.director.tick(1370);
        assert_eq!(ui.director.state.flags.get("@日付曜日"),Some(&0));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        ui.perform(Action::Jump("after-story.19020820".into()));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月9日")&&t.value.contains("星期日")));
        for (owner,lower,upper) in [("after-story.19019730","after-story.19020210","after-story.19019780"),("after-story.19021420","after-story.19022300","after-story.19021470")] {
            ui.perform(Action::Jump(owner.into()));ui.perform(Action::Advance);ui.perform(Action::Advance);assert_eq!(ui.director.gate,Gate::Choice);let saved=ui.director.snapshot();ui.save(1);
            ui.perform(Action::Choice(1));
            for _ in 0..24 {if !matches!(ui.director.gate,Gate::Time{..}|Gate::Ready){break;}tick(&mut ui);}
            assert_eq!(ui.director.state.message.as_deref(),Some(lower));ui.load(1);assert_eq!(ui.director.snapshot(),saved);ui.perform(Action::Choice(0));
            for _ in 0..24 {if !matches!(ui.director.gate,Gate::Time{..}|Gate::Ready){break;}tick(&mut ui);}
            assert_eq!(ui.director.state.message.as_deref(),Some(upper));
        }
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after18_monday_calendar_and_invoice_history_keep_the_date() {
        let path=std::env::temp_dir().join(format!("clannad-after18-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0510".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        ui.perform(Action::Jump("after-story.19022840".into()));ui.save(1);ui.load(1);assert_eq!(ui.director.state.resource,"BG048");
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月10日")&&t.value.contains("星期一")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after19_tuesday_parking_calendar_rain_stage_and_history_restore() {
        let path=std::env::temp_dir().join(format!("clannad-after19-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0511".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        for (id,bg,tone) in [("after-story.19023120","BG049C",2),("after-story.19023160","BG049R",2)] {
            ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.resource,bg);assert_eq!(ui.director.state.flags.get("@キャラ色"),Some(&tone));
        }
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月11日")&&t.value.contains("星期二")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after20_wednesday_home_choice_save_and_rainy_history_restore() {
        let path=std::env::temp_dir().join(format!("clannad-after20-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0512".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        ui.perform(Action::Jump("after-story.19023950".into()));ui.perform(Action::Advance);ui.perform(Action::Advance);assert_eq!(ui.director.gate,Gate::Choice);let saved=ui.director.snapshot();ui.save(1);
        ui.perform(Action::Choice(1));for _ in 0..24 {if !matches!(ui.director.gate,Gate::Time{..}|Gate::Ready){break;}tick(&mut ui);}assert_eq!(ui.director.state.message.as_deref(),Some("after-story.19024130"));ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        ui.perform(Action::Choice(0));for _ in 0..24 {if !matches!(ui.director.gate,Gate::Time{..}|Gate::Ready){break;}tick(&mut ui);}assert_eq!(ui.director.state.message.as_deref(),Some("after-story.19024000"));
        ui.perform(Action::Jump("after-story.19024500".into()));ui.save(1);ui.load(1);assert_eq!(ui.director.state.resource,"BG012R");
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月12日")&&t.value.contains("星期三")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after21_thursday_three_option_menus_save_every_branch_and_restore_history() {
        let path=std::env::temp_dir().join(format!("clannad-after21-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0513".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        for (owner,targets) in [("after-story.19025250",["after-story.19025310","after-story.19025650","after-story.19026020"]),("after-story.19025330",["after-story.19025390","after-story.19025650","after-story.19026020"]),("after-story.19025730",["after-story.19025390","after-story.19025810","after-story.19026020"])] {
            ui.perform(Action::Jump(owner.into()));ui.perform(Action::Advance);ui.perform(Action::Advance);assert_eq!(ui.director.gate,Gate::Choice);assert_eq!(ui.director.choice_options().len(),3);let saved=ui.director.snapshot();ui.save(1);
            for (option,target) in targets.iter().enumerate() {
                ui.load(1);assert_eq!(ui.director.snapshot(),saved);ui.perform(Action::Choice(option));for _ in 0..24 {if !matches!(ui.director.gate,Gate::Time{..}|Gate::Ready){break;}tick(&mut ui);}assert_eq!(ui.director.state.message.as_deref(),Some(*target));
            }
        }
        ui.perform(Action::Jump("after-story.19025070".into()));ui.save(1);ui.load(1);assert_eq!(ui.director.state.resource,"BG049N");assert_eq!(ui.director.state.flags.get("@キャラ色"),Some(&9));
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月13日")&&t.value.contains("星期四")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after22_friday_sunset_saves_black_narration_and_history_restore() {
        let path=std::env::temp_dir().join(format!("clannad-after22-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0514".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        for (id,bg,tone) in [("after-story.19026590","BG049Y",5),("after-story.19026840","BG048Y",3),("after-story.19027110","KURO",0)] {
            ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.resource,bg);assert_eq!(ui.director.state.flags.get("@キャラ色"),Some(&tone));
        }
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月14日")&&t.value.contains("星期五")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after23_saturday_work_photographs_car_narration_and_home_history_restore() {
        let path=std::env::temp_dir().join(format!("clannad-after23-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0515".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        for (id,bg) in [("after-story.19027290","BG049"),("after-story.19027460","KURO"),("after-story.19028010","BG044N1")] {
            ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.resource,bg);assert_eq!(ui.director.state.flags.get("@キャラ色").copied().unwrap_or(0),0);
        }
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月15日")&&t.value.contains("星期六")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after24_sunday_spider_choice_saves_scaffolds_and_sanae_history_restore() {
        let path=std::env::temp_dir().join(format!("clannad-after24-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0516".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        ui.perform(Action::Jump("after-story.19028880".into()));ui.perform(Action::Advance);ui.perform(Action::Advance);assert_eq!(ui.director.gate,Gate::Choice);let saved=ui.director.snapshot();ui.save(1);
        for (option,target) in ["after-story.19028930","after-story.19028970"].iter().enumerate() {
            ui.load(1);assert_eq!(ui.director.snapshot(),saved);ui.perform(Action::Choice(option));for _ in 0..24 {if !matches!(ui.director.gate,Gate::Time{..}|Gate::Ready){break;}tick(&mut ui);}assert_eq!(ui.director.state.message.as_deref(),Some(*target));
        }
        for (id,bg) in [("after-story.19029220","BG035A"),("after-story.19030250","BG001")] {
            ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.resource,bg);
        }
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月16日")&&t.value.contains("星期日")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after25_monday_invoice_car_and_festival_history_saves_restore() {
        let path=std::env::temp_dir().join(format!("clannad-after25-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0517".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        for (id,bg) in [("after-story.19031410","BG048"),("after-story.19031550","KURO"),("after-story.19031970","BG044N1")] {
            ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.resource,bg);
        }
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月17日")&&t.value.contains("星期一")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after26_tuesday_attic_sunset_casual_saves_closeup_and_history_restore() {
        let path=std::env::temp_dir().join(format!("clannad-after26-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0518".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        for (id,bg,tone) in [("after-story.19032180","KURO",0),("after-story.19032470","BG048Y",3),("after-story.19032610","BG044N1",0)] {
            ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.resource,bg);assert_eq!(ui.director.state.flags.get("@キャラ色").copied().unwrap_or(0),tone);
        }
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月18日")&&t.value.contains("星期二")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after27_wednesday_work_truck_engine_and_history_saves_restore() {
        let path=std::env::temp_dir().join(format!("clannad-after27-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0519".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        for (id,bg) in [("after-story.19032690","BG049"),("after-story.19033100","KURO")] {
            ui.perform(Action::Jump(id.into()));ui.director.tick(743);let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.resource,bg);
        }
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月19日")&&t.value.contains("星期三")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after28_thursday_work_engine_hidden_date_sky_and_history_saves_restore() {
        let path=std::env::temp_dir().join(format!("clannad-after28-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0520".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        ui.settings.text_mode=crate::fonts::TextMode::Chinese;
        for (id,name,original) in [("after-story.19033550","老板","親方"),("after-story.19033570","施工员","作業員"),("after-story.19033600","乔尼","ジョニー")] {
            ui.perform(Action::Jump(id.into()));ui.save(1);ui.load(1);assert_eq!(ui.engine.node().speaker,name);assert_eq!(ui.engine.node().speaker_japanese(),original);ui.director.tick(500);let frame=ui.frame();assert!(frame.text.iter().any(|t|t.id=="speaker"&&t.value==name),"Missing {name}: {:?}",frame.text.iter().map(|t|(&t.id,&t.value)).collect::<Vec<_>>());
        }
        for (id,bg) in [("after-story.19033880","KURO"),("after-story.19033990","BG049"),("after-story.19034440","BG080")] {
            ui.perform(Action::Jump(id.into()));ui.director.tick(743);let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.resource,bg);
        }
        assert!(!ui.director.state.date_visible());ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月20日")&&t.value.contains("星期四")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after29_friday_calendar_daytime_work_car_and_history_saves_restore() {
        let path=std::env::temp_dir().join(format!("clannad-after29-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0521".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        for (id,bg) in [("after-story.19034630","BG049"),("after-story.19034850","KURO")] {
            ui.perform(Action::Jump(id.into()));ui.director.tick(743);let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.resource,bg);
        }
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月21日")&&t.value.contains("星期五")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after30_saturday_boss_name_lamp_states_sunset_and_history_saves_restore() {
        let path=std::env::temp_dir().join(format!("clannad-after30-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0522".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        ui.settings.text_mode=crate::fonts::TextMode::Chinese;ui.perform(Action::Jump("after-story.19034950".into()));ui.save(1);ui.load(1);ui.director.tick(500);assert_eq!(ui.engine.node().speaker,"老板");assert_eq!(ui.engine.node().speaker_japanese(),"親方");assert!(ui.frame().text.iter().any(|t|t.id=="speaker"&&t.value=="老板"));
        for (id,bg,tone) in [("after-story.19035380","BG049",0),("after-story.19035390","BG049D",0),("after-story.19035450","BG049E",5),("after-story.19035750","BG049E",5)] {
            ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.resource,bg);assert_eq!(ui.director.state.flags.get("@キャラ色").copied().unwrap_or(0),tone);
        }
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月22日")&&t.value.contains("星期六")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after31_sunday_boss_name_breakfast_sunset_and_history_saves_restore() {
        let path=std::env::temp_dir().join(format!("clannad-after31-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0523".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        ui.settings.text_mode=crate::fonts::TextMode::Chinese;ui.perform(Action::Jump("after-story.19036250".into()));ui.save(1);ui.load(1);ui.director.tick(500);assert_eq!(ui.engine.node().speaker,"老板");assert_eq!(ui.engine.node().speaker_japanese(),"親方");assert!(ui.frame().text.iter().any(|t|t.id=="speaker"&&t.value=="老板"));
        for (id,bg,tone) in [("after-story.19036130","BG044",0),("after-story.19036510","BG049",0),("after-story.19037040","BG015Y",3),("after-story.19037240","BG015Y",3)] {
            ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.resource,bg);assert_eq!(ui.director.state.flags.get("@キャラ色").copied().unwrap_or(0),tone);
        }
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月23日")&&t.value.contains("星期日")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after32_monday_localized_names_office_work_and_history_saves_restore() {
        let path=std::env::temp_dir().join(format!("clannad-after32-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();
        ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));ui.perform(Action::Calendar("B0524".into()));ui.director.tick(1370);
        let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        ui.settings.text_mode=crate::fonts::TextMode::Chinese;
        for (id,zh,jp) in [("after-story.19037450","老板","親方"),("after-story.19037460","施工员","作業員"),("after-story.19037510","乔尼","ジョニー")] {
            ui.perform(Action::Jump(id.into()));ui.save(1);ui.load(1);ui.director.tick(500);assert_eq!(ui.engine.node().speaker,zh);assert_eq!(ui.engine.node().speaker_japanese(),jp);assert!(ui.frame().text.iter().any(|t|t.id=="speaker"&&t.value==zh));
        }
        for id in ["after-story.19037560","after-story.19037640","after-story.19037880"] {
            ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.resource,"BG048");assert_eq!(ui.director.state.flags.get("@キャラ色").copied().unwrap_or(0),0);
        }
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("5月24日")&&t.value.contains("星期一")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after33_undated_request_choice_new_portraits_and_history_saves_restore() {
        let path=std::env::temp_dir().join(format!("clannad-after33-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        ui.perform(Action::Jump("after-story.19038580".into()));ui.perform(Action::Advance);ui.perform(Action::Advance);assert_eq!(ui.director.gate,Gate::Choice);let saved=ui.director.snapshot();ui.save(1);
        for (option,target) in ["after-story.19038630","after-story.19038790"].iter().enumerate() {
            ui.load(1);assert_eq!(ui.director.snapshot(),saved);ui.perform(Action::Choice(option));for _ in 0..24 {if !matches!(ui.director.gate,Gate::Time{..}|Gate::Ready){break;}tick(&mut ui);}assert_eq!(ui.director.state.message.as_deref(),Some(*target));
        }
        for (id,bg,tone) in [("after-story.19038280","BG033",0),("after-story.19039350","BG007",0),("after-story.19039610","BG033Y",4)] {
            ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.resource,bg);assert_eq!(ui.director.state.flags.get("@キャラ色").copied().unwrap_or(0),tone);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());
        }
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("父亲的舞台")&&!t.value.contains("星期")));
        assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after34_choices_called_story_light_progress_and_review_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after34-progress-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for (owner,targets) in [("sanae.13004310",["sanae.13004360","sanae.13006050"]),("yoshino.14005820",["yoshino.14005980","yoshino.14005880"]),("yoshino.14006120",["yoshino.14006170","yoshino.14006240"]),("yoshino.14009210",["yoshino.14009260","yoshino.14009330"]),("yoshino.14010560",["yoshino.14010940","yoshino.14010620"])] {
            ui.perform(Action::Jump(owner.into()));ui.perform(Action::Advance);ui.perform(Action::Advance);assert_eq!(ui.director.gate,Gate::Choice);let saved=ui.director.snapshot();assert!(!saved.state.return_stack.is_empty());ui.save(1);
            for (option,target) in targets.iter().enumerate(){ui.load(1);assert_eq!(ui.director.snapshot(),saved);ui.perform(Action::Choice(option));for _ in 0..50{if !matches!(ui.director.gate,Gate::Time{..}|Gate::Ready){break;}tick(&mut ui);}assert_eq!(ui.director.state.message.as_deref(),Some(*target));}
        }
        ui.perform(Action::Jump("sanae.13008420".into()));for _ in 0..100{if ui.director.state.flags.get("@早苗シナリオをクリアした")==Some(&1)&&ui.director.state.flags.get("@光")==Some(&8){break;}tick(&mut ui);}assert_eq!(ui.director.state.flags.get("@光"),Some(&8));assert_eq!(ui.director.state.flags.get("@早苗シナリオをクリアした"),Some(&1));assert!(ui.story_progress.flags.is_empty());ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());
        // The same authored gain persists in an isolated normal-play test profile.
        ui.review_mode=false;ui.sync_story_progress();assert_eq!(ui.story_progress.flags.get("@光"),Some(&8));assert_eq!(ui.story_progress.flags.get("@早苗シナリオをクリアした"),Some(&1));assert_ne!(ui.story_progress.flags.get("@子育て編クリアした"),Some(&1));
        ui.review_mode=true;ui.perform(Action::Jump("yoshino.14011120".into()));ui.director.tick(500);assert_eq!(ui.engine.node().speaker,"渚 / 早苗");ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("六月的故事")));std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after34_six_album_titles_languages_hidden_dialogue_and_shared_texture() {
        use crate::fonts::{FontTarget,TextMode};
        let path=std::env::temp_dir().join(format!("clannad-after34-albums-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for (number,id) in [(1,"yoshino.14015630"),(2,"yoshino.14015660"),(3,"yoshino.14015690"),(4,"yoshino.14015710"),(5,"yoshino.14015750"),(6,"yoshino.14015770")] {
            let resource=format!("FGCD{number:02}_ZH");let cover=clannad_remake::captions::album_cover(&resource).unwrap();ui.perform(Action::Jump(id.into()));ui.director.tick(500);let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);ui.director.tick(500);
            for mode in TextMode::ALL {ui.settings.text_mode=mode;for hidden in [false,true]{ui.hidden=hidden;let f=ui.frame();let texts:Vec<_>=f.text.iter().filter(|t|t.id.starts_with("album.")).collect();let title=|font|texts.iter().filter(|t|t.font==font&&!t.id.ends_with("artist")).map(|t|t.value.as_str()).collect::<String>();if mode.bilingual()||mode.primary()==FontTarget::Game{assert_eq!(title(FontTarget::Game),cover.chinese);}if mode.bilingual()||mode.primary()==FontTarget::Japanese{assert_eq!(title(FontTarget::Japanese),cover.japanese);}assert!(texts.iter().all(|t|t.rect[0]>=0.&&t.rect[0]+t.rect[2]<=1280.));}}
        }
        ui.hidden=false;ui.perform(Action::Jump("yoshino.14015780".into()));ui.director.tick(500);assert!(!ui.frame().text.iter().any(|t|t.id.starts_with("album.")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after35_three_paths_choice_saves_father_names_and_undated_history() {
        let path=std::env::temp_dir().join(format!("clannad-after35-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for (owner,targets)in [("after-story.19040820",["after-story.19040870","after-story.19041600"]),("after-story.19043950",["after-story.19044000","after-story.19044390"])] {
            ui.perform(Action::Jump(owner.into()));ui.perform(Action::Advance);ui.perform(Action::Advance);assert_eq!(ui.director.gate,Gate::Choice);let saved=ui.director.snapshot();assert!(saved.state.return_stack.is_empty());ui.save(1);
            for (option,target)in targets.iter().enumerate(){ui.load(1);assert_eq!(ui.director.snapshot(),saved);ui.perform(Action::Choice(option));for _ in 0..50{if !matches!(ui.director.gate,Gate::Time{..}|Gate::Ready){break;}tick(&mut ui);}assert_eq!(ui.director.state.message.as_deref(),Some(*target));}
        }
        for id in ["after-story.19041570","after-story.19044370","after-story.19045490"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.settings.text_mode=crate::fonts::TextMode::Chinese;ui.perform(Action::Jump("after-story.19042130".into()));ui.director.tick(500);assert_eq!(ui.engine.node().speaker,"父亲");assert_eq!(ui.engine.node().speaker_japanese(),"親父");assert!(ui.frame().text.iter().any(|t|t.id=="speaker"&&t.value=="父亲"));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("拜访父亲")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after36_nested_choices_save_restore_cd_alias_history_and_inspection_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after36-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for (owner,targets)in [("after-story.19047630",["after-story.19047740","after-story.19047690"]),("after-story.19047900",["after-story.19047950","after-story.19048840"]),("after-story.19048110",["after-story.19048160","after-story.19048690"])] {
            ui.perform(Action::Jump(owner.into()));ui.perform(Action::Advance);ui.perform(Action::Advance);assert_eq!(ui.director.gate,Gate::Choice);let saved=ui.director.snapshot();ui.save(1);for (option,target)in targets.iter().enumerate(){ui.load(1);assert_eq!(ui.director.snapshot(),saved);ui.perform(Action::Choice(option));for _ in 0..100{if !matches!(ui.director.gate,Gate::Time{..}|Gate::Ready){break;}tick(&mut ui);}assert_eq!(ui.director.state.message.as_deref(),Some(*target));}
        }
        ui.perform(Action::Jump("yoshino.14017790".into()));ui.director.tick(1000);let saved=ui.director.snapshot();assert_eq!(saved.state.return_stack.len(),1);ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        for mode in TextMode::ALL{ui.settings.text_mode=mode;for hidden in [false,true]{ui.hidden=hidden;let frame=ui.frame();let titles:Vec<_>=frame.text.iter().filter(|t|t.id.starts_with("album.")&&!t.id.ends_with("artist")).collect();assert!(!titles.is_empty());assert!(titles.iter().all(|t|t.value=="Love & Spanner"));assert!(frame.quads.len()>1);}}
        ui.hidden=false;ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("盛夏的新机会")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after37_three_option_menu_conditional_choice_saves_and_undated_history() {
        let path=std::env::temp_dir().join(format!("clannad-after37-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for (owner,targets)in [("after-story.19050490",vec!["after-story.19050550","after-story.19050600","after-story.19050760"]),("after-story.19052190",vec!["after-story.19052240","after-story.19052990"])] {
            ui.perform(Action::Jump(owner.into()));ui.perform(Action::Advance);ui.perform(Action::Advance);assert_eq!(ui.director.gate,Gate::Choice);let saved=ui.director.snapshot();ui.save(1);for (option,target)in targets.iter().enumerate(){ui.load(1);assert_eq!(ui.director.snapshot(),saved);ui.perform(Action::Choice(option));for _ in 0..100{if !matches!(ui.director.gate,Gate::Time{..}|Gate::Ready){break;}tick(&mut ui);}assert_eq!(ui.director.state.message.as_deref(),Some(*target));}
        }
        for id in ["after-story.19051160","after-story.19052970","after-story.19053170","after-story.19053310"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("盛夏的日常")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }


    #[test]
    fn after38_summer_phone_save_history_and_inspection_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after38-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19053820","after-story.19054030","after-story.19054160","after-story.19054190","after-story.19054210","after-story.19054740","after-story.19055020"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert!(ui.director.state.return_stack.is_empty());ui.director.tick(500);assert!(!ui.frame().text.iter().any(|t|t.id=="date"&&t.value.contains("星期")));}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("暑假的来电")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after39_bad_end_proposal_save_history_and_inspection_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after39-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19055240","after-story.19055830","after-story.19055870","after-story.19056110","after-story.19056570","after-story.19056900","after-story.19057210","after-story.19057520"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert!(ui.director.state.return_stack.is_empty());if id=="after-story.19056900"{assert_eq!(ui.director.state.music.resource.as_deref(),Some("BGM25B"));}}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("风波与求婚")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after40_trial_summer_weather_save_history_and_inspection_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after40-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19057530","after-story.19057650","after-story.19059000","after-story.19059500","after-story.19059800","after-story.19060860","after-story.19060920","after-story.19061010"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert!(ui.director.state.return_stack.is_empty());}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("秋生的考验")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after41_winter_room_dango_save_history_and_inspection_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after41-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19061020","after-story.19061060","after-story.19061140","after-story.19061190","after-story.19061220","after-story.19061260"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert!(ui.director.state.portraits.is_empty());}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("秋冬的日常")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after42_original_choices_winter_saves_history_and_inspection_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after42-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for (owner,targets)in [("after-story.19062140",["after-story.19062190","after-story.19062830"]),("after-story.19063420",["after-story.19063470","after-story.19064390"])]{
            ui.perform(Action::Jump(owner.into()));ui.perform(Action::Advance);ui.perform(Action::Advance);assert_eq!(ui.director.gate,Gate::Choice);let saved=ui.director.snapshot();ui.save(1);
            for(option,target)in targets.iter().enumerate(){ui.load(1);assert_eq!(ui.director.snapshot(),saved);ui.perform(Action::Choice(option));for _ in 0..100{if !matches!(ui.director.gate,Gate::Time{..}|Gate::Ready){break;}tick(&mut ui);}assert_eq!(ui.director.state.message.as_deref(),Some(*target));}
        }
        for id in ["after-story.19061270","after-story.19061800","after-story.19064360","after-story.19064920"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert!(ui.director.state.return_stack.is_empty());}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("新年的家人")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after43_winter_care_tones_saves_history_and_inspection_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after43-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19064930","after-story.19065080","after-story.19065180","after-story.19065270","after-story.19065490","after-story.19065690","after-story.19065790","after-story.19065900"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert!(ui.director.state.return_stack.is_empty());}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("冬日的守候")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after44_graduation_cgs_dark_hair_tail_saves_history_and_inspection_isolation(){
        let path=std::env::temp_dir().join(format!("clannad-after44-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19065910","after-story.19068550","after-story.19069350","after-story.19069480","after-story.19069630","after-story.19069790","after-story.19069990"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert!(ui.director.state.return_stack.is_empty());}
        ui.perform(Action::Jump("after-story.19069990".into()));ui.perform(Action::Advance);for _ in 0..100{if ui.director.state.resource=="FGNG11"&&matches!(ui.director.gate,Gate::Time{until_ms,..}if until_ms.saturating_sub(ui.director.now_ms)==8000){break;}tick(&mut ui);}assert_eq!(ui.director.state.resource,"FGNG11");assert!(!ui.director.state.window.shown);let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("迟来的毕业典礼")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }


    #[test]
    fn after45_marriage_save_father_name_history_and_inspection_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after45-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19070000","after-story.19070050","after-story.19070340","after-story.19070370","after-story.19070480","after-story.19070500"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.settings.text_mode=crate::fonts::TextMode::Chinese;ui.perform(Action::Jump("after-story.19070050".into()));ui.director.tick(500);assert_eq!(ui.engine.node().speaker,"父亲");assert_eq!(ui.engine.node().speaker_japanese(),"親父");assert!(ui.director.state.portraits.is_empty());assert!(ui.frame().text.iter().any(|t|t.id=="speaker"&&t.value=="父亲"));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("成为家人")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after46_newlywed_home_celebration_and_night_save_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after46-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19070510","after-story.19070810","after-story.19071030","after-story.19071320","after-story.19071480","after-story.19071610","after-story.19071990","after-story.19072460","after-story.19072830"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("新婚的一天")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after47_job_phone_parallel_and_room_save_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after47-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19072840","after-story.19073540","after-story.19074120","after-story.19074400","after-story.19075080","after-story.19075280","after-story.19076290"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.settings.text_mode=crate::fonts::TextMode::Chinese;ui.perform(Action::Jump("after-story.19073540".into()));ui.director.tick(1000);assert_eq!(ui.engine.node().speaker,"朋也 / 秋生");assert!(ui.frame().text.iter().any(|t|t.id=="dialogue"&&t.value.contains("呜哇")&&t.value.contains("唔哦哦")));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("新的工作")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after48_restaurant_choice_saves_white_smoke_manager_names_and_history() {
        let path=std::env::temp_dir().join(format!("clannad-after48-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        ui.perform(Action::Jump("after-story.19077160".into()));ui.perform(Action::Advance);ui.perform(Action::Advance);assert_eq!(ui.director.gate,Gate::Choice);let menu=ui.director.snapshot();ui.save(1);
        for(option,target)in["after-story.19077210","after-story.19077330"].iter().enumerate(){ui.load(1);assert_eq!(ui.director.snapshot(),menu);ui.perform(Action::Choice(option));for _ in 0..100{if !matches!(ui.director.gate,Gate::Time{..}|Gate::Ready){break;}tick(&mut ui);}assert_eq!(ui.director.state.message.as_deref(),Some(*target));}
        for id in ["after-story.19076830","after-story.19078690","after-story.19078990","after-story.19080620","after-story.19081420","after-story.19081650","after-story.19082600"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19076830".into()));assert_eq!(ui.director.state.resource,"SIRO");ui.settings.text_mode=crate::fonts::TextMode::Chinese;ui.perform(Action::Jump("after-story.19080840".into()));ui.director.tick(500);assert_eq!(ui.engine.node().speaker,"店长");assert_eq!(ui.engine.node().speaker_japanese(),"店長");assert!(ui.frame().text.iter().any(|t|t.id=="speaker"&&t.value=="店长"));ui.perform(Action::Jump("after-story.19082580".into()));assert_eq!(ui.engine.node().voice.as_deref(),Some("680063520"));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("餐厅里的探望")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after49_changing_town_black_opening_saves_history_and_inspection_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after49-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19082610","after-story.19082640","after-story.19082870","after-story.19083280","after-story.19083590","after-story.19083600","after-story.19083630","after-story.19083690"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19082610".into()));assert_eq!(ui.director.state.resource,"KURO");assert_eq!(ui.engine.node().voice.as_deref(),Some("680063540"));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("变迁中的小镇")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after50_warm_morning_voice_tail_saves_history_and_inspection_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after50-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19083700","after-story.19083740","after-story.19083790","after-story.19083850","after-story.19083870"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19083700".into()));assert_eq!(ui.engine.node().speaker,"声音");assert_eq!(ui.engine.node().speaker_japanese(),"声");assert_eq!(ui.engine.node().voice.as_deref(),Some("680064160"));ui.perform(Action::Jump("after-story.19083870".into()));ui.perform(Action::Advance);ui.perform(Action::Advance);assert!(!ui.director.state.window.shown);assert_eq!(ui.director.state.resource,"BG044AH");let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("温暖的清晨")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after51_birth_story_jump_summer_art_memories_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after51-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19083900","after-story.19084980","after-story.19084990","after-story.19085120","after-story.19085230","after-story.19085310","after-story.19085350","after-story.19085360","after-story.19085600","after-story.19085610"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19085600".into()));assert_eq!(ui.director.state.resource,"KURO");assert!(ui.director.state.portraits.is_empty());assert_eq!(ui.engine.node().speaker,"芳野");assert_eq!(ui.engine.node().voice.as_deref(),Some("680101460"));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("新生命的消息")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after52_early_august_dream_night_saves_history_and_inspection_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after52-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19085620","after-story.19085780","after-story.19085870","after-story.19086320","after-story.19086370","after-story.19086390","after-story.19086430","after-story.19086460","after-story.19086520"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19086390".into()));assert_eq!(ui.director.state.resource,"KURO");assert_eq!(ui.director.state.portraits,vec!["CGSN21A"]);ui.perform(Action::Jump("after-story.19086430".into()));assert_eq!(ui.director.state.resource,"BG144AN2");assert!(ui.director.state.portraits.is_empty());ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("八月上旬")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after53_late_august_care_lights_on_pajamas_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after53-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19086530","after-story.19086580","after-story.19086790","after-story.19086890","after-story.19086920","after-story.19086940","after-story.19086990","after-story.19087190","after-story.19087300"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19086940".into()));assert_eq!(ui.director.state.resource,"BG144AN1H");assert_eq!(ui.director.state.portraits,vec!["CGNG13EZ"]);assert_eq!(ui.director.state.flags.get("@キャラ色").copied().unwrap_or(0),0);ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("八月下旬的照料")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after54_home_birth_family_midwife_black_checkup_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after54-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19087310","after-story.19087380","after-story.19087720","after-story.19088240","after-story.19088320","after-story.19088580","after-story.19088940","after-story.19089100","after-story.19089250"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19088940".into()));assert_eq!(ui.director.state.resource,"KURO");assert!(ui.director.state.portraits.is_empty());assert_eq!(ui.engine.node().speaker,"助产士");ui.perform(Action::Jump("after-story.19089100".into()));assert_eq!(ui.director.state.flags.get("@キャラ色").copied().unwrap_or(0),4);ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("自宅出产的约定")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after55_ushio_name_booklet_movements_family_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after55-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19089260","after-story.19089430","after-story.19089590","after-story.19089970","after-story.19090030","after-story.19090110","after-story.19090340","after-story.19090500"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19089970".into()));assert_eq!(ui.director.state.resource,"BG144AN1H");assert_eq!(ui.director.state.portraits,vec!["CGNG36E"]);ui.perform(Action::Jump("after-story.19090340".into()));assert_eq!(ui.director.state.portraits,vec!["CGSN11AH"]);ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("汐的名字")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after56_fever_help_night_apartment_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after56-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19090510","after-story.19090560","after-story.19090690","after-story.19090940","after-story.19091090","after-story.19091170","after-story.19091230","after-story.19091250","after-story.19091400"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19090690".into()));assert_eq!(ui.engine.node().speaker,"声音");assert_eq!(ui.engine.node().speaker_japanese(),"声");ui.perform(Action::Jump("after-story.19091250".into()));assert_eq!(ui.director.state.resource,"BG041N");assert_eq!(ui.director.state.flags.get("@キャラ色").copied(),Some(9));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("退不去的热")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after57_akio_memories_grove_family_promise_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after57-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19091410","after-story.19091640","after-story.19091900","after-story.19092340","after-story.19092860","after-story.19093030","after-story.19093220"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19092340".into()));assert_eq!(ui.director.state.resource,"KURO");assert!(ui.director.state.portraits.is_empty());ui.perform(Action::Jump("after-story.19093030".into()));assert_eq!(ui.director.state.resource,"BG139");assert_eq!(ui.director.state.portraits,vec!["CGAK14A"]);ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("秋生的往事")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after58_difficult_talk_sunset_shared_bakery_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after58-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19093230","after-story.19093680","after-story.19093830","after-story.19093870","after-story.19094000","after-story.19094370","after-story.19094730","after-story.19095060","after-story.19095370","after-story.19095440"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19095060".into()));assert_eq!(ui.director.state.resource,"BG141Y");assert_eq!(ui.director.state.flags.get("@キャラ色").copied(),Some(8));ui.perform(Action::Jump("after-story.19095370".into()));assert_eq!(ui.director.state.resource,"BG107N");let a=clannad_remake::assets::art("BG107N").unwrap();let b=clannad_remake::assets::art("BG007N1").unwrap();assert!(std::ptr::eq(a,b));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("难以说出口的话")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after59_family_dreams_night_morning_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after59-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19095450","after-story.19095570","after-story.19096400","after-story.19096410","after-story.19096760","after-story.19096830","after-story.19097030","after-story.19097500"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19096760".into()));assert_eq!(ui.engine.node().speaker,"声音");assert_eq!(ui.engine.node().speaker_japanese(),"声");assert!(ui.director.state.portraits.is_empty());ui.perform(Action::Jump("after-story.19097500".into()));assert_eq!(ui.director.state.resource,"KURO");ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("连在一起的梦")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after60_warm_vigil_home_visit_winter_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after60-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19097510","after-story.19097520","after-story.19097660","after-story.19097860","after-story.19097980","after-story.19098160","after-story.19098370","after-story.19098410"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19097660".into()));assert_eq!(ui.engine.node().speaker,"医师");assert_eq!(ui.engine.node().speaker_japanese(),"医師");assert!(ui.director.state.portraits.is_empty());ui.perform(Action::Jump("after-story.19098410".into()));assert_eq!(ui.director.state.resource,"BG249");assert!(ui.director.state.portraits.is_empty());ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("温暖的守望")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after61_changing_town_christmas_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after61-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19098420","after-story.19098500","after-story.19098570","after-story.19098670","after-story.19098810","after-story.19099140","after-story.19099250","after-story.19099420"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19098550".into()));assert_eq!(ui.engine.node().speaker,"声音");assert_eq!(ui.engine.node().speaker_japanese(),"声");assert!(ui.director.state.portraits.is_empty());ui.perform(Action::Jump("after-story.19099440".into()));assert_eq!(ui.director.state.resource,"BG244D");ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("变迁的街与圣诞礼物")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after62_new_year_song_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after62-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19099450","after-story.19099510","after-story.19099660","after-story.19099740","after-story.19100120","after-story.19100170","after-story.19100230","after-story.19100390"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19099660".into()));assert_eq!(ui.engine.node().speaker,"仁科");assert!(ui.director.state.portraits.is_empty());ui.perform(Action::Jump("after-story.19100460".into()));assert_eq!(ui.director.state.resource,"KURO");ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("新年的团聚与歌声")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after63_ordinary_future_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after63-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19100470","after-story.19100710","after-story.19100990","after-story.19101060","after-story.19101230","after-story.19101240","after-story.19101260","after-story.19101730"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19100990".into()));assert_eq!(ui.engine.node().speaker,"声音");assert_eq!(ui.engine.node().speaker_japanese(),"声");assert!(ui.director.state.portraits.is_empty());ui.perform(Action::Jump("after-story.19101730".into()));assert_eq!(ui.director.state.resource,"BG244BN1");ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("普通的未来")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after64_labor_night_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after64-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19101740","after-story.19101770","after-story.19101800","after-story.19101810","after-story.19101830","after-story.19102000","after-story.19102100","after-story.19102290"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19101830".into()));assert_eq!(ui.engine.node().speaker,"八木");assert!(ui.director.state.portraits.is_empty());ui.perform(Action::Jump("after-story.19102290".into()));assert_eq!(ui.director.state.resource,"KURO");ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("分娩之夜")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after65_first_cry_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after65-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19102300","after-story.19102410","after-story.19102490","after-story.19102510","after-story.19102570","after-story.19102770","after-story.19102780","after-story.19102800"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert!(ui.director.state.portraits.is_empty());}
        ui.perform(Action::Jump("after-story.19102800".into()));assert_eq!(ui.director.state.resource,"FGNG15C");ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("汐的初声")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after66_holding_on_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after66-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19102820","after-story.19102880","after-story.19102920","after-story.19103040","after-story.19103130","after-story.19103180","after-story.19103260","after-story.19103550"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert!(ui.director.state.portraits.is_empty());}
        ui.perform(Action::Jump("after-story.19103550".into()));assert_eq!(ui.director.state.resource,"FGNG15E");ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("不愿松开的手")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after67_hill_farewell_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after67-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19103580","after-story.19103620","after-story.19103860","after-story.19103870","after-story.19103980","after-story.19104030","after-story.19104100","after-story.19104180"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert!(ui.director.state.portraits.is_empty());}
        ui.perform(Action::Jump("after-story.19104180".into()));assert_eq!(ui.director.state.resource,"FGNG17A");ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("不再后悔的相遇")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after68_lost_years_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after68-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19104210","after-story.19104380","after-story.19104410","after-story.19104480","after-story.19104580","after-story.19104690","after-story.19104700"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19104700".into()));assert_eq!(ui.director.state.resource,"BG180");ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("流逝的岁月")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after68_native_captions_keep_official_text_and_black_white_contrast_in_all_modes() {
        for mode in TextMode::ALL {for id in ["FGMS42","FGMS43","FGMS44","FGMS45","FGMS46","FGMS47","FGMS48","FGMS49"]{let c=clannad_remake::captions::get(id).unwrap();let mut f=Frame::default();f.text_mode=mode;draw_stage(&mut f,if id=="FGMS42"{"SIRO"}else{"KURO"},&[id.to_string()],1.);let texts:Vec<_>=f.text.iter().filter(|t|t.id.starts_with(&format!("card.{id}."))).collect();assert_eq!(texts.len(),if mode.bilingual(){2}else{1});for t in texts{assert_eq!(&t.color[..3],&c.color);assert_eq!(t.color[3],255);assert_eq!(t.value.as_str(),if t.font==FontTarget::Japanese{c.japanese.as_str()}else{c.chinese.as_str()});}}}
    }
    #[test]
    fn after68_ec_title_keeps_source_reveal_fade_schedule_and_screen_bounds() {
        for (elapsed,logo,subtitle) in [(0,false,false),(400,false,false),(1400,true,false),(2150,true,true),(2548,true,true)] {let mut f=Frame::default();super::super::after_captions::draw(&mut f,"NAGISA_EC",0,None,elapsed);let main:Vec<_>=f.text.iter().filter(|t|t.id.starts_with("ec.logo.")&&!t.id.contains("trail")&&!t.id.ends_with("subtitle")).collect();assert_eq!(main.len(),7);assert_eq!(main.iter().any(|t|t.color[3]>0),logo);assert_eq!(f.text.iter().find(|t|t.id=="ec.logo.subtitle").unwrap().color[3]>0,subtitle);assert!(main.iter().all(|t|t.rect[0]>=0.&&t.rect[0]+t.rect[2]<=1280.));}
        for elapsed in [0,300,1620]{let mut f=Frame::default();super::super::after_captions::draw(&mut f,"NAGISA_EC",0,Some(1620),elapsed);assert!(f.text.iter().all(|t|t.color[3]==if elapsed<1620{255}else{0}));}
    }

    #[test]
    fn after69_summer_invitation_saves_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after69-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["19104710","19104850","19104950","19104990","19105030","19105100","19105400","19105550","19105630","19105820"]{ui.perform(Action::Jump(format!("after-story.{id}")));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19105630".into()));assert_eq!(ui.engine.node().speaker,"早苗");assert!(ui.director.state.portraits.is_empty());assert_eq!(ui.director.state.resource,"BG144N1D");ui.perform(Action::Jump("after-story.19105820".into()));assert_eq!(ui.director.state.resource,"KURO");ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("夏日的邀约")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after70_child_first_day_saves_history_and_name_flag_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after70-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["19105830","19105860","19106320","19106450","19107220","19107420","19107630","19108460","19108590","19109220","19109300","19109380","19109530"]{ui.perform(Action::Jump(format!("after-story.{id}")));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());}
        ui.perform(Action::Jump("after-story.19108460".into()));assert_eq!(ui.engine.node().speaker,"主妇");assert!(ui.director.state.portraits.is_empty());ui.perform(Action::Jump("after-story.19106340".into()));assert_eq!(ui.engine.node().speaker,"汐");assert_eq!(ui.director.state.flags.get("G[1600]"),Some(&1));ui.perform(Action::Jump("after-story.19109530".into()));assert_eq!(ui.director.state.resource,"BG102N2");ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("与汐独处的一天")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after71_travel_saves_history_and_inspection_progress_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after71-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["19109540","19109640","19109760","19110230","19110540","19110670","19111980","19112550","19112760","19113020","19113180"]{ui.perform(Action::Jump(format!("after-story.{id}")));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert_eq!(ui.director.state.flags.get("G[1600]"),Some(&1));}
        ui.perform(Action::Jump("after-story.19112760".into()));assert_eq!(ui.engine.node().speaker,"汐");assert!(ui.director.state.portraits.is_empty());ui.perform(Action::Jump("after-story.19113180".into()));assert_eq!(ui.director.state.resource,"KURO");ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("父女的旅程")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after72_reunion_saves_history_and_inspection_progress_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after72-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["19113190","19113270","19113930","19114420","19115120","19115670","19116220","19116850","19117520","19117590","19117670"]{ui.perform(Action::Jump(format!("after-story.{id}")));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert_eq!(ui.director.state.flags.get("G[1600]"),Some(&1));}
        ui.perform(Action::Jump("after-story.19117520".into()));assert_eq!(ui.director.state.resource,"FGSB20");assert!(ui.director.state.portraits.is_empty());ui.perform(Action::Jump("after-story.19117670".into()));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("花田里的重逢")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after73_return_home_saves_history_and_inspection_progress_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after73-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["19117680","19118430","19118470","19118510","19118900","19119080","19119980","19120030","19120270","19120580","19120630"]{ui.perform(Action::Jump(format!("after-story.{id}")));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert_eq!(ui.director.state.flags.get("G[1600]"),Some(&1));}
        ui.perform(Action::Jump("after-story.19120580".into()));assert!(ui.director.state.portraits.is_empty());ui.perform(Action::Jump("after-story.19120630".into()));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("归途与家人的心意")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after74_naoyuki_saves_history_alias_and_light_progress_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after74-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["19120640","19121160","19121850","19121950","19122020","19122210","19122460","19122680"]{ui.perform(Action::Jump(format!("after-story.{id}")));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert_eq!(ui.director.state.flags.get("G[1600]"),Some(&1));}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("父亲的归途")&&!t.value.contains("星期")));ui.perform(Action::Jump("after-story.19122680".into()));let before=ui.director.state.flags.get("@光").copied().unwrap_or(0);for _ in 0..100{if ui.director.state.flags.get("@直幸シナリオをクリアした")==Some(&1){break;}tick(&mut ui);}assert_eq!(ui.director.state.flags.get("@光"),Some(&(before+1)));assert!(ui.story_progress.flags.is_empty());ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());ui.review_mode=false;ui.sync_story_progress();assert_eq!(ui.story_progress.flags.get("@直幸シナリオをクリアした"),Some(&1));assert_eq!(ui.story_progress.flags.get("@光"),Some(&(before+1)));assert_ne!(ui.story_progress.flags.get("@子育て編クリアした"),Some(&1));std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after75_kindergarten_saves_call_return_history_and_progress_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after75-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19122850","after-story.19123360","kyou-after.02000100","kyou-after.02000720","after-story.19123840","after-story.19124160"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);assert!(ui.slot(1).exists());ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert_eq!(ui.director.state.flags.get("G[1600]"),Some(&1));assert_eq!(ui.director.state.flags.get("@直幸シナリオをクリアした"),Some(&1));assert_eq!(ui.director.state.return_stack.len(),usize::from(id.starts_with("kyou-after.")));}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("父女的新生活")&&!t.value.contains("星期")));ui.perform(Action::Jump("after-story.19124160".into()));let light=ui.director.state.flags.get("@光").copied().unwrap_or(0);tick(&mut ui);assert_eq!(ui.director.gate,Gate::Finished);assert_eq!(ui.director.state.flags.get("@光"),Some(&light));assert!(ui.story_progress.flags.is_empty());ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());ui.review_mode=false;ui.sync_story_progress();assert_eq!(ui.story_progress.flags.get("@直幸シナリオをクリアした"),Some(&1));assert_eq!(ui.story_progress.flags.get("@光"),Some(&light));assert_ne!(ui.story_progress.flags.get("@子育て編クリアした"),Some(&1));std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after76_park_saves_parallel_names_both_languages_and_reward_progress_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after76-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["19124190","19124850","19126900","19128310","19128400","19128460","19128660"]{ui.perform(Action::Jump(format!("after-story.{id}")));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert_eq!(ui.director.state.flags.get("G[1600]"),Some(&1));assert_eq!(ui.director.state.flags.get("@直幸シナリオをクリアした"),Some(&1));}
        let raw="《＄呼称＿朋也→公子》";for(form,jp)in[(0,"伊吹さん"),(1,"伊吹先生")]{let mut flags=std::collections::HashMap::new();flags.insert("@呼称＿朋也→公子＿伊吹先生".to_string(),form);assert_eq!(super::super::text::resolve_names(raw,true,&flags),jp);assert_eq!(super::super::text::resolve_names(raw,false,&flags),"伊吹老师");}
        ui.perform(Action::Jump("after-story.19128310".into()));ui.director.tick(5000);assert_eq!(ui.engine.node().speaker,"朋也 / 早苗");let frame=ui.frame();assert!(frame.text.iter().any(|t|t.id=="dialogue"&&t.value.matches("恭喜出院").count()==2));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("公园里的重逢")&&!t.value.contains("星期")));
        ui.perform(Action::Jump("after-story.19128400".into()));let before=ui.director.state.flags.get("@光").copied().unwrap_or(0);for _ in 0..100{if ui.director.state.flags.get("@風子の光を取り戻した")==Some(&1){break;}tick(&mut ui);}assert_eq!(ui.director.state.flags.get("@光"),Some(&(before+1)));assert!(ui.story_progress.flags.is_empty());ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());ui.review_mode=false;ui.sync_story_progress();assert_eq!(ui.story_progress.flags.get("@風子の光を取り戻した"),Some(&1));assert_eq!(ui.story_progress.flags.get("@直幸シナリオをクリアした"),Some(&1));assert_eq!(ui.story_progress.flags.get("@光"),Some(&(before+1)));assert_ne!(ui.story_progress.flags.get("@子育て編クリアした"),Some(&1));std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after77_wedding_visit_saves_history_tone_and_kouko_progress_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after77-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["19128700","19128790","19128830","19128880","19129650","19132080","19132380"]{ui.perform(Action::Jump(format!("after-story.{id}")));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert_eq!(ui.director.state.flags.get("G[1600]"),Some(&1));assert_eq!(ui.director.state.flags.get("@風子の光を取り戻した"),Some(&1));}
        ui.perform(Action::Jump("after-story.19132080".into()));assert_eq!(ui.director.state.flags.get("@キャラ色"),Some(&8));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("公子的婚礼与风子的来访")&&!t.value.contains("星期")));
        ui.perform(Action::Jump("after-story.19128830".into()));let before=ui.director.state.flags.get("@光").copied().unwrap_or(0);for _ in 0..100{if ui.director.state.flags.get("@公子シナリオをクリアした")==Some(&1){break;}tick(&mut ui);}assert_eq!(ui.director.state.flags.get("@光"),Some(&(before+1)));assert!(ui.story_progress.flags.is_empty());ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());ui.review_mode=false;ui.sync_story_progress();for flag in["@公子シナリオをクリアした","@風子の光を取り戻した","@直幸シナリオをクリアした"]{assert_eq!(ui.story_progress.flags.get(flag),Some(&1));}assert_eq!(ui.story_progress.flags.get("@光"),Some(&(before+1)));assert_ne!(ui.story_progress.flags.get("@子育て編クリアした"),Some(&1));std::fs::remove_dir_all(path).unwrap();
    }


    #[test]
    fn after78_kyou_Z01_and_teacher_saves_history_name_and_progress_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after78-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["kyou-after.02001130","kyou-after.02001990","after-story.19132420","after-story.19132820","after-story.19133770"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert_eq!(ui.director.state.flags.get("G[1600]"),Some(&1));assert_eq!(ui.director.state.return_stack.len(),usize::from(id.starts_with("kyou-after.")));}
        ui.perform(Action::Jump("kyou-after.02001130".into()));assert_eq!(ui.director.state.return_stack.len(),1);ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("运动会前的约定")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());
        ui.perform(Action::Jump("after-story.19133770".into()));let flags=ui.director.state.flags.clone();tick(&mut ui);assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Finished);assert_eq!(ui.director.state.resource,"BG049");assert_eq!(ui.director.state.flags,flags);ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());ui.review_mode=false;ui.sync_story_progress();assert_eq!(ui.story_progress.flags.get("@光"),flags.get("@光"));assert_eq!(ui.story_progress.flags.get("@直幸シナリオをクリアした"),Some(&1));assert_ne!(ui.story_progress.flags.get("@子育て編クリアした"),Some(&1));std::fs::remove_dir_all(path).unwrap();
    }


    #[test]
    fn after79_fever_saves_history_tones_name_and_progress_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after79-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19133780","after-story.19133810","after-story.19133970","after-story.19134440","after-story.19134850","after-story.19135070"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert_eq!(ui.director.state.flags.get("G[1600]"),Some(&1));assert!(ui.director.state.return_stack.is_empty());}
        ui.perform(Action::Jump("after-story.19134440".into()));assert_eq!(ui.director.state.flags.get("@キャラ色"),Some(&7));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("汐的发烧")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());
        ui.perform(Action::Jump("after-story.19135070".into()));let flags=ui.director.state.flags.clone();tick(&mut ui);assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Finished);assert_eq!(ui.director.state.resource,"BG044BH");assert_eq!(ui.director.state.flags,flags);assert_eq!(flags.get("@キャラ色"),Some(&0));ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());ui.review_mode=false;ui.sync_story_progress();assert_eq!(ui.story_progress.flags.get("@光"),flags.get("@光"));assert_ne!(ui.story_progress.flags.get("@子育て編クリアした"),Some(&1));std::fs::remove_dir_all(path).unwrap();
    }


    #[test]
    fn after80_father_decision_saves_history_tones_and_progress_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after80-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19135080","after-story.19135360","after-story.19135640","after-story.19135790","after-story.19136250","after-story.19136540"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert_eq!(ui.director.state.flags.get("G[1600]"),Some(&1));assert!(ui.director.state.return_stack.is_empty());}
        ui.perform(Action::Jump("after-story.19135360".into()));assert_eq!(ui.director.state.flags.get("@キャラ色"),Some(&3));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("父亲的决意")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());
        ui.perform(Action::Jump("after-story.19136540".into()));let flags=ui.director.state.flags.clone();tick(&mut ui);assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Finished);assert_eq!(ui.director.state.resource,"BG033");assert_eq!(ui.director.state.flags,flags);assert_eq!(flags.get("@キャラ色"),Some(&0));ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());ui.review_mode=false;ui.sync_story_progress();assert_eq!(ui.story_progress.flags.get("@光"),flags.get("@光"));assert_ne!(ui.story_progress.flags.get("@子育て編クリアした"),Some(&1));std::fs::remove_dir_all(path).unwrap();
    }


    #[test]
    fn after81_hospital_saves_history_and_progress_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after81-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19136550","after-story.19136580","after-story.19136610","after-story.19136640","after-story.19136850","after-story.19137190"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert_eq!(ui.director.state.flags.get("G[1600]"),Some(&1));assert!(ui.director.state.return_stack.is_empty());}
        ui.perform(Action::Jump("after-story.19136580".into()));assert_eq!(ui.director.state.flags.get("@キャラ色"),Some(&0));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("小镇与家人的牵绊")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());
        ui.perform(Action::Jump("after-story.19137190".into()));let flags=ui.director.state.flags.clone();tick(&mut ui);assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Finished);assert_eq!(ui.director.state.resource,"BG040");assert_eq!(ui.director.state.flags,flags);ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());ui.review_mode=false;ui.sync_story_progress();assert_eq!(ui.story_progress.flags.get("@光"),flags.get("@光"));assert_ne!(ui.story_progress.flags.get("@子育て編クリアした"),Some(&1));std::fs::remove_dir_all(path).unwrap();
    }


    #[test]
    fn after82_winter_CG_saves_history_outro_and_progress_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after82-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19137200","after-story.19137810","after-story.19138090","after-story.19138300","after-story.19138500","after-story.19138580"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert!(ui.director.state.calendar.is_none());assert_eq!(ui.director.state.flags.get("G[1600]"),Some(&1));assert!(ui.director.state.return_stack.is_empty());}
        ui.perform(Action::Jump("after-story.19137810".into()));assert_eq!(ui.director.state.flags.get("@キャラ色"),Some(&1));ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("雪中的旅途")&&!t.value.contains("星期")));assert!(ui.story_progress.flags.is_empty());
        ui.perform(Action::Jump("after-story.19138580".into()));let mut flags=ui.director.state.flags.clone();flags.insert("@キャラ色".into(),0);for _ in 0..20{if ui.director.gate==clannad_remake::direction::Gate::Finished{break;}tick(&mut ui);}assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Finished);assert_eq!(ui.director.state.resource,"SIRO");assert_eq!(ui.director.state.flags,flags);assert!(!ui.director.state.window.shown);assert_eq!(ui.director.state.window.animation_ms,300);assert_eq!(ui.director.state.music.resource.as_deref(),Some("BGM26A"));ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());ui.review_mode=false;ui.sync_story_progress();assert_eq!(ui.story_progress.flags.get("@光"),flags.get("@光"));assert_ne!(ui.story_progress.flags.get("@子育て編クリアした"),Some(&1));std::fs::remove_dir_all(path).unwrap();
    }


    #[test]
    fn after83_fantasy_song_captions_history_and_inspection_progress_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after83-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["fantasy.01008300","fantasy.01008330","fantasy.01010110","fantasy.01010220","fantasy.01010260"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert_eq!(ui.director.state.window.style,"fantasy");assert_eq!(ui.director.state.return_stack.len(),1);}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("幻想世界的告别")));assert!(ui.story_progress.flags.is_empty());ui.perform(Action::Jump("fantasy.01010260".into()));for _ in 0..100{if ui.director.gate==clannad_remake::direction::Gate::Finished{break;}tick(&mut ui);}assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Finished);assert_eq!(ui.director.state.flags.get("@子育て編クリアした"),Some(&1));assert_eq!(ui.director.state.window.style,"normal");ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());ui.review_mode=false;ui.sync_story_progress();assert_eq!(ui.story_progress.flags.get("@子育て編クリアした"),Some(&1));
        for mode in TextMode::ALL {for id in ["SPAPA00","SPAPA10"]{let mut f=Frame::default();f.text_mode=mode;draw_native_caption(&mut f,id,1.,360.);let c=clannad_remake::captions::get(id).unwrap();assert_eq!(f.text.len(),if mode.bilingual(){2}else{1});for t in f.text{assert_eq!(t.value,if t.font==FontTarget::Japanese{c.japanese.clone()}else{c.chinese.clone()});assert_eq!(t.color,[0,0,0,255]);}}}
        // Actual renderer must keep the second caption invisible for1700ms.
        ui.perform(Action::Jump("fantasy.01010260".into()));ui.director.advance();ui.director.tick(300);ui.director.tick(1000);ui.director.tick(1320);ui.director.tick(2400);for(delta,visible)in[(0,false),(1700,false),(1155,true),(1155,true)]{ui.director.tick(delta);let frame=ui.frame();assert_eq!(frame.text.iter().any(|t|t.id.starts_with("card.SPAPA10.")&&t.color[3]>0),visible);}
        std::fs::remove_dir_all(path).unwrap();
    }


    fn assert_review_chapter_continues(ui: &mut Ui, last: &str, next: &str) {
        ui.perform(Action::Jump(last.into()));
        for _ in 0..30 {
            if ui.director.is_message() && ui.engine.node().id == next { break; }
            tick(ui);
        }
        assert_eq!(ui.engine.node().id, next);
        assert_eq!(ui.view, View::Play);
        assert!(ui.story_progress.flags.is_empty());
    }

    #[test]
    fn after84_source_gated_scenes_choice_history_and_preserved_parenting_ending() {
        let path=std::env::temp_dir().join(format!("clannad-after84-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["akio-after.12000020","akio-after.12000160","akio-after.12000210","akio-after.12000270","akio-after.12003600","akio-after.12004290","akio-after.12004430"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert_eq!(ui.director.state.window.style,"normal");assert!(ui.director.state.return_stack.is_empty());assert_eq!(ui.director.state.flags.get("@子育て編クリアした"),Some(&1));}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("为秋生守店")));assert!(ui.story_progress.flags.is_empty());ui.perform(Action::Jump("akio-after.12003300".into()));for _ in 0..20{if ui.director.gate==clannad_remake::direction::Gate::Choice{break;}tick(&mut ui);}assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Choice);let saved=ui.director.snapshot();ui.save(2);ui.load(2);assert_eq!(ui.director.snapshot(),saved);ui.perform(Action::Choice(1));assert!(ui.engine.node().id.starts_with("akio-after."));
        assert_review_chapter_continues(&mut ui, "akio-after.12004430", "akio-after.12004440");
        ui.perform(Action::Jump("fantasy.01010260".into()));for _ in 0..100{if ui.director.gate==clannad_remake::direction::Gate::Finished{break;}tick(&mut ui);}assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Finished);assert_eq!(ui.director.state.message.as_deref(),Some("fantasy.01010260"));assert_eq!(ui.director.state.date,"After Story · 幻想世界的告别");assert_eq!(ui.view, View::Title);ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after85_source_gated_scenes_choice_history_and_preserved_parenting_ending() {
        let path=std::env::temp_dir().join(format!("clannad-after85-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["akio-after.12004440","akio-after.12004540","akio-after.12005080","akio-after.12004730","akio-after.12006780","akio-after.12008030","akio-after.12008780"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert_eq!(ui.director.state.window.style,"normal");assert!(ui.director.state.return_stack.is_empty());assert_eq!(ui.director.state.flags.get("@子育て編クリアした"),Some(&1));}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("秋生的旅行")));assert!(ui.story_progress.flags.is_empty());ui.perform(Action::Jump("akio-after.12004480".into()));for _ in 0..20{if ui.director.gate==clannad_remake::direction::Gate::Choice{break;}tick(&mut ui);}assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Choice);let saved=ui.director.snapshot();ui.save(2);ui.load(2);assert_eq!(ui.director.snapshot(),saved);ui.perform(Action::Choice(1));for _ in 0..10{if ui.engine.node().id=="akio-after.12004930"{break;}tick(&mut ui);}assert_eq!(ui.engine.node().id,"akio-after.12004930");
        assert_review_chapter_continues(&mut ui, "akio-after.12008780", "akio-after.12008790");
        ui.perform(Action::Jump("fantasy.01010260".into()));for _ in 0..100{if ui.director.gate==clannad_remake::direction::Gate::Finished{break;}tick(&mut ui);}assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Finished);assert_eq!(ui.director.state.message.as_deref(),Some("fantasy.01010260"));assert_eq!(ui.director.state.date,"After Story · 幻想世界的告别");assert_eq!(ui.view, View::Title);ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn after86_source_gated_scenes_choice_history_and_preserved_parenting_ending() {
        let path=std::env::temp_dir().join(format!("clannad-after86-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["akio-after.12008790","akio-after.12009080","akio-after.12009560","akio-after.12009910","akio-after.12010140","akio-after.12010180","akio-after.12010200"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert!(!ui.director.state.date_visible());assert_eq!(ui.director.state.window.style,"normal");assert!(ui.director.state.return_stack.is_empty());assert_eq!(ui.director.state.flags.get("@子育て編クリアした"),Some(&1));}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("秋生的承诺")));assert!(ui.story_progress.flags.is_empty());
        ui.perform(Action::Jump("akio-after.12010200".into()));for _ in 0..30{if ui.director.gate==clannad_remake::direction::Gate::Finished{break;}tick(&mut ui);}assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Finished);assert_eq!(ui.director.state.flags.get("@秋生シナリオをクリアした"),Some(&1));ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());
        ui.perform(Action::Jump("fantasy.01010260".into()));for _ in 0..100{if ui.director.gate==clannad_remake::direction::Gate::Finished{break;}tick(&mut ui);}assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Finished);assert_eq!(ui.director.state.message.as_deref(),Some("fantasy.01010260"));assert_eq!(ui.director.state.date,"After Story · 幻想世界的告别");assert_eq!(ui.view, View::Title);ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after87_earned13_reunion_saves_optional_replay_return_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after87-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19138620","after-story.19138660","after-story.19138970","after-story.19139080","after-story.19139120","after-story.19139380"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.flags.get("@光"),Some(&13));assert!(!ui.director.state.date_visible());assert!(ui.director.state.return_stack.is_empty());}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("再次呼唤")));assert!(ui.story_progress.flags.is_empty());ui.perform(Action::Jump("after-story.19138830".into()));for _ in 0..20{if ui.engine.node().id=="after-story.19138910"{break;}assert_ne!(ui.director.gate,clannad_remake::direction::Gate::Choice);tick(&mut ui);}assert_eq!(ui.engine.node().id,"after-story.19138910");
        // Same declared isolated future predicate as the direction test;actual13 unchanged.
        ui.perform(Action::Jump("after-story.19138830".into()));ui.director.state.flags.insert("@渚は助けた".into(),1);for _ in 0..20{if ui.director.gate==clannad_remake::direction::Gate::Choice{break;}tick(&mut ui);}assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Choice);ui.save(2);ui.load(2);ui.perform(Action::Choice(1));for _ in 0..200{if ui.engine.node().id=="after-story.19104210"{break;}tick(&mut ui);}assert_eq!(ui.engine.node().id,"after-story.19104210");assert_eq!(ui.director.state.date,"After Story · 流逝的岁月");assert!(ui.story_progress.flags.is_empty());
        ui.perform(Action::Jump("after-story.19139380".into()));for _ in 0..20{if ui.director.gate==clannad_remake::direction::Gate::Finished{break;}tick(&mut ui);}assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Finished);assert_eq!(ui.director.state.resource,"KURO");ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after88_true_birth_art_saves_captions_movie_skip_and_history_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after88-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19139400","after-story.19139450","after-story.19140010","after-story.19140210","after-story.19140430"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.flags.get("@光"),Some(&13));assert_eq!(ui.director.state.flags.get("@渚は助けた"),Some(&1));assert!(!ui.director.state.date_visible());assert!(ui.director.state.return_stack.is_empty());}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("小镇的奇迹")));assert!(ui.story_progress.flags.is_empty());
        ui.perform(Action::Jump("after-story.19139380".into()));for _ in 0..100{if ui.director.state.effects.movie.is_some(){break;}tick(&mut ui);}assert_eq!(ui.director.state.effects.movie.as_ref().unwrap().resource,"SZZC");let saved=ui.director.snapshot();ui.perform(Action::Skip);ui.update_skipping();assert_eq!(ui.director.snapshot(),saved);ui.stop_skipping();ui.save(2);ui.load(2);assert_eq!(ui.director.snapshot(),saved);assert!(ui.frame().quads.iter().any(|q|q.texture==clannad_remake::assets::SZZC_FRAMES[0].0));
        tick(&mut ui);let cues=ui.director.tick(3000);ui.apply_cues(cues);let frame=ui.frame();assert!(frame.text.iter().any(|t|t.value.contains("让我带你")));tick(&mut ui);ui.perform(Action::Jump("after-story.19140430".into()));tick(&mut ui);assert!(ui.director.state.effects.true_credits.is_some());assert_eq!(ui.director.state.music.resource.as_deref(),Some(clannad_remake::movies::TV_ENDING));ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after89_true_credits_timed_save_skip_gate_history_and_progress_isolation() {
        let path=std::env::temp_dir().join(format!("clannad-after89-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19140440","after-story.19140450","after-story.19140460"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.flags.get("@光"),Some(&13));}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("献给小镇的歌")));assert!(ui.story_progress.flags.is_empty());
        ui.perform(Action::Jump("after-story.19140430".into()));
        tick(&mut ui);
        let start = ui.director.state.effects.true_credits.expect("singing leads directly into the film");
        assert_eq!(start, ui.director.now_ms);
        assert_eq!(ui.director.state.music.resource.as_deref(), Some(clannad_remake::movies::TV_ENDING));
        let saved = ui.director.snapshot();
        ui.perform(Action::Skip);
        ui.update_skipping();
        assert_eq!(ui.director.snapshot(), saved);
        ui.stop_skipping();

        for (slot, time) in [(2, 25000), (3, 50000), (4, 159000), (5, 279000)] {
            let cues = ui.director.tick(start + time - ui.director.now_ms);
            ui.apply_cues(cues);
            let texture = crate::render::TV_ENDING_TEXTURE + clannad_remake::movies::TV_FILM.picture_at(time);
            assert!(ui.frame().quads.iter().any(|q| q.texture == texture && q.rect == [0., 0., 1280., 720.]));
            ui.save(slot);
            let saved = ui.director.snapshot();
            ui.load(slot);
            assert_eq!(ui.director.snapshot(), saved);
        }
        while ui.director.state.effects.true_credits.is_some() { tick(&mut ui); }
        assert_eq!(ui.director.now_ms - start, 284000);
        assert_ne!(ui.director.state.music.resource.as_deref(), Some(clannad_remake::movies::TV_ENDING));
        ui.sync_story_progress();
        assert!(ui.story_progress.flags.is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn after90_epilogue_new_sprite_history_and_independent_caption_voice_saves() {
        let path=std::env::temp_dir().join(format!("clannad-after90-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(37));
        for id in ["after-story.19140520","after-story.19140540","after-story.19140620","after-story.19141160"]{ui.perform(Action::Jump(id.into()));let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);assert_eq!(ui.director.state.flags.get("@光"),Some(&13));assert!(!ui.director.state.date_visible());}
        ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id=="history_date"&&t.value.contains("尾声")));assert!(ui.story_progress.flags.is_empty());
        ui.perform(Action::Jump("after-story.19141800".into()));for _ in 0..60{if ui.director.state.portraits.first().is_some_and(|r|r=="FGMS37"){break;}tick(&mut ui);}assert_eq!(ui.director.state.effects.caption_voice.as_ref().unwrap().0,"800000760");let cues=ui.director.tick(400);ui.apply_cues(cues);let saved=ui.director.snapshot();ui.save(2);ui.load(2);assert_eq!(ui.director.snapshot(),saved);let voices=ui.audio.diagnostics();let voice=voices.iter().find(|v|v.channel=="voice").unwrap();assert_eq!(voice.id,"800000760");assert!(voice.position_ms>=400&&voice.position_ms<1000);let frame=ui.frame();assert!(frame.text.iter().any(|t|t.id.contains("FGMS37")&&t.value.contains("你叫什么名字")));assert_eq!(ui.director.state.effects.message_voice.as_deref(),Some("680303860"));assert_eq!(ui.director.state.effects.caption_voice.as_ref().unwrap().0,"800000760");
        for _ in 0..80{if ui.director.gate==clannad_remake::direction::Gate::Finished{break;}tick(&mut ui);}assert_eq!(ui.director.gate,clannad_remake::direction::Gate::Finished);assert_eq!(ui.director.state.resource,"SIRO");ui.save(3);ui.load(3);assert_eq!(ui.view,View::Title);ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn school_ending_completion_three_source_lines_saves_callee_return_and_history() {
        let path=std::env::temp_dir().join(format!("clannad-common-ending-ui-{}",std::process::id()));let mut ui=Ui::new(path.clone()).unwrap();ui.perform(Action::Open(View::Continue));ui.perform(Action::ReviewGroup(20));
        ui.perform(Action::Jump("school-ending.00090780".into()));
        for id in ["school-ending.00090780","school-ending.00090790","school-ending.00090800"]{assert_eq!(ui.director.state.flags.get("@勝平バッド"),Some(&1));assert_eq!(ui.director.state.resource,"BG009");assert_eq!(ui.director.state.return_stack,vec![65195]);let cues=ui.director.tick(400);ui.apply_cues(cues);let saved=ui.director.snapshot();ui.save(1);ui.load(1);assert_eq!(ui.director.snapshot(),saved);ui.reveal_all=true;assert_eq!(ui.engine.node().id,id);if id!="school-ending.00090800"{tick(&mut ui);}}
        let before=ui.departure.clone().unwrap();tick(&mut ui);assert_eq!(ui.engine.node().id,"school-ending.00090810");assert!(ui.director.state.return_stack.is_empty());ui.perform(Action::Rollback);assert_eq!(ui.director.snapshot(),before);ui.perform(Action::Open(View::History));assert!(ui.frame().text.iter().any(|t|t.id.starts_with("history_")));ui.sync_story_progress();assert!(ui.story_progress.flags.is_empty());std::fs::remove_dir_all(path).unwrap();
    }

}
