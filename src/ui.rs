mod progress;
pub(crate) mod audio_setup;
use crate::{
    audio::{Audio, MusicContext},
    fonts::{DEFAULT_FAMILY, FontColor, FontPreferences, FontTarget, TextMode},
    render::{Frame, Rect, TextStyle},
    settings::{ReadProgress, Settings},
};
use clannad_remake::{
    direction::{AnimationBank, Cue, Director, PlaybackSnapshot, State as StageState},
    persistence,
    story::{Engine, OPENING_SHOTS, Scene},
};
use std::{path::PathBuf, time::Instant};
mod archive;
mod achievements;
mod bindings;
use bindings::BindingAction;
pub use bindings::HeldInput;
mod calendar;
mod choices;
mod confirm;
mod continuation;
mod credits;
mod extras;
mod cg_gallery;
mod music_room;
mod diagnostics;
mod fonts;
mod history;
mod hd_import;
mod menu;
mod original_art;
mod preferences;
mod settings;
mod settings_design;
mod settings_input;
mod stage;
mod true_credits;
mod after_captions;
mod text;
mod title;
mod toast;
mod timeline;
pub(crate) use timeline::navigator::texture as timeline_navigation_texture;

const INK: [u8; 4] = [35, 51, 57, 255];
const MUTED: [u8; 4] = [95, 109, 108, 255];
const ROSE: [u8; 4] = [151, 65, 84, 255];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Title,
    Play,
    Pause,
    TitleConfirm,
    Save,
    Load,
    History,
    Settings,
    Fonts,
    Scenes,
    End,
    Credits,
    Extras,
    MusicRoom,
    CgGallery,
    Achievements,
    Timeline,
    QuitConfirm,
    Continue,
}
#[derive(Clone, Debug)]
pub enum Action {
    Start(bool),
    StartAfterStory,
    Jump(String),
    Calendar(String),
    Continue,
    Advance,
    Rollback,
    Open(View),
    Back,
    Save(usize),
    Load(usize),
    ArchivePage(usize),
    PickArchive(usize),
    Auto,
    Replay,
    SelectFont(FontTarget, String),
    FontDropdown(FontTarget),
    FontDropdownScroll(i32),
    FontScope(bool),
    FontSearch,
    ResetFonts,
    FontStyle(FontTarget, bool),
    TextMode(TextMode),
    FontEditTarget(FontTarget),
    FontSizeInput,
    FontSizeReset(FontTarget),
    FontShadow(FontTarget),
    OpenFontColor(FontColor),
    CloseFontColor,
    FontColorPreset([u8; 3]),
    Ignore,
    SettingsTab(usize),
    HdHelp,
    HdChoose(bool),
    HdRemove,
    Setting(settings::SettingChange),
    SelectVoice(usize),
    ScrollVoice(f32),
    SettingsShortcut(usize),
    Binding(BindingAction),
    ToggleDialogue,
    ReturnFromSettings,
    VoicePreview(usize),
    ResetSettings,
    RequestReset(settings_input::ResetScope),
    CancelReset,
    ConfirmReset,
    Slider(settings_input::SliderTarget),
    AudioPreview(crate::audio::PreviewMix),
    ReplayPreview,
    Skip,
    HistoryVoice(String),
    HistoryJump(usize),
    FinishHistoryJump,
    CloseHistory,
    HistoryLanguages,
    HistoryLanguage(TextMode),
    Scroll(i32),
    Choice(usize),
    Quit,
    Fullscreen,
    Music(music_room::Control),
    Gallery(cg_gallery::Control),
    Achievement(achievements::Control),
    Timeline(timeline::Control),
    SkipTitle,
    TitleSelect(usize),
    ReviewGroup(usize),
    ReviewPage(i32),
    ReviewChapter(Option<usize>),
    ReviewChapterPage(i32),
    ReviewSearch,
    ReviewClearSearch,
}
pub enum Signal {
    None,
    Quit,
    Fullscreen,
    ApplyWindowSettings,
}
#[derive(Clone)]
pub struct Button {
    pub rect: Rect,
    pub action: Action,
}
pub struct Ui {
    pub engine: Engine,
    pub audio: Audio,
    pub view: View,
    previous: View,
    pub buttons: Vec<Button>,
    pub cursor: (f32, f32),
    pub speed: f32,
    pub automatic: bool,
    pub hidden: bool,
    line_started: Instant,
    reveal_all: bool,
    line_completed_ms: Option<u64>,
    history: history::History,
    save_dir: PathBuf,
    archive: archive::Archive,
    timeline: timeline::Timeline,
    toast: Option<(String, Instant)>,
    pub director: Director,
    animations: AnimationBank,
    last_tick: Instant,
    direction_history: Vec<PlaybackSnapshot>,
    departure: Option<PlaybackSnapshot>,
    submillis_us: u64,
    diagnostics: diagnostics::Logger,
    title: title::TitleState,
    credits: credits::State,
    extras: extras::State,
    music_room: music_room::State,
    cg_gallery: cg_gallery::State,
    achievements: achievements::State,
    menu: menu::MenuState,
    choices: choices::ChoiceState,
    confirmation: confirm::State,
    navigation: Vec<View>,
    review_mode: bool,
    review_group: usize,
    review_month: usize,
    review_page: usize,
    review_browser: continuation::Browser,
    font_preferences: FontPreferences,
    font_preferences_path: PathBuf,
    available_fonts: Vec<crate::fonts::FontFamily>,
    font_browser: fonts::Browser,
    font_size_editor: Option<fonts::SizeEditor>,
    font_dropdown: Option<FontTarget>,
    font_dropdown_offset: usize,
    font_dropdown_focus: usize,
    font_edit_target: FontTarget,
    font_preview_target: Option<FontTarget>,
    font_color_picker: Option<FontColor>,
    pub settings: Settings,
    settings_path: PathBuf,
    artwork: original_art::Selection,
    hd_import: hd_import::State,
    settings_tab: usize,
    settings_design: settings_design::State,
    settings_preview_started: Instant,
    panel: settings_input::PanelState,
    story_progress: clannad_remake::profile::Progress,
    story_progress_path: PathBuf,
    read_progress: ReadProgress,
    read_progress_path: PathBuf,
    pub skipping: bool,
    inputs: bindings::InputState,
    skip_held: bool,
    skip_blocked: bool,
    read_dirty: bool,
}
impl Ui {
    pub fn cursor_visible(&self) -> bool {
        self.view != View::Play || !self.director.state.effects.cursor_hidden
    }
    pub fn new(save_dir: PathBuf) -> anyhow::Result<Self> {
        let mut engine = Engine::parse(include_str!("../assets/story/opening.json"))?;
        engine.attach_japanese(include_str!("../assets/story/japanese.json"))?;
        // The asynchronous audio setup verifies availability before enabling gameplay.
        let font_preferences_path = save_dir.join("font-settings.json");
        let (font_preferences, font_error) = match FontPreferences::load(&font_preferences_path) {
            Ok(preferences) => (preferences, None),
            Err(error) => (FontPreferences::default(), Some(error.to_string())),
        };
        let settings_path = save_dir.join("settings.json");
        let (settings, settings_error) = match Settings::load(&settings_path) {
            Ok(settings) => (settings, None),
            Err(error) => (Settings::default(), Some(error.to_string())),
        };
        let save_dir = save_dir.join(&engine.story.id);
        let read_progress_path = save_dir.join("read-progress.json");
        let read_progress = crate::settings::read_json(&read_progress_path)
            .unwrap_or_else(|error| {
                eprintln!("无法读取已读记录：{error}");
                None
            })
            .unwrap_or_default();
        let mut director = Director::embedded()?;
        director.set_visual_preferences(
            settings.transition_speed,
            settings.no_transition_animation,
            settings.no_window_animation,
        );
        let story_progress_path=save_dir.join("story-progress.json");
        let story_progress=progress::load(&story_progress_path,&director);
        let mut audio = Audio::inactive();
        audio.apply_settings(&settings.audio);
        director.validate_nodes(
            &engine
                .story
                .nodes
                .iter()
                .map(|n| n.id.clone())
                .collect::<Vec<_>>(),
        )?;
        let archive = archive::Archive::new(&engine)?;
        let music_room = music_room::State::load(&save_dir);
        Ok(Self {
            cg_gallery: cg_gallery::State::load(&save_dir),
            achievements: achievements::State::load(&save_dir, &story_progress),
            extras: Default::default(),
            music_room,
            timeline: timeline::Timeline::new(&save_dir),
            archive,
            engine,
            audio,
            view: View::Title,
            previous: View::Play,
            buttons: Vec::new(),
            cursor: (-1., -1.),
            speed: settings.text_speed,
            automatic: false,
            hidden: false,
            line_started: Instant::now(),
            reveal_all: false,
            line_completed_ms: None,
            history: history::History::default(),
            save_dir,
            toast: font_error
                .or(settings_error)
                .map(|error| (format!("{error}，已使用默认设置"), Instant::now())),
            director,
            animations: AnimationBank::embedded()?,
            last_tick: Instant::now(),
            direction_history: Vec::new(),
            departure: None,
            submillis_us: 0,
            diagnostics: diagnostics::Logger::new()?,
            title: title::TitleState::default(),
            credits: credits::State::default(),
            menu: menu::MenuState::default(),
            choices: choices::ChoiceState::default(),
            confirmation: confirm::State::default(),
            navigation: Vec::new(),
            review_mode: false,
            review_group: 0,
            review_month: 0,
            review_page: 0,
            review_browser: Default::default(),
            font_preferences,
            font_preferences_path,
            available_fonts: vec![DEFAULT_FAMILY.into()],
            font_browser: Default::default(),
            font_size_editor: None,
            font_dropdown: None,
            font_dropdown_offset: 0,
            font_dropdown_focus: 0,
            font_edit_target: FontTarget::Game,
            font_preview_target: None,
            font_color_picker: None,
            settings,
            settings_path,
            artwork: Default::default(),
            hd_import: Default::default(),
            settings_tab: 0,
            settings_design: settings_design::State::default(),
            settings_preview_started: Instant::now(),
            panel: settings_input::PanelState::default(),
            story_progress,
            story_progress_path,
            read_progress,
            read_progress_path,
            skipping: false,
            inputs: Default::default(),
            skip_held: false,
            skip_blocked: false,
            read_dirty: false,
        })
    }
    pub(crate) fn notify(&mut self, text: impl Into<String>) {
        self.toast = Some((text.into(), Instant::now()));
    }
    pub fn start_audio(&mut self) {
        self.audio = Audio::new();
        self.audio.apply_settings(&self.settings.audio);
        if self.view == View::Play {
            self.sync_audio(true);
        } else if self.title_background() {
            self.start_title_audio();
        } else {
            self.audio.set_theme("title");
        }
        self.reset_frame_clock();
    }
    pub fn reset_frame_clock(&mut self) {
        self.last_tick = Instant::now();
    }
    pub fn title_menu_ready(&self) -> bool {
        self.view == View::Title && self.title.ready()
    }
    pub fn complete(&self) -> bool {
        if self.director.state.effects.message_instant {
            return true;
        }
        (self.director.is_message()
            || self.director.gate == clannad_remake::direction::Gate::Choice)
            && (self.reveal_all
                || self.settings.instant_text
                || self.message_seconds() * self.speed >= self.displayed_character_count() as f32)
    }
    fn message_seconds(&self) -> f32 {
        self.director
            .now_ms
            .saturating_sub(self.director.state.message_started_ms) as f32
            / 1000.
    }
    fn line_changed(&mut self) {
        self.line_started = Instant::now();
        self.reveal_all = false;
        self.line_completed_ms = None;
        self.hidden = false;
    }
    fn sync_audio(&mut self, voice: bool) {
        self.audio.stop_effects();
        self.sync_ambience();
        if let Some(resource) = self.director.state.music.resource.as_deref() {
            let theme = music_theme(resource);
            self.audio.restore_music(
                theme,
                self.director
                    .now_ms
                    .saturating_sub(self.director.state.music.started_ms),
                self.director.state.music.looping,
            );
            if self.audio.available() {
                self.heard_music(theme);
            }
        } else {
            self.audio.stop_music();
        }
        self.audio
            .set_music_gain(self.director.state.music.gain(self.director.now_ms));
        if voice && let Some((id,start))=&self.director.state.effects.caption_voice {
            self.audio.play_caption_voice_at(id,self.director.now_ms.saturating_sub(*start));
            return;
        }
        self.audio
            .play_voice(if voice && self.director.is_message() {
                if self.director.state.effects.message_voice_bound {
                    self.director.state.effects.message_voice.as_deref()
                } else {
                    self.engine.node().voice.as_deref()
                }
            } else {
                None
            });
    }
    fn apply_cues(&mut self, cues: Vec<Cue>) {
        let ended = matches!(cues.last(), Some(Cue::End));
        let mut message_changed = false;
        for cue in cues {
            match cue {
                Cue::Message(id) => {
                    let entry = self.director.take_message_snapshot(&id);
                    if self.engine.node().id != id {
                        if let Some(saved) = self.departure.take() {
                            self.direction_history.push(saved);
                            self.engine.visit(&id).expect("validated direction message");
                        } else if self.engine.history_nodes().next().is_none() {
                            // A calendar or intro may have a script anchor before its first spoken line.
                            self.engine.seek(&id).expect("validated direction message");
                        } else {
                            // Older saves can resume inside a timed cue without a pending bookmark.
                            let mut replay = self.director.clone();
                            replay.seek(&self.engine.node().id).expect("previous message entry");
                            self.direction_history.push(replay.snapshot());
                            self.engine.visit(&id).expect("validated direction message");
                        }
                        // Engine keeps the newest 1,000 messages. Evict matching
                        // stage snapshots with the same boundary, so a long day
                        // remains loadable and rollback stays aligned.
                        let excess = self
                            .direction_history
                            .len()
                            .saturating_sub(self.engine.history_nodes().count());
                        self.direction_history.drain(..excess);
                    }
                    if !self.review_mode && let Some(stage) = &entry {
                        self.timeline.journal.scene(&id, stage);
                    }
                    self.departure = entry;
                    message_changed = true;
                }
                Cue::Music(resource) => {
                    let theme = music_theme(&resource);
                    if theme == clannad_remake::movies::TV_ENDING {
                        self.audio.play_voice(None);
                        self.audio.stop_effects();
                    }
                    self.audio.restore_music(theme, 0, self.director.state.music.looping);
                    if self.audio.available() {
                        self.heard_music(theme);
                    }
                }
                Cue::Voice(id) => self.audio.play_voice(Some(&id)),
                Cue::StopMusic => self.audio.stop_music(),
                Cue::Sound { resource, channel } => self.audio.play_effect(&resource, channel),
                Cue::Achievement(id) if !self.review_mode => self.achievements.queue(id, true),
                Cue::Achievement(_) => {}
                Cue::End => {} // Finish after recording the final message and permanent flags.
            }
        }
        if !self.review_mode {
            self.timeline.journal.choice(&self.director);
            if self.timeline.journal.cursor.is_some() {
                self.timeline.journal.resume = self.timeline.journal.cursor.map(|c| c.0);
            }
        }
        if message_changed {
            self.line_changed();
        }
        self.audio
            .set_music_gain(self.director.state.music.gain(self.director.now_ms));
        if ended {
            self.toast = None;
        }
        self.sync_story_progress();
        self.save_achievements();
        if ended {
            self.autosave();
            self.show_story_end();
        } else {
            self.sync_ambience();
        }
    }
    fn sync_ambience(&mut self) {
        // Only original PCM loop commands start ambient tracks. SIZEN is
        // still absent here; an outdoor picture alone never starts it.
        self.audio.set_outdoor_ambience(false);
        if self.view != View::End {
            self.audio
                .sync_ambient(&self.director.state.effects.ambient, self.director.now_ms);
        }
    }
    fn slot(&self, slot: usize) -> PathBuf {
        self.save_dir.join(format!("slot-{slot}.json"))
    }
    fn write_slot(&self, slot: usize) -> anyhow::Result<()> {
        let mut snapshot = self.engine.snapshot();
        snapshot.review = self.review_mode;
        snapshot.timeline_visit = self.timeline.journal.cursor.filter(|_| !self.review_mode);
        snapshot.direction = Some(self.director.snapshot());
        snapshot.direction_history = self.direction_history.clone();
        snapshot.direction_pending = self.departure.clone();
        persistence::write_snapshot(&self.slot(slot), &snapshot)
    }
    pub fn save(&mut self, slot: usize) {
        if self.director.gate == clannad_remake::direction::Gate::Ready {
            self.notify("开始阅读后再保存");
            return;
        }
        match self.write_slot(slot) {
            Ok(()) => {
                if slot == 0 {
                    self.notify("快速存档已保存");
                } else {
                    if self.view == View::Save {
                        self.update_archive_slot(slot);
                    }
                    self.notify(format!("已保存到存档 {slot:02}"));
                }
            }
            Err(error) => self.notify(format!("保存失败：{error}")),
        }
    }
    pub fn load(&mut self, slot: usize) {
        let restored = (|| -> anyhow::Result<_> {
            let mut saved = persistence::read_snapshot(&self.slot(slot))?;
            if let Some(node) = self.engine.node_by_id(&saved.node_id) {
                saved.node_id = node.id.clone();
            }
            for id in &mut saved.history {
                if let Some(node) = self.engine.node_by_id(id) {
                    *id = node.id.clone();
                }
            }

            if let Some(direction) = saved.direction.take() {
                saved.direction = Some(self.director.upgrade_snapshot(direction)?);
            }
            for direction in &mut saved.direction_history {
                *direction = self.director.upgrade_snapshot(direction.clone())?;
            }
            if let Some(pending) = saved.direction_pending.take() {
                saved.direction_pending = Some(self.director.upgrade_snapshot(pending)?);
            }
            let review = saved.review;
            if let Some(direction) = &saved.direction {
                self.director.validate_snapshot(direction, &saved.node_id)?;
            }
            anyhow::ensure!(
                saved.direction_history.len() <= saved.history.len(),
                "演出历史长度无效"
            );
            for (node, direction) in saved.history.iter().zip(&saved.direction_history) {
                self.director.validate_snapshot(direction, node)?;
            }
            let direction = saved.direction.clone();
            let mut history = saved.direction_history.clone();
            let mut pending = saved.direction_pending.clone();
            if let Some(pending) = &pending {
                self.director.validate_snapshot(pending, &saved.node_id)?;
            } else if let Some(stage) = &direction
                && !matches!(stage.gate, clannad_remake::direction::Gate::Message)
                && stage.state.message.as_deref() == Some(&saved.node_id)
            {
                // Early saves may contain the live choice or transition but no bookmark
                // for the spoken line. Recover its message gate independently of the live gate.
                let mut replay = self.director.clone();
                replay.seek(&saved.node_id)?;
                pending = Some(replay.snapshot());
            }
            if history.len() < saved.history.len() {
                let mut replay = self.director.clone();
                for id in &saved.history[history.len()..] {
                    replay.seek(id)?;
                    history.push(replay.snapshot());
                }
            }
            let visit = saved.timeline_visit.filter(|(id, _)| self.timeline.journal.by_id.contains_key(id));
            let legacy_bookmark = (!review && visit.is_none()).then(|| saved.clone());
            self.engine.restore(saved)?;
            if let Some(direction) = direction {
                self.director.restore(direction, &self.engine.node().id)?;
            } else {
                self.director.seek(&self.engine.node().id)?;
            }
            self.direction_history = history;
            self.departure = pending.or_else(|| self.director.is_message().then(|| self.director.snapshot()));
            self.timeline.journal.cursor = visit.filter(|_| !review);
            if let Some(saved) = legacy_bookmark {
                self.timeline.journal.restore_slot(&saved, &self.engine, &self.archive, &self.director);
            }
            if !review {
                self.timeline.journal.resume = self.timeline.journal.cursor.map(|c| c.0);
            }
            Ok(review)
        })();
        match restored {
            Ok(review) => {
                self.toast = None;
                self.stop_skipping();
                self.review_mode = review;
                if self.director.is_story_ending() {
                    self.restore_ending_progress();
                } else {
                    self.install_story_globals();
                }
                self.navigation.clear();
                self.line_changed();
                self.last_tick = Instant::now();
                self.resume_story_view();
                if self.view != View::Title {
                    self.notify("已回到存档位置");
                }
            }
            Err(error) => self.notify(format!("读取失败：{error}")),
        }
    }
    fn resume_story_view(&mut self) {
        if self.director.is_story_ending() {
            self.show_story_end();
        } else {
            self.view = if self.director.gate == clannad_remake::direction::Gate::Finished {
                View::End
            } else {
                View::Play
            };
            self.sync_audio(true);
            self.audio.resume_scene_audio();
        }
    }
    pub fn perform(&mut self, action: Action) -> Signal {
        if self.hd_import.help {
            if matches!(action, Action::Back) { self.close_hd_help(); }
            return Signal::None;
        }
        if !matches!(action, Action::FontSizeInput) { self.finish_font_size_edit(); }
        if self.menu.closing()
            && matches!(
                action,
                Action::Advance
                    | Action::Rollback
                    | Action::Choice(_)
                    | Action::Skip
                    | Action::Auto
            )
        {
            return Signal::None;
        }
        let before = self.view;
        let signal = self.perform_inner(action);
        if before != self.view {
            self.blur_review_search();
            self.collection_view_changed(before);
            self.inputs.edit = None;
            self.buttons.clear();
            self.menu_view_changed();
        }
        signal
    }
    fn perform_inner(&mut self, action: Action) -> Signal {
        if self.view == View::History && self.history.rewinding() {
            match action {
                Action::Back | Action::CloseHistory | Action::FinishHistoryJump => self.finish_history_jump(),
                Action::Fullscreen => return Signal::Fullscreen,
                Action::Quit => return Signal::Quit,
                _ => {}
            }
            return Signal::None;
        }
        match action {
            Action::Timeline(control) => self.timeline_control(control),
            Action::StartAfterStory => return self.start_after_story(),
            Action::Start(preview) => {
                self.stop_skipping();
                self.review_mode = preview;
                self.timeline.journal.cursor = None;
                self.navigation.clear();
                self.engine.restart(preview);
                self.view = View::Play;
                self.direction_history.clear();
                self.departure = None;
                self.last_tick = Instant::now();
                self.reveal_all = false;
                self.audio.resume_scene_audio();
                self.audio.play_voice(None);
                self.audio.stop_music();
                if preview {
                    self.director
                        .seek(&self.engine.node().id)
                        .expect("preview direction");
                    self.departure = Some(self.director.snapshot());
                    self.line_changed();
                    self.sync_audio(true);
                } else {
                    let cues = self.director.reset_with_flags(self.story_progress.start_flags());
                    self.apply_cues(cues);
                }
            }
            Action::Jump(id) => match self.engine.seek(&id) {
                Ok(()) => {
                    let day = (self.view == View::Continue)
                        .then(|| continuation::review_day(self.review_group))
                        .flatten();
                    self.stop_skipping();
                    self.review_mode = true;
                    self.navigation.clear();
                    self.automatic = false;
                    self.view = View::Play;
                    if let Some(day) = day {
                        self.director.seek_on_day(&self.engine.node().id, day)
                    } else {
                        self.director.seek(&self.engine.node().id)
                    }
                    .expect("shot direction");
                    self.direction_history.clear();
                    self.departure = Some(self.director.snapshot());
                    self.line_changed();
                    self.sync_audio(true);
                    self.last_tick = Instant::now();
                    self.audio.resume_scene_audio();
                    self.reveal_all = true;
                }
                Err(error) => self.notify(error.to_string()),
            },
            Action::Continue => self.load(0),
            Action::Calendar(id) => match self.director.seek_calendar(&id) {
                Ok(()) => {
                    let node = self
                        .director
                        .state
                        .message
                        .as_ref()
                        .expect("calendar follows story message")
                        .clone();
                    self.engine.seek(&node).expect("calendar source position");
                    self.review_mode = true;
                    self.navigation.clear();
                    self.automatic = false;
                    self.direction_history.clear();
                    self.departure = None;
                    self.view = View::Play;
                    self.line_changed();
                    self.sync_audio(false);
                    self.audio.resume_scene_audio();
                    self.last_tick = Instant::now();
                }
                Err(error) => self.notify(error.to_string()),
            },
            Action::Advance => {
                if self.view == View::Title {
                    return self.activate_title();
                }
                if self.view != View::Play {
                    return Signal::None;
                }
                if self.hidden {
                    self.hidden = false;
                    return Signal::None;
                }
                if !self.director.is_message() {
                    if matches!(
                        self.director.gate,
                        clannad_remake::direction::Gate::Time {
                            barrier: clannad_remake::direction::Barrier::Transition,
                            ..
                        }
                    ) && !self.settings.click_skip_transitions
                        && !self.skipping
                        && !self.skip_held
                    {
                        return Signal::None;
                    }
                    let cues = self.director.advance();
                    self.apply_cues(cues);
                } else if !self.complete() {
                    self.reveal_all = true;
                } else {
                    self.record_read();
                    self.flush_read_progress();
                    self.departure = Some(self.director.snapshot());
                    if !self.director.state.effects.preserve_scene_voice {
                        self.audio.stop_voice_for_advance();
                    }
                    let cues = self.director.advance();
                    self.apply_cues(cues);
                }
            }
            Action::Rollback => {
                self.stop_skipping();
                if self.view == View::Play && self.engine.rollback() {
                    let restored = self
                        .direction_history
                        .pop()
                        .filter(|s| s.state.message.as_deref() == Some(&self.engine.node().id));
                    if let Some(saved) = restored {
                        self.director
                            .restore(saved, &self.engine.node().id)
                            .expect("rollback direction");
                    } else {
                        self.director
                            .seek(&self.engine.node().id)
                            .expect("rollback entry");
                    }
                    self.timeline.journal.rewind(&self.director.snapshot());
                    self.install_story_globals();
                    self.departure = Some(self.director.snapshot());
                    self.line_changed();
                    self.sync_audio(true);
                    self.last_tick = Instant::now();
                    self.reveal_all = true;
                }
            }
            Action::Open(view) => {
                let view = if view == View::Fonts {
                    self.show_selected_fonts();
                    if self.view == View::Settings {
                        return self.perform(Action::SettingsTab(5));
                    }
                    self.settings_tab = 5;
                    View::Settings
                } else {
                    view
                };
                self.finish_slider();
                self.settings_design.select_tab(self.settings_tab);
                self.settings_design.tick(0, false);
                self.panel.focus = None;
                self.audio.stop_preview();
                self.stop_skipping();
                self.flush_read_progress();
                self.settings_preview_started = Instant::now();
                self.last_tick = Instant::now();
                if (self.view == View::Play && view != View::Title)
                    || matches!(view, View::Settings | View::Fonts)
                {
                    self.audio.pause_scene_audio();
                }
                if view == View::Title {
                    self.toast = None;
                    self.autosave();
                    self.navigation.clear();
                    self.start_title_audio();
                    self.audio.play_voice(None);
                    self.audio.resume_scene_audio();
                    self.title.finish();
                }
                if matches!(self.view, View::Title | View::Play | View::End) {
                    self.previous = self.view;
                }
                if view != View::Title {
                    self.navigation.push(self.view);
                }
                self.view = view;
                if view == View::Timeline {
                    self.open_timeline();
                }
                if view == View::Fonts {
                    self.show_selected_fonts();
                }
                if view == View::History {
                    self.open_history();
                }
            }
            Action::Back => {
                if self.view == View::Timeline && self.timeline.dismiss_details() {
                    return Signal::None;
                }
                if self.view == View::CgGallery && self.cg_gallery.back() {
                    return Signal::None;
                }
                if self.view == View::Achievements && self.achievements.close_memory() {
                    return Signal::None;
                }
                if self.view == View::History && self.history.close_languages() {
                    return Signal::None;
                }
                self.finish_slider();
                if self.font_color_picker.take().is_some() {
                    self.panel.focus = None;
                    return Signal::None;
                }
                if self.panel.reset.take().is_some() {
                    self.panel.focus = None;
                    return Signal::None;
                }
                self.panel.focus = None;
                if self.font_dropdown.take().is_some() {
                    return Signal::None;
                }
                self.audio.stop_preview();
                self.last_tick = Instant::now();
                self.view = self.navigation.pop().unwrap_or(self.previous);
                if self.view == View::Play
                    && self.director.gate == clannad_remake::direction::Gate::Finished
                {
                    self.show_story_end();
                }
                if !matches!(self.view, View::Settings | View::Fonts)
                    && (self.view == View::Play
                        || self.previous == View::Title
                        || matches!(self.view, View::Title | View::End))
                {
                    self.audio.resume_scene_audio();
                } else {
                    self.audio.pause_scene_audio();
                }
            }
            Action::ArchivePage(page) => self.set_archive_page(page),
            Action::PickArchive(slot) => self.pick_archive(slot),
            Action::Save(slot) => self.save(slot),
            Action::Load(slot) => self.load(slot),
            Action::Auto => {
                self.automatic = !self.automatic;
                self.notify(if self.automatic {
                    "自动阅读已开启"
                } else {
                    "自动阅读已关闭"
                });
            }
            Action::Replay if self.director.state.effects.caption_voice.is_some() => {
                let (id,_)=self.director.state.effects.caption_voice.as_ref().unwrap();
                self.audio.play_caption_voice_at(id,0);
            }
            Action::Replay => {
                self.audio
                    .play_voice(if self.director.state.effects.message_voice_bound {
                        self.director.state.effects.message_voice.as_deref()
                    } else {
                        self.engine.node().voice.as_deref()
                    })
            }
            Action::SelectFont(target, family) => self.select_font(target, family),
            Action::FontDropdown(target) => {
                self.toggle_font_dropdown(target);
            }
            Action::FontDropdownScroll(delta) => self.scroll_font_dropdown(delta),
            Action::FontScope(all) => self.set_font_scope(all),
            Action::FontSearch => self.focus_font_search(),
            Action::FontSizeInput => self.begin_font_size_edit(),
            Action::FontSizeReset(target) => {
                let delta = target.default_size() - self.font_preferences.size(target);
                self.change_setting(settings::SettingChange::FontSize(target, delta));
            }
            Action::ResetFonts => {
                self.font_preview_target = None;
                self.reveal_all |= self.complete();
                self.settings.text_mode = TextMode::Chinese;
                self.font_preferences = FontPreferences::default();
                self.font_dropdown = None;
                self.font_color_picker = None;
                self.save_font_preferences();
                self.save_settings();
            }
            Action::FontStyle(target, outline) => {
                self.font_preview_target = Some(target);
                self.font_preferences.toggle_style(target, outline);
                self.save_font_preferences();
            }
            Action::TextMode(mode) => {
                self.font_preview_target = None;
                self.reveal_all |= self.complete();
                self.settings.text_mode = mode;
                self.save_settings();
            }
            Action::FontEditTarget(target) => {
                self.font_preview_target = Some(target);
                self.finish_slider();
                self.font_edit_target = target;
                if self.font_dropdown.is_some() {
                    self.open_font_browser(target);
                }
                self.font_color_picker = None;
                self.panel.focus = None;
            }
            Action::FontShadow(target) => {
                self.font_preview_target = Some(target);
                self.font_preferences.toggle_shadow(target);
                self.save_font_preferences();
            }
            Action::OpenFontColor(kind) => {
                self.font_preview_target = Some(self.font_edit_target);
                self.settings_design.tick(0, false);
                self.font_dropdown = None;
                self.font_color_picker = Some(kind);
                self.panel.focus = None;
            }
            Action::CloseFontColor => {
                self.finish_slider();
                self.font_color_picker = None;
                self.panel.focus = None;
            }
            Action::FontColorPreset(color) => {
                if let Some(kind) = self.font_color_picker {
                    self.font_preferences
                        .set_color(self.font_edit_target, kind, color);
                    self.save_font_preferences();
                }
            }
            Action::Ignore => {}
            Action::HdHelp => self.open_hd_help(),
            Action::HdChoose(append) => self.choose_hd_zips(append),
            Action::HdRemove => self.remove_hd_zips(),
            Action::SettingsTab(tab) => {
                self.inputs.edit = None;
                let tab = tab.min(5);
                self.finish_slider();
                if self.panel.focus.is_some() {
                    self.panel.focus = Some(Self::settings_tab_rect(tab));
                }
                if self.settings_tab != tab {
                    self.settings_design.page.begin();
                    self.settings_design.select_tab(tab);
                }
                self.settings_tab = tab;
                self.font_dropdown = None;
                self.font_color_picker = None;
                self.settings_preview_started = Instant::now();
                self.audio.stop_preview();
            }
            Action::Setting(change) => return self.change_setting(change),
            Action::ScrollVoice(delta) => self.settings_design.scroll_voices(delta),
            Action::SelectVoice(character) => {
                if character < crate::audio::VOICE_CHARACTERS.len()
                    && character != self.settings_design.character
                {
                    self.finish_slider();
                    self.audio.stop_preview();
                    self.settings_design.voice.begin();
                    self.settings_design.volume.select(
                        self.settings.audio.character_volumes[self.settings_design.character],
                        self.settings.audio.character_volumes[character],
                    );
                    self.settings_design.character = character;
                }
            }
            Action::SettingsShortcut(index) => {
                self.inputs.edit = None;
                self.settings_design.select_shortcut(index);
            }
            Action::Binding(action) => self.edit_binding(action),
            Action::ToggleDialogue => self.toggle_dialogue(),
            Action::ReturnFromSettings => {
                self.font_dropdown = None;
                self.font_color_picker = None;
                self.navigation
                    .retain(|view| !matches!(view, View::Pause | View::Settings | View::Fonts));
                return self.perform(Action::Back);
            }
            Action::VoicePreview(character) => {
                if self.audio.previewing_character(character) {
                    self.audio.stop_preview();
                } else if self.audio.available() {
                    self.audio.preview_voice(character);
                } else {
                    self.notify("音频设备不可用，请检查系统声音输出");
                }
            }
            Action::RequestReset(scope) => {
                self.inputs.edit = None;
                self.font_dropdown = None;
                self.finish_slider();
                self.audio.stop_preview();
                self.buttons.clear();
                self.open_reset_confirmation(scope);
            }
            Action::CancelReset => {
                self.panel.reset = None;
                self.panel.focus = None;
            }
            Action::ConfirmReset => return self.confirm_settings_reset(),
            Action::Slider(_) => {}
            Action::ReplayPreview => self.settings_preview_started = Instant::now(),
            Action::AudioPreview(mode) => {
                if self.audio.available() {
                    self.audio.toggle_preview_mix(mode);
                } else {
                    self.notify("音频设备不可用，请检查系统声音输出");
                }
            }
            Action::ResetSettings => {
                self.font_preview_target = None;
                self.reveal_all |= self.complete();
                self.cancel_artwork_selection();
                self.settings = Settings::default();
                self.font_preferences = FontPreferences::default();
                self.font_dropdown = None;
                self.font_color_picker = None;
                self.save_font_preferences();
                self.apply_settings();
                self.save_settings();
                self.notify("所有设置已恢复默认");
                return Signal::ApplyWindowSettings;
            }
            Action::Skip => {
                self.skipping = !self.skipping;
                self.skip_blocked = false;
                if self.skipping {
                    self.automatic = false;
                }
            }
            Action::HistoryJump(index) => self.begin_history_jump(index),
            Action::FinishHistoryJump => {}
            Action::HistoryVoice(id) => {
                if self.audio.previewing_clip(&id) {
                    self.audio.stop_preview();
                } else {
                    self.audio.preview_clip(&id);
                }
            }
            Action::CloseHistory => {
                self.history.close_languages();
                return self.perform_inner(Action::Back);
            }
            Action::HistoryLanguages => self.history.toggle_languages(),
            Action::HistoryLanguage(mode) => self.history.select_language(mode),
            Action::Scroll(delta) => self.history.scroll(delta),
            Action::Choice(i) => {
                if self.view == View::Play {
                    if let Ok(cues) = self.director.choose(i) {
                        if let Some(cursor) = &mut self.timeline.journal.cursor {
                            cursor.1 = Some(i);
                        }

                        if !self.director.state.effects.preserve_scene_voice {
                            self.audio.stop_voice_for_advance();
                        }
                        self.apply_cues(cues);
                    }
                }
            }
            Action::ReviewGroup(group) => self.select_review_group(group),
            Action::ReviewPage(delta) => {
                let max = self.review_page_count().saturating_sub(1);
                self.review_page = (self.review_page as i32 + delta).clamp(0, max as i32) as usize;
            }
            Action::ReviewChapter(chapter) => self.select_review_chapter(chapter),
            Action::ReviewChapterPage(delta) => self.scroll_review_chapters(delta),
            Action::ReviewSearch => self.focus_review_search(),
            Action::ReviewClearSearch => self.clear_review_query(),
            Action::Quit => return Signal::Quit,
            Action::Fullscreen => return Signal::Fullscreen,
            Action::Gallery(control) => self.gallery_control(control),
            Action::Achievement(control) => self.achievement_control(control),
            Action::Music(control) => self.music_control(control),
            Action::SkipTitle => self.title.finish(),
            Action::TitleSelect(index) => self.select_title(index),
        }
        Signal::None
    }
    pub(super) fn toggle_dialogue(&mut self) {
        if self.view == View::Play {
            self.hidden = !self.hidden;
        }
    }
    pub fn escape(&mut self) {
        if self.hd_import.help { self.close_hd_help(); return; }
        if self.view == View::Play {
            self.perform(Action::Open(View::Pause));
        } else if self.view != View::Title {
            self.perform(Action::Back);
        }
    }
    pub fn update(&mut self) {
        self.poll_artwork();
        self.poll_hd_import();
        let now = Instant::now();
        let micros = now
            .duration_since(self.last_tick)
            .as_micros()
            .min(u64::MAX as u128) as u64
            + self.submillis_us;
        let delta = micros / 1000;
        self.submillis_us = micros % 1000;
        self.last_tick = now;
        if self.menu.needs_sync(self.view) {
            self.menu_view_changed();
        }
        let closing = self.menu.closing();
        if self.menu.tick(delta, !self.settings.no_window_animation) && self.view == View::Play {
            self.audio.resume_scene_audio();
        }
        self.settings_design
            .tick(delta, !self.settings.no_window_animation);
        self.tick_settings_hover(delta);
        if matches!(self.view, View::Save | View::Load) {
            let pointer = self
                .menu
                .pointer_ready()
                .then(|| self.menu.local_point(false, self.cursor));
            self.archive
                .tick_pages(delta, pointer, !self.settings.no_window_animation);
        }
        if self.view == View::Credits {
            self.credits.tick(
                delta,
                self.menu.local_point(false, self.cursor),
                !self.settings.no_window_animation,
            );
        }
        if self.view == View::History {
            self.history.tick_navigation(
                delta,
                self.menu.local_point(false, self.cursor),
                self.menu.pointer_ready(),
                !self.settings.no_window_animation,
            );
        }
        let music_context = match self.view {
            View::Settings | View::Fonts => MusicContext::Settings,
            View::Pause => MusicContext::Pause,
            _ if self.navigation.contains(&View::Pause) => MusicContext::Pause,
            _ => MusicContext::Scene,
        };
        self.audio.update_mix(delta, music_context);
        if matches!(self.view, View::Play | View::End) && !self.review_mode {
            self.achievements.tick_notice(delta, !self.settings.no_window_animation);
        }
        self.save_achievements();
        self.tick_collection(delta);
        if self.title_background() && self.view != View::MusicRoom {
            self.tick_title_orbs(delta);
        }
        if self.view == View::Play && !closing {
            let cues = self.director.tick(delta);
            self.apply_cues(cues);
        } else if self.view == View::Title {
            self.tick_title(delta);
        }
        self.tick_choices(delta);
        if self.view == View::Play
            && self.director.is_message()
            && self.complete()
            && self.line_completed_ms.is_none()
        {
            self.line_completed_ms = Some(self.director.now_ms);
        }
        if !self.skipping && !self.skip_held {
            self.record_read();
        }
        if !closing {
            self.update_skipping();
        }
        let count = self.displayed_character_count();
        if self.view == View::Play
            && !closing
            && self.automatic
            && self.director.is_message()
            && self.complete()
            && !self.audio.speaking()
            && self.line_completed_ms.is_some_and(|completed| {
                self.director.now_ms.saturating_sub(completed) >= self.settings.auto_wait_ms(count)
            })
        {
            self.perform(Action::Advance);
        }
        if self.view == View::History && self.history.tick_rewind(delta) {
            self.perform(Action::FinishHistoryJump);
        }
        if self
            .toast
            .as_ref()
            .is_some_and(|(_, t)| t.elapsed() >= toast::LIFETIME)
        {
            self.toast = None;
        }
    }
    fn button(
        &mut self,
        f: &mut Frame,
        id: &str,
        label: &str,
        rect: Rect,
        action: Action,
        enabled: bool,
        large: bool,
    ) {
        if matches!(self.view, View::Settings | View::Fonts) {
            self.settings_button(f, id, label, rect, action, enabled, large);
            return;
        }
        let pointer = if menu::is_menu(self.view) {
            self.menu.local_point(self.view == View::Pause, self.cursor)
        } else {
            self.cursor
        };
        let hover = enabled && contains(rect, pointer);
        let settings_surface = matches!(self.view, View::Settings | View::Fonts);
        if settings_surface {
            f.rect(
                rect,
                if enabled {
                    self.menu_control(false)
                } else {
                    [0.72, 0.73, 0.71, 0.1]
                },
            );
            f.rect(
                [rect[0], rect[1] + rect[3] - 1., rect[2], 1.],
                [0.40, 0.48, 0.43, 0.30],
            );
        }
        if hover {
            f.rect(rect, [0.50, 0.68, 0.82, 0.20]);
            f.rect(
                [rect[0], rect[1] + rect[3] - 2., rect[2], 2.],
                [0.48, 0.65, 0.78, 0.8],
            );
        }
        f.text(
            id,
            label,
            [
                rect[0]
                    + if settings_surface && rect[2] < 45. {
                        5.
                    } else {
                        12.
                    },
                rect[1] + 8.,
                rect[2]
                    - if settings_surface && rect[2] < 45. {
                        10.
                    } else {
                        18.
                    },
                rect[3] - 8.,
            ],
            if large {
                26.
            } else if settings_surface {
                20.
            } else {
                18.
            },
            if !enabled {
                [137, 146, 143, 220]
            } else if matches!(self.view, View::Save | View::Load) {
                self.menu.palette.ink
            } else if hover {
                ROSE
            } else {
                INK
            },
        );
        if settings_surface {
            f.text.last_mut().unwrap().style.weight = glyphon::Weight::MEDIUM;
        }
        if enabled {
            self.buttons.push(Button { rect, action });
        }
    }
    fn reading_button(&mut self, f: &mut Frame, id: &str, label: &str, rect: Rect, action: Action) {
        let hover = contains(rect, self.cursor);
        if hover {
            f.rect(rect, [0.56, 0.71, 0.92, 0.16]);
        }
        let [x, y, width, height] = rect;
        let size = 16.;
        let line_height = size * 1.5;
        f.styled_text(
            id,
            label,
            [x, y + (height - line_height) * 0.5, width, line_height],
            size,
            if hover {
                [255, 255, 255, 255]
            } else {
                [190, 209, 236, 255]
            },
            TextStyle {
                centered: true,
                ..Default::default()
            },
        );
        self.buttons.push(Button { rect, action });
    }

    fn draw_direction_layers(&self, f: &mut Frame, state: &StageState, now: u64, text_fade: f32) {
        let mut layers = Vec::new();
        for active in &state.psc {
            if let Some(definition) = self.director.psc_definition(active.index) {
                // Group the remake credits under the existing personal signature.
                if definition.credit.as_ref().is_some_and(|credit| matches!(credit.heading.as_str(), "effect" | "program")) {
                    continue;
                }
                for layer in &definition.layers {
                    if layer.visible {
                        layers.push((active, definition, layer));
                    }
                }
            }
        }
        layers.sort_by_key(|(_, _, layer)| layer.object_offset);
        for (active, definition, layer) in layers {
            let elapsed = now.saturating_sub(active.started_ms);
            let Some(frame) = self
                .animations
                .sample(&layer.animation, layer.start_set, elapsed)
            else {
                continue;
            };
            if frame.pattern < 0 || frame.tr_byte == 0 {
                continue;
            }
            let alpha = frame.tr_byte as f32 / 255.;
            let x = (layer.position[0] + frame.x) as f32;
            let y = (layer.position[1] + frame.y) as f32 * 0.75;
            let resource = layer.resource.to_ascii_uppercase();
            if let Some(pack) = &f.original_pack
                && (resource.starts_with("SPSCKEY")
                    || resource.starts_with("SPSCLT")
                    || resource.starts_with("SPSCLN"))
                && let Some(key) = pack.pattern(&resource, frame.pattern as usize)
                && let Some([w, h]) = pack.size(key)
            {
                f.image([x, y, w, h * 0.75], 0, alpha);
                let q = f.quads.last_mut().unwrap();
                q.original = Some(key);
                q.additive = layer.blend_id == 1;
            } else if resource == "SPSCKEY00" {
                // Preserve cloud proportions using cover/overscan for the original 1440px tall pan.
                f.image(
                    [x - 320., y, 1920., 1080.],
                    crate::render::scene_texture(Scene::Sky),
                    alpha,
                );
            } else if resource == "SPSCKEY10" {
                let [width, height] = crate::render::KEY_PRESENTED_SIZE;
                // Keep the source center under 4:3 -> 16:9 adaptation without
                // vertically squeezing the publisher's logo.
                let top = y + height * 0.75 * 0.5 - height * 0.5;
                f.image(
                    [x, top, width, height],
                    crate::render::KEY_PRESENTED_TEXTURE,
                    alpha,
                );
            } else if resource == "SPSCKEY20" {
                debug_assert_eq!(layer.blend_id, 1);
                f.glow([x, y, 850., 642.], [1., 0.97, 0.88, alpha * 0.32], false);
            } else if resource == "SPSCKEY30" {
                debug_assert_eq!(layer.blend_id, 1);
                f.glow([x, y, 837., 315.75], [0.75, 0.86, 1., alpha * 0.24], true);
            } else if resource.starts_with("SPSCLT") {
                f.glow([x, y, 195., 146.25], [1., 0.97, 0.90, alpha * 0.45], false);
            } else if resource.starts_with("SPSCLN") {
                f.rect([x, y, 929., 1.], [0.45, 0.55, 0.68, alpha * 0.6]);
            } else {
                let light_background = matches!(
                    resource_scene(&state.resource),
                    Scene::Snow | Scene::White
                );
                let color = if light_background {
                    [61, 77, 103, (255. * alpha * text_fade) as u8]
                } else {
                    [245, 249, 255, (255. * alpha * text_fade) as u8]
                };
                let key = format!("psc{}.{}", active.index, layer.object_offset);
                if let Some(credit) = &definition.credit {
                    let heading = resource.starts_with("SPSCJOB");
                    let text = match (heading, credit.heading.as_str()) {
                        (true, "graphics") => "art remake & staging",
                        (false, "graphics") => "Murongxin\n\ncode & UI\nMurongxin",
                        (true, heading) => heading,
                        (false, _) => credit.names.as_str(),
                    };
                    if !light_background {
                        f.game_text(
                            format!("{key}.shadow"),
                            text,
                            [x + 1., y + 1., 430., 160.],
                            if heading { 20. } else { 19. },
                            [8, 20, 37, (220. * alpha * text_fade) as u8],
                        );
                    }
                    f.game_text(
                        key,
                        text,
                        [x, y, 430., 160.],
                        if heading { 20. } else { 19. },
                        color,
                    );
                }
            }
        }
    }

    fn draw_story_stage(
        &self,
        f: &mut Frame,
        state: &StageState,
        now: u64,
        hide_portraits: bool,
        in_play: bool,
    ) {
        let start = (f.quads.len(), f.text.len());
        if state.effects.route_credits.is_some()
            && clannad_remake::credits::misae_prelude(&state.flags)
        {
            // The credits take over the final scene, including its existing FGMS15 portrait.
            draw_stage(f, "BG043B", &[], 1.);
            f.pillarbox_stage(start);
            return;
        }
        let transition = state.transition.as_ref();
        if let Some(transition) = transition.filter(|t| t.progress(now) < 1.) {
            let fade = transition.progress(now);
            let card_text_start = f.text.len();
            stage::draw(
                f,
                &transition.from,
                if hide_portraits {
                    &[]
                } else {
                    &transition.from_portraits
                },
                1.,
                stage::Effects {
                    composition: Some(&transition.from_composition),
                    filter: &transition.from_filter,
                    tone: transition.from_tone,
                    motion: transition.from_motion.as_ref(),
                    change: None,
                    now,
                    animations: &self.animations,
                    botan: None,
                },
            );
            if let Some(calendar) = &transition.from_calendar {
                calendar::draw(
                    f,
                    calendar,
                    now,
                    in_play,
                );
            }
            // Text is composited after quads; explicitly fade outgoing
            // source title cards rather than relying on the next background.
            for text in &mut f.text[card_text_start..] {
                text.color[3] = (text.color[3] as f32 * (1. - fade)) as u8;
            }
            self.draw_direction_layers(f, state, now, 1. - fade);
            stage::draw(
                f,
                &transition.to,
                if hide_portraits {
                    &[]
                } else {
                    &transition.to_portraits
                },
                fade,
                stage::Effects {
                    composition: Some(&transition.to_composition),
                    filter: &transition.to_filter,
                    tone: transition.to_tone,
                    motion: None,
                    change: None,
                    now,
                    animations: &self.animations,
                    botan: None,
                },
            );
        } else {
            stage::draw(
                f,
                &state.resource,
                if hide_portraits {
                    &[]
                } else {
                    &state.portraits
                },
                1.,
                stage::Effects {
                    composition: Some(&state.effects.composition),
                    filter: &state.filter_mode,
                    tone: *state.flags.get("@キャラ色").unwrap_or(&0),
                    motion: state.portrait_motion.as_ref(),
                    change: if hide_portraits {
                        None
                    } else {
                        state.portrait_change.as_ref()
                    },
                    now,
                    animations: &self.animations,
                    botan: state.effects.botan.as_ref(),
                },
            );
            self.draw_direction_layers(f, state, now, 1.);
            if let Some(calendar) = &state.calendar {
                calendar::draw(
                    f,
                    calendar,
                    now,
                    in_play,
                );
            }
        }
        f.pillarbox_stage(start);
    }

    fn draw_story_overlays(&self, f: &mut Frame, state: &StageState, now: u64) {
        stage::overlays(
            f,
            &state.effects,
            &state.flags,
            now,
            self.settings.text_mode.primary() == FontTarget::Japanese,
        );
        if !self.hidden {
            true_credits::draw_subtitles(f, &state.effects, now);
        }
        if let Some(skill) = &state.effects.skill_master {
            let t =
                (now.saturating_sub(skill.started_ms) as f32 / 1000.).min(1.);
            let y = 260. + 38. * (1. - t);
            f.rect([240., y, 800., 88.], [0.93, 0.96, 1., t * 0.93]);
            let blocks = text::language_blocks(
                &skill.text,
                &skill.japanese,
                self.settings.text_mode,
                [260., y + 12., 760., 72.],
                28.,
                2, &f.fonts,
            );
            let start = f.text.len();
            text::draw_blocks(
                f,
                "skill.master",
                &blocks,
                None,
                [38, 66, 92, (255. * t) as u8],
            );
            for line in &mut f.text[start..] {
                line.style.centered = true;
            }
        }
    }

    pub fn frame(&mut self) -> Frame {
        if self.menu.needs_sync(self.view) {
            self.menu_view_changed();
        }
        let mut f = Frame::with_fonts(self.font_preferences.clone());
        f.hd_art = self.settings.hd_art;
        if self.settings.original_art {
            f.original_pack = self.artwork.pack.clone();
        }
        f.text_mode = self.settings.text_mode;
        self.buttons.clear();
        self.panel.sliders.clear();
        if self.view == View::Extras || (self.view == View::Title && self.extras.progress > 0.) {
            self.draw_extras(&mut f);
            return f;
        }
        if self.view == View::Timeline {
            self.draw_timeline(&mut f);
            if let Some((message, started)) = &self.toast {
                toast::draw(&mut f, message, started.elapsed());
            }
            return f;
        }
        if self.view == View::CgGallery {
            self.draw_cg_gallery(&mut f);
            return f;
        }
        if self.view == View::Achievements {
            self.draw_achievements(&mut f);
            return f;
        }
        if self.view == View::MusicRoom {
            self.draw_music_room(&mut f);
            if let Some((message, started)) = &self.toast {
                toast::draw(&mut f, message, started.elapsed());
            }
            return f;
        }
        if self.title_background() {
            self.draw_title_background(&mut f);
        } else {
            self.draw_story_stage(&mut f, &self.director.state, self.director.now_ms,
                self.confirmation_replaces_stage_portraits(), self.view == View::Play);
        }
        if self.view != View::Title {
            self.draw_story_overlays(&mut f, &self.director.state, self.director.now_ms);
        }
        if self.view == View::Play && !self.review_mode && !self.menu.closing() {
            self.cg_gallery.observe_stage(&f);
        }
        if self.view == View::History && self.history.rewinding() {
            self.draw_history_rewind(&mut f);
            return f;
        }
        if menu::is_menu(self.view) || self.menu.closing() {
            f.frost = Some((f.quads.len(), f.text.len(), self.menu.amount));
            f.rect(
                [0., 0., 1280., 720.],
                [0.04, 0.08, 0.13, 0.18 * self.menu.amount],
            );
        }
        let menu_start = (f.quads.len(), f.text.len());
        if self.view == View::Title {
            self.draw_title(&mut f);
        } else {
            if self.view == View::Play
                && !self.menu.closing()
                && !self.hidden
                && self.director.state.window.opacity(self.director.now_ms) > 0.
            {
                let quad_start = f.quads.len();
                let text_start = f.text.len();
                let blocks = self.dialogue_blocks();
                let body_top = blocks[0].rect[1];
                let band_top = body_top - 16.;
                f.vertical_gradient(
                    [0., band_top - 36., 1280., 36.],
                    [0.025, 0.065, 0.14, 0.],
                    [0.025, 0.065, 0.14, self.settings.window_opacity],
                );
                f.rect(
                    [0., band_top, 1280., 720. - band_top],
                    [0.025, 0.065, 0.14, self.settings.window_opacity],
                );
                f.rect([80., band_top, 1120., 1.], [0.68, 0.79, 0.96, 0.28]);
                let node = self.engine.node();
                let speaker = self.dialogue_speaker(node);
                if !speaker.is_empty() {
                    let name_size = 25. * self.font_preferences.size_scale(self.settings.text_mode.primary());
                    let name_height = (name_size * 1.5).max(38.);
                    let name_top = band_top - name_height - 4.;
                    let name_width: f32 = if self.settings.text_mode.bilingual() {
                        330.
                    } else {
                        200.
                    };
                    let name_units: f32 = speaker
                        .chars()
                        .map(|ch| if ch.is_ascii() { 0.65 } else { 1. })
                        .sum();
                    let name_width = name_width.max(name_units * name_size / 0.92 + 23.);
                    f.rect(
                        [80., name_top, name_width, name_height],
                        [0.04, 0.10, 0.21, self.settings.window_opacity],
                    );
                    f.rect([80., name_top, 3., name_height], [0.70, 0.82, 0.97, 0.9]);
                    f.text(
                        "speaker",
                        speaker,
                        [92., name_top, name_width - 23., name_height],
                        name_size,
                        [223, 235, 255, 255],
                    );
                    f.text.last_mut().unwrap().font = self.settings.text_mode.primary();
                    f.text.last_mut().unwrap().font_size_is_final = true;
                }
                let visible = if self.director.state.effects.message_clear {
                    Some(0)
                } else if self.complete() {
                    None
                } else {
                    Some((self.message_seconds() * self.speed) as usize)
                };
                text::draw_blocks(&mut f, "dialogue", &blocks, visible, [242, 246, 254, 255]);
                f.text(
                    "continue_marker",
                    "◇",
                    [1183., 632., 30., 30.],
                    16.,
                    [191, 212, 244, 255],
                );
                let labels = [
                    ("history", "历史", Action::Open(View::History)),
                    ("timeline", "时间线", Action::Open(View::Timeline)),
                    ("replay", "重听", Action::Replay),
                    (
                        "auto",
                        if self.automatic {
                            "停止自动"
                        } else {
                            "自动"
                        },
                        Action::Auto,
                    ),
                    (
                        "skip",
                        if self.is_fast_forwarding() {
                            "停止快进"
                        } else {
                            "快进"
                        },
                        Action::Skip,
                    ),
                    ("save", "存档", Action::Open(View::Save)),
                    ("load", "读取", Action::Open(View::Load)),
                    ("preferences", "设置", Action::Open(View::Settings)),
                    ("menu", "菜单", Action::Open(View::Pause)),
                ];
                f.rect([80., 688., 1120., 1.], [0.68, 0.79, 0.96, 0.15]);
                let button_width = 83.;
                let gap = 1.;
                let step = button_width + gap;
                let left = 1200. - (step * labels.len() as f32 - gap);
                for (i, (id, label, action)) in labels.into_iter().enumerate() {
                    self.reading_button(
                        &mut f,
                        id,
                        label,
                        [left + i as f32 * step, 689., button_width, 31.],
                        action,
                    );
                }
                if self.settings.show_date && self.director.state.date_visible() {
                    f.game_text(
                        "chapter",
                        &self.director.state.date,
                        [100., 691., 330., 28.],
                        15.,
                        [158, 184, 220, 255],
                    );
                }
                let opacity = self.director.state.window.opacity(self.director.now_ms);
                for quad in &mut f.quads[quad_start..] {
                    quad.tint[3] *= opacity;
                    quad.bottom_tint[3] *= opacity;
                }
                for text in &mut f.text[text_start..] {
                    text.color[3] = (text.color[3] as f32 * opacity) as u8;
                }
            } else if self.view == View::Pause {
                self.pause_menu(&mut f);
            } else if matches!(self.view, View::Save | View::Load) {
                self.draw_archive(&mut f);
            } else if matches!(self.view, View::QuitConfirm | View::TitleConfirm) {
                self.draw_navigation_confirmation(&mut f);
            } else if self.view == View::History {
                self.draw_history(&mut f);
            } else if self.view == View::Credits {
                self.draw_title_credits(&mut f);
            } else if self.view == View::Continue {
                self.draw_continuation(&mut f);
            } else if self.view != View::Play {
                self.menu_surface(&mut f, [70., 55., 1140., 610.]);
                let heading = match self.view {
                    View::Pause => "暂停片刻",
                    View::Settings => "环境设置",
                    View::Fonts => "文本与字体",
                    View::Scenes => "开场场景",
                    View::End => "章节结束",
                    _ => "",
                };
                if matches!(self.view, View::Settings | View::Fonts) {
                    self.settings_header(&mut f);
                } else {
                    f.text("panel_heading", heading, [110., 85., 880., 70.], 35., INK);
                    self.button(
                        &mut f,
                        "back",
                        "返回",
                        [1075., 88., 95., 45.],
                        Action::Back,
                        true,
                        false,
                    );
                    f.rect([110., 160., 1050., 1.], [0.49, 0.54, 0.49, 0.3]);
                }
                match self.view {
                    View::Fonts => self.draw_font_settings(&mut f),
                    View::Scenes => {
                        for (i, (_, label, id)) in OPENING_SHOTS.iter().enumerate() {
                            let x = if i % 2 == 0 { 145. } else { 670. };
                            let row_spacing = 400. / OPENING_SHOTS.len().div_ceil(2) as f32;
                            let y = 195. + (i / 2) as f32 * row_spacing;
                            let rect = [x, y, 455., 74.];
                            let hover = contains(rect, self.menu.local_point(false, self.cursor));
                            f.rect(rect, [0.19, 0.32, 0.48, if hover { 0.16 } else { 0.07 }]);
                            let scene = self
                                .engine
                                .story
                                .nodes
                                .iter()
                                .find(|node| node.id == *id)
                                .expect("opening shot entry")
                                .scene;
                            f.image(
                                [x + 10., y + 10., 96., 54.],
                                crate::render::scene_texture(scene),
                                1.,
                            );
                            f.text(
                                format!("shot{i}"),
                                *label,
                                [x + 125., y + 20., 320., 44.],
                                24.,
                                INK,
                            );
                            self.buttons.push(Button {
                                rect,
                                action: Action::Jump((*id).into()),
                            });
                        }
                    }
                    View::Settings => self.draw_settings(&mut f),
                    View::End => {
                        f.text(
                            "end_note",
                            if self.director.state.date.starts_with("After Story") {
                                format!("已读完{}。",self.director.state.date)
                            } else {
                                format!(
                                    "已读完当前路线截至{}的制作内容。",
                                    self.director
                                        .state
                                        .date
                                        .split('·')
                                        .next()
                                        .unwrap_or("4月27日")
                                        .trim()
                                )
                            },
                            [280., 245., 850., 80.],
                            30.,
                            INK,
                        );
                        self.button(
                            &mut f,
                            "again",
                            "从第一章开始",
                            [300., 405., 300., 65.],
                            Action::Start(false),
                            true,
                            true,
                        );
                        self.button(
                            &mut f,
                            "end_title",
                            "返回标题",
                            [700., 405., 300., 65.],
                            Action::Open(View::Title),
                            true,
                            true,
                        );
                    }
                    _ => {}
                }
            }
        }
        if !self.menu.closing() {
            self.draw_choices(&mut f);
        }
        if self.view == View::Play
            && !self.menu.closing()
            && let Some(shake) = &self.director.state.shake
        {
            let offset = shake.offset(self.director.now_ms);
            for q in &mut f.quads {
                q.rect[0] += offset[0];
                q.rect[1] += offset[1];
            }
            for t in &mut f.text {
                t.rect[0] += offset[0];
                t.rect[1] += offset[1];
            }
        }
        if self.view == View::Play
            && !self.menu.closing()
            && let Some((started, amplitude, period)) = self.director.state.effects.continuous_shake
        {
            let phase = self.director.now_ms.saturating_sub(started) as f32 / period.max(1) as f32
                * std::f32::consts::TAU;
            let fade = self.director.state.effects.continuous_shake_stop.map_or(
                1.,
                |(start, duration)| {
                    1. - (self.director.now_ms.saturating_sub(start) as f32
                        / duration.max(1) as f32)
                        .min(1.)
                },
            );
            let offset = phase.sin() * amplitude as f32 * fade;
            let offset_y =
                phase.sin() * self.director.state.effects.continuous_shake_y as f32 * fade;
            for q in &mut f.quads {
                q.rect[0] += offset;
                q.rect[1] += offset_y;
            }
            for text in &mut f.text {
                text.rect[0] += offset;
                text.rect[1] += offset_y;
            }
        }
        self.draw_settings_overlay(&mut f);
        self.menu_finish_frame(&mut f, menu_start);
        self.draw_hd_help(&mut f);
        if let Some((message, started)) = &self.toast {
            // System feedback stays above all UI text and outside scene shake.
            toast::draw(&mut f, message, started.elapsed());
        }
        if matches!(self.view, View::Play | View::End) && !self.review_mode {
            self.draw_achievement_notice(&mut f);
        }
        f
    }
}
fn draw_native_caption(frame: &mut Frame, resource: &str, alpha: f32, center_y: f32) {
    let Some(caption) = clannad_remake::captions::get(resource) else { return };
    let lines = if frame.text_mode.bilingual() {
        vec![(caption.chinese.as_str(), FontTarget::Game, center_y - 56., 28.),
             (caption.japanese.as_str(), FontTarget::Japanese, center_y - 8., 24.)]
    } else if frame.text_mode.primary() == FontTarget::Japanese {
        vec![(caption.japanese.as_str(), FontTarget::Japanese, center_y - 26., 28.)]
    } else {
        vec![(caption.chinese.as_str(), FontTarget::Game, center_y - 26., 28.)]
    };
    for (index, (text, font, y, size)) in lines.into_iter().enumerate() {
        frame.styled_text(format!("card.{resource}.{index}"), text,
            [0., y, 1280., 52.], size, [caption.color[0], caption.color[1], caption.color[2], (255. * alpha) as u8],
            TextStyle { centered: true, ..Default::default() });
        frame.text.last_mut().unwrap().font = font;
    }
}

fn draw_stage(f: &mut Frame, resource: &str, portraits: &[String], alpha: f32) {
    if resource == "AKA" {
        f.rect([0., 0., 1280., 720.], [1., 0., 0., alpha]);
    } else if let Some(art) = clannad_remake::assets::art(resource) {
        f.story_image(resource, art.texture, [0., 0., 1280., 720.], alpha, false);
    } else {
        let scene = resource_scene(resource);
        if matches!(scene, Scene::White | Scene::Black) {
            draw_scene(f, scene, alpha);
        } else {
            f.story_image(
                resource,
                crate::render::scene_texture(scene),
                [0., 0., 1280., 720.],
                alpha,
                false,
            );
        }
    }
    for portrait in portraits {
        if let Some(art) = clannad_remake::assets::portrait_art(portrait, resource) {
            f.story_image(
                portrait,
                art.texture,
                art.sprite_rect,
                alpha,
                portrait.starts_with("CG"),
            );
        } else if ["KURO", "SIRO", "AKA"].contains(&portrait.as_str()) {
            draw_stage(f, portrait, &[], alpha);
        } else if clannad_remake::captions::get(portrait).is_some() {
            draw_native_caption(f, portrait, alpha, 368.);
        } else if let Some((chinese, japanese)) = match portrait.as_str() {
            "FGMS32" => Some(("我们开始一起攀登。", "俺たちは登り始める。")),
            "FGMS33" => Some(("这长长的，", "長い、")),
            "FGMS34" => Some(("这长长的，长长的坡道。", "長い、長い坂道を。")),
            _ => None,
        } {
            let x = if portrait == "FGMS32" { 481. } else { 449. };
            if f.text_mode.bilingual() {
                let blocks = text::language_blocks(
                    chinese,
                    japanese,
                    f.text_mode,
                    [x, 301., 650., 92.],
                    32.,
                    1, &f.fonts,
                );
                text::draw_blocks(
                    f,
                    &format!("card.{portrait}"),
                    &blocks,
                    None,
                    [20, 25, 30, (255. * alpha) as u8],
                );
            } else {
                f.text(
                    format!("card.{portrait}"),
                    if f.text_mode.primary() == FontTarget::Japanese {
                        japanese
                    } else {
                        chinese
                    },
                    [x, 345., 650., 62.],
                    32.,
                    [20, 25, 30, (255. * alpha) as u8],
                );
                f.text.last_mut().unwrap().font = f.text_mode.primary();
            }
        }
    }
}
fn contains(r: Rect, p: (f32, f32)) -> bool {
    p.0 >= r[0] && p.0 <= r[0] + r[2] && p.1 >= r[1] && p.1 <= r[1] + r[3]
}

fn draw_scene(f: &mut Frame, scene: Scene, alpha: f32) {
    if matches!(scene, Scene::Black | Scene::White) {
        let value = if scene == Scene::White { 1. } else { 0. };
        f.rect([0., 0., 1280., 720.], [value, value, value, alpha]);
    } else {
        f.image(
            [0., 0., 1280., 720.],
            crate::render::scene_texture(scene),
            alpha,
        );
    }
}

fn music_theme(resource: &str) -> &'static str {
    match resource {
        "BGM30" => "title",
        "BGM26A" => "fantasy",
        "BGM01" => "town",
        "BGM02A" => "nagisa",
        "BGM08A" => "BGM08A",
        "BGM08C" => "BGM08C",
        "BGM10" => "BGM10",
        "BGM10B" => "BGM10B",
        "BGM14" => "BGM14",
        "BGM05A" => "BGM05A",
        "BGM06" => "BGM06",
        "BGM08B" => "BGM08B",
        "BGM09A" => "BGM09A",
        "BGM09B" => "BGM09B",
        "BGM11" => "BGM11",
        "BGM15" => "BGM15",
        _ => clannad_remake::assets::MUSIC_IDS
            .iter()
            .find(|id| **id == resource)
            .copied()
            .expect("unmapped music"),
    }
}
fn resource_scene(resource: &str) -> Scene {
    match resource.to_ascii_uppercase().as_str() {
        "KURO" => Scene::Black,
        "AKA" => Scene::Black,
        "SIRO" => Scene::White,
        "BG300" => Scene::Snow,
        "BG031" => Scene::Road,
        "BG033" => Scene::Gate,
        "BG080" => Scene::Sky,
        "BG011" => Scene::Uphill,
        "FGNG01A" => Scene::NagisaA,
        "FGNG01B" => Scene::NagisaB,
        "FGNG01C" => Scene::NagisaC,
        "FGNG01D" => Scene::NagisaD,
        "FGNG01E" => Scene::NagisaE,
        _ if clannad_remake::assets::art(resource).is_some() => Scene::Chapter,
        _ => panic!("unmapped scene {resource}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    pub(super) fn temporary_ui(label: &str) -> (Ui, PathBuf) {
        let path =
            std::env::temp_dir().join(format!("clannad-direction-{label}-{}", std::process::id()));
        (Ui::new(path.clone()).unwrap(), path)
    }
    #[test]
    fn scripted_voice_continuation_overrides_advance_and_restores_the_user_setting() {
        let (mut ui, path) = temporary_ui("scripted-voice");
        ui.view = View::Play;
        ui.director = Director::parse(
            r#"{"steps":[
            {"kind":"voice_scene_policy","action":"push"},
            {"kind":"voice_scene_policy","action":"preserve"},
            {"kind":"voice","clip_id":"041400820"},
            {"kind":"message","node_id":"chapter1.00700"},
            {"kind":"message","node_id":"chapter1.00810"},
            {"kind":"voice_scene_policy","action":"pop"},
            {"kind":"message","node_id":"chapter1.00860"},
            {"kind":"message","node_id":"chapter1.00920"}
        ]}"#,
        )
        .unwrap();
        let cues = ui.director.tick(0);
        ui.apply_cues(cues);
        for expected in ["chapter1.00810", "chapter1.00860"] {
            ui.reveal_all = true;
            ui.perform(Action::Advance);
            assert_eq!(ui.engine.node().id, expected);
            assert!(
                ui.audio
                    .diagnostics()
                    .iter()
                    .any(|t| t.channel == "voice" && t.id == "041400820")
            );
        }
        assert!(!ui.director.state.effects.preserve_scene_voice);
        ui.reveal_all = true;
        ui.perform(Action::Advance);
        assert_eq!(ui.engine.node().id, "chapter1.00920");
        assert!(ui.audio.diagnostics().iter().all(|t| t.channel != "voice"));
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn nagisa_corridor_lighting_follows_the_scene_and_restores_from_a_save() {
        let (mut ui, path) = temporary_ui("nagisa-window-light");
        let window = clannad_remake::assets::art("CGNG33_WINDOW_RIGHT")
            .unwrap()
            .texture;
        let slope = clannad_remake::assets::art("CGNG33").unwrap().texture;
        ui.perform(Action::Jump("chapter8.nagisa.18027870".into()));
        assert_eq!(ui.director.state.portraits, ["CGNG33"]);
        let frame = ui.frame();
        assert!(frame.quads.iter().any(|q| q.texture == window));
        assert!(!frame.quads.iter().any(|q| q.texture == slope));
        ui.perform(Action::Save(1));

        ui.perform(Action::Jump("chapter2.03290".into()));
        let frame = ui.frame();
        assert!(frame.quads.iter().any(|q| q.texture == slope));
        assert!(!frame.quads.iter().any(|q| q.texture == window));

        ui.perform(Action::Load(1));
        assert_eq!(ui.engine.node().id, "chapter8.nagisa.18027870");
        assert!(ui.frame().quads.iter().any(|q| q.texture == window));
        for resource in ["CGNG13Z", "CGNG16", "CGNG16Z", "CGNG17Z", "CGNG31"] {
            let id = ui
                .engine
                .story
                .nodes
                .iter()
                .find(|n| {
                    n.id.starts_with("chapter8.nagisa.")
                        && n.background == "BG018"
                        && n.portraits.iter().any(|p| p == resource)
                })
                .unwrap()
                .id
                .clone();
            ui.perform(Action::Jump(id));
            let variant = clannad_remake::assets::art(&format!("{resource}_WINDOW_RIGHT")).unwrap();
            assert!(
                ui.frame()
                    .quads
                    .iter()
                    .any(|q| q.texture == variant.texture),
                "{resource}"
            );
        }
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn key_credit_uses_logo_with_source_timing_and_undistorted_proportions() {
        let (mut ui, path) = temporary_ui("key-logo");
        ui.perform(Action::Jump("hill.sigh".into()));
        let started_ms = ui
            .director
            .state
            .psc
            .iter()
            .find(|psc| psc.index == 6)
            .unwrap()
            .started_ms;

        // Sample the renderer at the original GAN's hidden, fading, held,
        // fading-out and finished phases without advancing the story.
        for elapsed in [500, 1250, 2500, 5250, 6000] {
            ui.director.now_ms = started_ms + elapsed;
            let mut frame = Frame::default();
            ui.draw_direction_layers(&mut frame, &ui.director.state, ui.director.now_ms, 1.);
            assert!(
                frame
                    .text
                    .iter()
                    .all(|text| text.value != "presented by Key")
            );
            let logo = frame
                .quads
                .iter()
                .find(|quad| quad.texture == crate::render::KEY_PRESENTED_TEXTURE);
            let source = ui.animations.sample("spsckey10", 0, elapsed).unwrap();
            if source.pattern < 0 || source.tr_byte == 0 {
                assert!(logo.is_none(), "logo should be hidden at {elapsed}ms");
            } else {
                let logo = logo.expect("visible GAN frame must render the logo image");
                assert_eq!(logo.rect, [395., 264.375, 480., 141.]);
                assert_eq!(logo.tint[3], source.tr_byte as f32 / 255.);
                assert!(!logo.additive);
            }
        }
        if path.exists() {
            std::fs::remove_dir_all(path).unwrap();
        }
    }
    #[test]
    fn legacy_save_history_is_rebuilt_before_saving_again() {
        let (mut ui, path) = temporary_ui("legacy");
        for _ in 0..5 {
            ui.engine.advance();
        }
        persistence::write_snapshot(&ui.slot(1), &ui.engine.snapshot()).unwrap();
        ui.load(1);
        assert_eq!(ui.direction_history.len(), 5);
        ui.reveal_all = true;
        ui.perform(Action::Advance);
        let id = ui.engine.node().id.clone();
        ui.save(2);
        ui.perform(Action::Jump("hill.question".into()));
        ui.load(2);
        assert_eq!(ui.engine.node().id, id);
        assert_eq!(
            ui.direction_history.len(),
            ui.engine.snapshot().history.len()
        );
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn next_two_shots_continue_from_d_and_restore_mid_uphill_transition() {
        use clannad_remake::direction::Gate;
        fn finish_transition(ui: &mut Ui) {
            while let Gate::Time { until_ms, .. } = ui.director.gate {
                let cues = ui.director.tick(until_ms - ui.director.now_ms);
                ui.apply_cues(cues);
            }
        }
        let (mut ui, path) = temporary_ui("two-more-shots");
        ui.perform(Action::Jump("hill.00640".into()));
        ui.perform(Action::Advance);
        assert_eq!(ui.view, View::Play);
        assert_eq!(
            ui.director.state.transition.as_ref().unwrap().duration_ms,
            500
        );
        finish_transition(&mut ui);
        assert_eq!(ui.engine.node().id, "hill.breeze");
        assert_eq!(ui.director.state.resource, "FGNG01E");
        assert_eq!(ui.engine.node().scene, Scene::NagisaE);
        for _ in 0..2 {
            ui.reveal_all = true;
            ui.perform(Action::Advance);
        }
        assert_eq!(ui.engine.node().id, "hill.00670");
        ui.reveal_all = true;
        ui.perform(Action::Advance);
        let transition = ui.director.state.transition.as_ref().unwrap();
        assert_eq!(
            (
                transition.from.as_str(),
                transition.to.as_str(),
                transition.duration_ms
            ),
            ("FGNG01E", "BG011", 2000)
        );
        let cues = ui.director.tick(900);
        ui.apply_cues(cues);
        let mid = ui.director.snapshot();
        ui.save(1);
        finish_transition(&mut ui);
        assert_eq!(ui.engine.node().id, "hill.uphill");
        assert_eq!(ui.engine.node().scene, Scene::Uphill);
        assert!(ui.engine.node().voice.is_none());
        assert_eq!(ui.director.state.music.resource.as_deref(), Some("BGM02A"));
        ui.load(1);
        assert_eq!(ui.director.snapshot(), mid);
        finish_transition(&mut ui);
        assert_eq!(ui.engine.node().id, "hill.uphill");
        ui.perform(Action::Rollback);
        assert_eq!(ui.engine.node().id, "hill.00670");
        assert_eq!(ui.director.state.resource, "FGNG01E");
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn ending_save_and_back_return_to_title_and_pause_keeps_the_clock() {
        let (mut ui, path) = temporary_ui("end");
        let final_node = "misae.10014620".to_owned();
        ui.perform(Action::Jump(final_node));
        ui.perform(Action::Advance);
        let cues = ui.director.tick(10000);
        ui.apply_cues(cues);
        // Inspection does not autosave; a deliberate save can retain its exact end state.
        ui.save(0);
        assert_eq!(ui.view, View::Title);
        ui.perform(Action::Back);
        assert_eq!(ui.view, View::Title);
        ui.load(0);
        assert_eq!(ui.view, View::Title);
        ui.perform(Action::Jump("hill.sigh".into()));
        let before = ui.director.snapshot();
        ui.perform(Action::Open(View::Settings));
        ui.last_tick = Instant::now() - Duration::from_secs(2);
        ui.update();
        assert_eq!(before, ui.director.snapshot());
        ui.perform(Action::Back);
        assert_eq!(before, ui.director.snapshot());
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn source_title_cards_fade_out_before_the_next_scene() {
        let (mut ui, _) = temporary_ui("cards");
        ui.perform(Action::Jump("hill.uphill".into()));
        ui.perform(Action::Advance);
        let cues = ui.director.tick(3300);
        ui.apply_cues(cues);
        assert_eq!(ui.director.state.portraits, ["FGMS32"]);
        let frame = ui.frame();
        assert_eq!(
            frame
                .text
                .iter()
                .find(|t| t.id == "card.FGMS32")
                .unwrap()
                .color[3],
            255
        );
        let cues = ui.director.tick(3500);
        ui.apply_cues(cues);
        let frame = ui.frame();
        let card = frame.text.iter().find(|t| t.id == "card.FGMS32").unwrap();
        assert_eq!(card.value, "我们开始一起攀登。");
        assert!((120..=135).contains(&card.color[3]));
    }
}

#[cfg(test)]
mod may18_card_tests {
    use super::*;
    #[test]
    fn may18_localized_thank_you_card_is_centered_and_bilingual() {
        for mode in TextMode::ALL {
            let mut frame=Frame {text_mode:mode,..Frame::default()};
            draw_stage(&mut frame,"SIRO",&["FGMS23".to_string()],1.);
            let cards:Vec<_>=frame.text.iter().filter(|t|t.id.starts_with("card.FGMS23.")).collect();
            assert_eq!(cards.len(),if mode.bilingual(){2}else{1});
            assert!(cards.iter().all(|t|t.style.centered && t.color[3]==255));
            assert!(cards.iter().any(|t|t.value=="…ありがとうございました。") == (mode.bilingual()||mode==TextMode::Japanese));
            assert!(cards.iter().any(|t|t.value=="…谢谢你。") == (mode.bilingual()||mode==TextMode::Chinese));
            if mode.bilingual(){assert_eq!(cards[0].font,FontTarget::Game);assert_eq!(cards[1].font,FontTarget::Japanese);}
        }
    }
}

#[cfg(test)]
mod school_route_ui_tests {
    use super::*;
    use clannad_remake::direction::Gate;
    #[test]
    fn school_routes_completed_endings_return_to_title_after_playback() {
        let path=std::env::temp_dir().join(format!("clannad-school-end-{}",std::process::id()));
        let mut ui=Ui::new(path.clone()).unwrap();
        for id in ["misae.10027710", "kappei.11032260", "yukimura-ending.09002590", "nagisa-departure.18110330"] {
            ui.perform(Action::Jump(id.into()));
            for _ in 0..2500 {
                let cues=match ui.director.gate {
                    Gate::Finished=>break,
                    Gate::Message=>ui.director.advance(),
                    Gate::Time{until_ms,..}=>ui.director.tick(until_ms.saturating_sub(ui.director.now_ms)),
                    Gate::Ready=>ui.director.tick(0),
                    Gate::Choice=>panic!("Unexpected ending choice"),
                };ui.apply_cues(cues);
            }
            assert_eq!(ui.view, View::Title, "{id}");
            assert!(ui.navigation.is_empty());
            assert!(!ui.frame().text.iter().any(|text| text.id == "end_note"));
        }
        if path.exists() { std::fs::remove_dir_all(path).unwrap(); }
    }
    #[test]
    fn school_routes_native_cards_follow_language_font_and_fade_settings() {
        for resource in ["FGMS01","FGMS16","KAPPEI_THANKS","KAPPEI_REUNION"] {
            for mode in TextMode::ALL {
                let mut f=Frame{text_mode:mode,..Default::default()};
                draw_native_caption(&mut f,resource,0.5,360.);
                assert_eq!(f.text.len(),if mode.bilingual(){2}else{1});
                assert!(f.text.iter().all(|t|t.style.centered && t.color[3]==127));
                if mode.bilingual(){assert_eq!(f.text[0].font,FontTarget::Game);assert_eq!(f.text[1].font,FontTarget::Japanese);}
                else {assert_eq!(f.text[0].font,mode.primary());}
            }
        }
    }
    #[test]
    fn school_routes_dark_filter_changes_stage_colors_and_preserves_ui() {
        let mut f=Frame::default();f.rect([1.,2.,3.,4.],[1.,1.,1.,1.]);let ui=f.quads[0].clone();
        let animations=AnimationBank::embedded().unwrap();
        stage::draw(&mut f,"BG054",&["CGKP10B".into()],1.,stage::Effects{composition:None,filter:"dark:96",tone:0,motion:None,change:None,now:0,animations:&animations,botan:None});
        assert_eq!(f.quads[0].tint,ui.tint);assert_eq!(f.quads[0].bottom_tint,ui.bottom_tint);
        for q in &f.quads[1..] {for i in 0..3 {assert!((q.tint[i]-159./255.).abs()<0.001);assert!((q.bottom_tint[i]-159./255.).abs()<0.001);}}
    }
}
