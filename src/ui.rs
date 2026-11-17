use crate::{
    audio::Audio,
    fonts::{DEFAULT_FAMILY, FontColor, FontPreferences, FontTarget, TextMode},
    render::{Frame, Rect},
    settings::{ReadProgress, Settings},
};
use clannad_remake::{
    direction::{AnimationBank, Cue, Director, PlaybackSnapshot},
    persistence,
    story::{Engine, OPENING_SHOTS, Scene},
};
use std::{path::PathBuf, time::Instant};
mod calendar;
mod choices;
mod continuation;
mod diagnostics;
mod fonts;
mod menu;
mod preferences;
mod settings;
mod settings_design;
mod settings_input;
mod stage;
mod text;
mod title;
mod toast;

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
    QuitConfirm,
    Continue,
}
#[derive(Clone, Debug)]
pub enum Action {
    Start(bool),
    Jump(String),
    Calendar(String),
    Continue,
    Advance,
    Rollback,
    Open(View),
    Back,
    Save(usize),
    Load(usize),
    Auto,
    Replay,
    SelectFont(FontTarget, String),
    FontDropdown(FontTarget),
    FontDropdownScroll(i32),
    CloseFontDropdown,
    ResetFonts,
    FontStyle(FontTarget, bool),
    TextMode(TextMode),
    FontEditTarget(FontTarget),
    FontShadow(FontTarget),
    OpenFontColor(FontColor),
    CloseFontColor,
    FontColorPreset([u8; 3]),
    Ignore,
    SettingsTab(usize),
    Setting(settings::SettingChange),
    SelectVoice(usize),
    ScrollVoice(f32),
    SettingsShortcut(usize),
    ReturnFromSettings,
    VoicePreview(usize),
    ResetSettings,
    RequestReset(settings_input::ResetScope),
    CancelReset,
    ConfirmReset,
    Slider(settings_input::SliderTarget),
    AudioPreview(usize),
    ReplayPreview,
    Skip,
    Scroll(i32),
    Choice(usize),
    Quit,
    Fullscreen,
    SkipTitle,
    TitleSelect(usize),
    ReviewGroup(usize),
    ReviewPage(i32),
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
    history_offset: usize,
    save_dir: PathBuf,
    toast: Option<(String, Instant)>,
    pub director: Director,
    animations: AnimationBank,
    last_tick: Instant,
    direction_history: Vec<PlaybackSnapshot>,
    departure: Option<PlaybackSnapshot>,
    submillis_us: u64,
    diagnostics: diagnostics::Logger,
    title: title::TitleState,
    menu: menu::MenuState,
    choices: choices::ChoiceState,
    navigation: Vec<View>,
    review_mode: bool,
    review_group: usize,
    review_page: usize,
    font_preferences: FontPreferences,
    font_preferences_path: PathBuf,
    available_fonts: Vec<String>,
    font_dropdown: Option<FontTarget>,
    font_dropdown_offset: usize,
    font_dropdown_focus: usize,
    font_edit_target: FontTarget,
    font_color_picker: Option<FontColor>,
    font_color_hover: [f32; 3],
    pub settings: Settings,
    settings_path: PathBuf,
    settings_tab: usize,
    settings_design: settings_design::State,
    settings_preview_started: Instant,
    panel: settings_input::PanelState,
    read_progress: ReadProgress,
    read_progress_path: PathBuf,
    pub skipping: bool,
    skip_held: bool,
    skip_blocked: bool,
    read_dirty: bool,
}
impl Ui {
    pub fn new(save_dir: PathBuf) -> anyhow::Result<Self> {
        let mut engine = Engine::parse(include_str!("../assets/story/opening.json"))?;
        engine.attach_japanese(include_str!("../assets/story/japanese.json"))?;
        for node in &engine.story.nodes {
            if let Some(id) = &node.voice {
                anyhow::ensure!(
                    crate::audio::voice_bytes(id).is_some(),
                    "Missing retained audio: {id}"
                );
            }
        }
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
        Ok(Self {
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
            history_offset: 0,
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
            menu: menu::MenuState::default(),
            choices: choices::ChoiceState::default(),
            navigation: Vec::new(),
            review_mode: false,
            review_group: 0,
            review_page: 0,
            font_preferences,
            font_preferences_path,
            available_fonts: vec![DEFAULT_FAMILY.into()],
            font_dropdown: None,
            font_dropdown_offset: 0,
            font_dropdown_focus: 0,
            font_edit_target: FontTarget::Game,
            font_color_picker: None,
            font_color_hover: [0.; 3],
            settings,
            settings_path,
            settings_tab: 0,
            settings_design: settings_design::State::default(),
            settings_preview_started: Instant::now(),
            panel: settings_input::PanelState::default(),
            read_progress,
            read_progress_path,
            skipping: false,
            skip_held: false,
            skip_blocked: false,
            read_dirty: false,
        })
    }
    fn notify(&mut self, text: impl Into<String>) {
        self.toast = Some((text.into(), Instant::now()));
    }
    pub fn start_audio(&mut self) {
        self.audio = Audio::new();
        self.audio.apply_settings(&self.settings.audio);
        if self.view == View::Play {
            self.sync_audio(true);
        } else {
            self.audio.set_theme("title");
        }
        self.last_tick = Instant::now();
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
            self.audio.restore_music(
                music_theme(resource),
                self.director
                    .now_ms
                    .saturating_sub(self.director.state.music.started_ms),
            );
        } else {
            self.audio.stop_music();
        }
        self.audio
            .set_music_gain(self.director.state.music.gain(self.director.now_ms));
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
        let mut message_changed = false;
        for cue in cues {
            match cue {
                Cue::Message(id) => {
                    let entry = self.director.take_message_snapshot(&id);
                    if self.engine.node().id != id {
                        if let Some(saved) = self.departure.take() {
                            self.direction_history.push(saved);
                        }
                        self.engine.visit(&id).expect("validated direction message");
                        // Engine keeps the newest 1,000 messages. Evict matching
                        // stage snapshots with the same boundary, so a long day
                        // remains loadable and rollback stays aligned.
                        let excess = self
                            .direction_history
                            .len()
                            .saturating_sub(self.engine.history_nodes().count());
                        self.direction_history.drain(..excess);
                    }
                    self.departure = entry;
                    message_changed = true;
                }
                Cue::Music(resource) => self.audio.restore_music(music_theme(&resource), 0),
                Cue::Voice(id) => self.audio.play_voice(Some(&id)),
                Cue::Sound { resource, channel } => self.audio.play_effect(&resource, channel),
                Cue::End => {
                    self.view = View::End;
                    self.audio.play_voice(None);
                    self.audio.stop_ambient();
                    self.autosave();
                }
            }
        }
        if message_changed {
            self.line_changed();
        }
        self.audio
            .set_music_gain(self.director.state.music.gain(self.director.now_ms));
        self.sync_ambience();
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
    pub fn save(&mut self, slot: usize) {
        if self.director.gate == clannad_remake::direction::Gate::Ready {
            self.notify("开始阅读后再保存");
            return;
        }
        let mut snapshot = self.engine.snapshot();
        snapshot.review = self.review_mode;
        snapshot.direction = Some(self.director.snapshot());
        snapshot.direction_history = self.direction_history.clone();
        snapshot.direction_pending = self.departure.clone();
        match persistence::write_snapshot(&self.slot(slot), &snapshot) {
            Ok(()) => self.notify(if slot == 0 {
                "快速存档已保存"
            } else {
                "存档已保存"
            }),
            Err(error) => self.notify(format!("保存失败：{error}")),
        }
    }
    pub fn load(&mut self, slot: usize) {
        let restored = (|| -> anyhow::Result<_> {
            let mut saved = persistence::read_snapshot(&self.slot(slot))?;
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
            let pending = saved.direction_pending.clone();
            if let Some(pending) = &pending {
                self.director.validate_snapshot(pending, &saved.node_id)?;
            }
            if history.len() < saved.history.len() {
                let mut replay = self.director.clone();
                history.clear();
                for id in &saved.history {
                    replay.seek(id)?;
                    history.push(replay.snapshot());
                }
            }
            self.engine.restore(saved)?;
            if let Some(direction) = direction {
                self.director.restore(direction, &self.engine.node().id)?;
            } else {
                self.director.seek(&self.engine.node().id)?;
            }
            self.direction_history = history;
            self.departure = pending;
            Ok(review)
        })();
        match restored {
            Ok(review) => {
                self.stop_skipping();
                self.review_mode = review;
                self.navigation.clear();
                self.view = if self.director.gate == clannad_remake::direction::Gate::Finished {
                    View::End
                } else {
                    View::Play
                };
                self.line_changed();
                self.sync_audio(true);
                self.audio.resume();
                self.last_tick = Instant::now();
                self.notify("已回到存档位置");
            }
            Err(error) => self.notify(format!("读取失败：{error}")),
        }
    }
    pub fn perform(&mut self, action: Action) -> Signal {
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
            self.menu_view_changed();
        }
        signal
    }
    fn perform_inner(&mut self, action: Action) -> Signal {
        match action {
            Action::Start(preview) => {
                self.stop_skipping();
                self.review_mode = preview;
                self.navigation.clear();
                self.engine.restart(preview);
                self.view = View::Play;
                self.direction_history.clear();
                self.departure = None;
                self.last_tick = Instant::now();
                self.reveal_all = false;
                self.audio.resume();
                self.audio.play_voice(None);
                self.audio.stop_music();
                if preview {
                    self.director
                        .seek(&self.engine.node().id)
                        .expect("preview direction");
                    self.line_changed();
                    self.sync_audio(true);
                } else {
                    let cues = self.director.reset();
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
                    self.departure = None;
                    self.line_changed();
                    self.sync_audio(true);
                    self.last_tick = Instant::now();
                    self.audio.resume();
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
                    self.audio.resume();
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
                    self.departure = None;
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
                    self.audio.pause();
                }
                if view == View::Title {
                    self.autosave();
                    self.audio.stop_ambient();
                    self.navigation.clear();
                    self.audio.set_music_gain(1.);
                    self.audio.set_theme("title");
                    self.audio.play_voice(None);
                    self.audio.resume();
                    self.title.finish();
                }
                if matches!(self.view, View::Title | View::Play | View::End) {
                    self.previous = self.view;
                }
                if view != View::Title {
                    self.navigation.push(self.view);
                }
                self.view = view;
                if view == View::Fonts {
                    self.show_selected_fonts();
                }
                self.history_offset = 0;
            }
            Action::Back => {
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
                    self.view = View::End;
                }
                if !matches!(self.view, View::Settings | View::Fonts)
                    && (self.view == View::Play
                        || self.previous == View::Title
                        || matches!(self.view, View::Title | View::End))
                {
                    self.audio.resume();
                } else {
                    self.audio.pause();
                }
            }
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
                self.settings_design.tick(0, false);
                self.toggle_font_dropdown(target);
            }
            Action::FontDropdownScroll(delta) => self.scroll_font_dropdown(delta),
            Action::CloseFontDropdown => self.font_dropdown = None,
            Action::ResetFonts => {
                self.reveal_all |= self.complete();
                self.settings.text_mode = TextMode::Chinese;
                self.font_preferences = FontPreferences::default();
                self.font_dropdown = None;
                self.font_color_picker = None;
                self.save_font_preferences();
                self.save_settings();
            }
            Action::FontStyle(target, outline) => {
                self.font_preferences.toggle_style(target, outline);
                self.save_font_preferences();
            }
            Action::TextMode(mode) => {
                self.reveal_all |= self.complete();
                self.settings.text_mode = mode;
                self.history_offset = 0;
                self.save_settings();
            }
            Action::FontEditTarget(target) => {
                self.finish_slider();
                self.font_edit_target = target;
                self.font_dropdown = None;
                self.font_color_picker = None;
                self.panel.focus = None;
            }
            Action::FontShadow(target) => {
                self.font_preferences.toggle_shadow(target);
                self.save_font_preferences();
            }
            Action::OpenFontColor(kind) => {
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
            Action::SettingsTab(tab) => {
                self.finish_slider();
                if self.panel.focus.is_some() {
                    self.panel.focus = Some(Self::settings_tab_rect(tab.min(5)));
                }
                if self.settings_tab != tab.min(5) {
                    self.settings_design.page.begin();
                }
                self.settings_tab = tab.min(5);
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
            Action::SettingsShortcut(index) => self.settings_design.select_shortcut(index),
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
                self.finish_slider();
                self.audio.stop_preview();
                self.panel.reset = Some(scope);
                self.panel.focus = Some(settings_input::CANCEL_RECT);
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
                    self.audio.preview_mix(mode);
                } else {
                    self.notify("音频设备不可用，请检查系统声音输出");
                }
            }
            Action::ResetSettings => {
                self.reveal_all |= self.complete();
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
            Action::Scroll(delta) => {
                let max = self
                    .engine
                    .history_nodes()
                    .count()
                    .saturating_sub(self.history_page_size());
                self.history_offset =
                    (self.history_offset as i32 + delta).clamp(0, max as i32) as usize;
            }
            Action::Choice(i) => {
                if self.view == View::Play {
                    if let Ok(cues) = self.director.choose(i) {
                        if !self.director.state.effects.preserve_scene_voice {
                            self.audio.stop_voice_for_advance();
                        }
                        self.apply_cues(cues);
                    }
                }
            }
            Action::ReviewGroup(group) => {
                self.review_group = group.min(continuation::REVIEW_GROUP_LABELS.len() - 1);
                self.review_page = 0;
            }
            Action::ReviewPage(delta) => {
                let max = self.review_page_count().saturating_sub(1);
                self.review_page = (self.review_page as i32 + delta).clamp(0, max as i32) as usize;
            }
            Action::Quit => return Signal::Quit,
            Action::Fullscreen => return Signal::Fullscreen,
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
        if self.view == View::Play {
            self.perform(Action::Open(View::Pause));
        } else if self.view != View::Title {
            self.perform(Action::Back);
        }
    }
    pub fn update(&mut self) {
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
            self.audio.resume();
        }
        self.settings_design
            .tick(delta, !self.settings.no_window_animation);
        self.tick_font_color_hover(delta);
        self.audio.update_mix(delta);
        if self.view == View::Play && !closing {
            let cues = self.director.tick(delta);
            self.apply_cues(cues);
        }
        if self.view == View::Title {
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
        f.text(
            id,
            label,
            [rect[0] + 10., rect[1] + 2., rect[2] - 14., 29.],
            16.,
            if hover {
                [255, 255, 255, 255]
            } else {
                [190, 209, 236, 255]
            },
        );
        self.buttons.push(Button { rect, action });
    }

    fn draw_direction_layers(&self, f: &mut Frame, text_fade: f32) {
        let mut layers = Vec::new();
        for active in &self.director.state.psc {
            if let Some(definition) = self.director.psc_definition(active.index) {
                for layer in &definition.layers {
                    if layer.visible {
                        layers.push((active, definition, layer));
                    }
                }
            }
        }
        layers.sort_by_key(|(_, _, layer)| layer.object_offset);
        for (active, definition, layer) in layers {
            let elapsed = self.director.now_ms.saturating_sub(active.started_ms);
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
            if resource == "SPSCKEY00" {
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
                    resource_scene(&self.director.state.resource),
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
                    let text = if heading {
                        &credit.heading
                    } else {
                        &credit.names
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

    pub fn frame(&mut self) -> Frame {
        if self.menu.needs_sync(self.view) {
            self.menu_view_changed();
        }
        let mut f = Frame::with_fonts(self.font_preferences.clone());
        f.text_mode = self.settings.text_mode;
        self.buttons.clear();
        self.panel.sliders.clear();
        if self.title_background() {
            self.draw_title_background(&mut f);
        } else {
            let transition = self.director.state.transition.as_ref();
            if let Some(transition) = transition.filter(|t| t.progress(self.director.now_ms) < 1.) {
                let fade = transition.progress(self.director.now_ms);
                let card_text_start = f.text.len();
                stage::draw(
                    &mut f,
                    &transition.from,
                    &transition.from_portraits,
                    1.,
                    stage::Effects {
                        filter: &transition.from_filter,
                        tone: transition.from_tone,
                        motion: transition.from_motion.as_ref(),
                        change: None,
                        now: self.director.now_ms,
                        animations: &self.animations,
                        botan: None,
                    },
                );
                if let Some(calendar) = &transition.from_calendar {
                    calendar::draw(
                        &mut f,
                        calendar,
                        self.director.now_ms,
                        self.view == View::Play,
                    );
                }
                // Text is composited after quads; explicitly fade outgoing
                // source title cards rather than relying on the next background.
                for text in &mut f.text[card_text_start..] {
                    text.color[3] = (text.color[3] as f32 * (1. - fade)) as u8;
                }
                self.draw_direction_layers(&mut f, 1. - fade);
                stage::draw(
                    &mut f,
                    &transition.to,
                    &transition.to_portraits,
                    fade,
                    stage::Effects {
                        filter: &transition.to_filter,
                        tone: transition.to_tone,
                        motion: None,
                        change: None,
                        now: self.director.now_ms,
                        animations: &self.animations,
                        botan: None,
                    },
                );
            } else {
                stage::draw(
                    &mut f,
                    &self.director.state.resource,
                    &self.director.state.portraits,
                    1.,
                    stage::Effects {
                        filter: &self.director.state.filter_mode,
                        tone: *self.director.state.flags.get("@キャラ色").unwrap_or(&0),
                        motion: self.director.state.portrait_motion.as_ref(),
                        change: self.director.state.portrait_change.as_ref(),
                        now: self.director.now_ms,
                        animations: &self.animations,
                        botan: self.director.state.effects.botan.as_ref(),
                    },
                );
                self.draw_direction_layers(&mut f, 1.);
                if let Some(calendar) = &self.director.state.calendar {
                    calendar::draw(
                        &mut f,
                        calendar,
                        self.director.now_ms,
                        self.view == View::Play,
                    );
                }
            }
        }
        if self.view != View::Title {
            stage::overlays(
                &mut f,
                &self.director.state.effects,
                self.director.now_ms,
                self.settings.text_mode.primary() == FontTarget::Japanese,
            );
            if let Some(skill) = &self.director.state.effects.skill_master {
                let t =
                    (self.director.now_ms.saturating_sub(skill.started_ms) as f32 / 1000.).min(1.);
                let y = 260. + 38. * (1. - t);
                f.rect([240., y, 800., 88.], [0.93, 0.96, 1., t * 0.93]);
                let blocks = text::language_blocks(
                    &skill.text,
                    &skill.japanese,
                    self.settings.text_mode,
                    [260., y + 12., 760., 72.],
                    28.,
                    2,
                );
                let start = f.text.len();
                text::draw_blocks(
                    &mut f,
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
                    let name_size = 25.;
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
                        [80., band_top - 42., name_width, 38.],
                        [0.04, 0.10, 0.21, self.settings.window_opacity],
                    );
                    f.rect([80., band_top - 42., 3., 38.], [0.70, 0.82, 0.97, 0.9]);
                    f.text(
                        "speaker",
                        speaker,
                        [92., band_top - 42., name_width - 23., 38.],
                        name_size,
                        [223, 235, 255, 255],
                    );
                    f.text.last_mut().unwrap().font = self.settings.text_mode.primary();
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
                        if self.skipping || self.skip_held {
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
                for (i, (id, label, action)) in labels.into_iter().enumerate() {
                    self.reading_button(
                        &mut f,
                        id,
                        label,
                        [432. + i as f32 * 96., 689., 94., 31.],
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
            } else if self.view != View::Play {
                self.menu_surface(&mut f, [70., 55., 1140., 610.]);
                let heading = match self.view {
                    View::Pause => "暂停片刻",
                    View::TitleConfirm => "返回标题",
                    View::Save => "保存故事",
                    View::Load => "回到故事里",
                    View::History => "沿途的话语",
                    View::Settings => "环境设置",
                    View::Fonts => "文本与字体",
                    View::Scenes => "开场场景",
                    View::End => "章节结束",
                    View::Credits => "制作人员",
                    View::QuitConfirm => "退出游戏",
                    View::Continue => "继续游戏",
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
                    View::Continue => self.draw_continuation(&mut f),
                    View::Credits => self.draw_title_credits(&mut f),
                    View::QuitConfirm => {
                        f.text(
                            "quit_question",
                            "确定退出游戏吗？",
                            [300., 280., 700., 70.],
                            32.,
                            INK,
                        );
                        self.button(
                            &mut f,
                            "quit_cancel",
                            "返回",
                            [300., 430., 280., 60.],
                            Action::Back,
                            true,
                            true,
                        );
                        self.button(
                            &mut f,
                            "quit_confirm",
                            "退出",
                            [700., 430., 280., 60.],
                            Action::Quit,
                            true,
                            true,
                        );
                    }
                    View::TitleConfirm => {
                        f.text(
                            "return_question",
                            "返回标题画面？",
                            [300., 260., 700., 70.],
                            32.,
                            INK,
                        );
                        f.text(
                            "return_note",
                            "当前阅读位置将自动保存。",
                            [300., 340., 700., 50.],
                            22.,
                            MUTED,
                        );
                        self.button(
                            &mut f,
                            "return_cancel",
                            "取消",
                            [300., 440., 260., 60.],
                            Action::Back,
                            true,
                            true,
                        );
                        self.button(
                            &mut f,
                            "return_confirm",
                            "返回标题",
                            [720., 440., 260., 60.],
                            Action::Open(View::Title),
                            true,
                            true,
                        );
                    }
                    View::Save | View::Load => {
                        for slot in 1..=6 {
                            let x = 110. + ((slot - 1) % 3) as f32 * 357.;
                            let y = 192. + ((slot - 1) / 3) as f32 * 196.;
                            let rect = [x, y, 335., 170.];
                            f.rect(rect, [0.50, 0.65, 0.75, 0.14]);
                            let snap = persistence::read_snapshot(&self.slot(slot)).ok();
                            let name = snap
                                .as_ref()
                                .map(|s| s.node_id.as_str())
                                .unwrap_or("空白存档");
                            let preview = snap
                                .as_ref()
                                .and_then(|s| {
                                    self.engine.story.nodes.iter().find(|n| n.id == s.node_id)
                                })
                                .map(|n| {
                                    let flags = snap
                                        .as_ref()
                                        .and_then(|s| s.direction.as_ref())
                                        .map(|s| &s.state.flags)
                                        .unwrap_or(&self.director.state.flags);
                                    text::resolve_names(
                                        text::source_text(n, self.settings.text_mode.primary()),
                                        self.settings.text_mode.primary() == FontTarget::Japanese,
                                        flags,
                                    )
                                })
                                .unwrap_or_else(|| "这段旅程，等待你留下记录。".to_owned());
                            f.text(
                                format!("slot_{slot}_name"),
                                if snap.is_some() {
                                    format!("存档 {slot}")
                                } else {
                                    format!("空白 {slot}")
                                },
                                [x + 20., y + 12., 295., 35.],
                                21.,
                                INK,
                            );
                            f.game_text(
                                format!("slot_{slot}_body"),
                                preview,
                                [x + 20., y + 55., 295., 80.],
                                18.,
                                MUTED,
                            );
                            let _ = name;
                            let action = if self.view == View::Save {
                                Action::Save(slot)
                            } else {
                                Action::Load(slot)
                            };
                            self.button(
                                &mut f,
                                &format!("slot_{slot}_action"),
                                if self.view == View::Save {
                                    "保存到这里"
                                } else {
                                    "读取"
                                },
                                [x + 17., y + 126., 290., 42.],
                                action,
                                self.view == View::Save || snap.is_some(),
                                false,
                            );
                        }
                        if self.view == View::Load {
                            self.button(
                                &mut f,
                                "quick_load",
                                "读取快速存档",
                                [110., 590., 335., 48.],
                                Action::Continue,
                                self.slot(0).is_file(),
                                false,
                            );
                        }
                    }
                    View::History => {
                        let history: Vec<_> = self
                            .engine
                            .history_nodes()
                            .rev()
                            .skip(self.history_offset)
                            .take(self.history_page_size())
                            .cloned()
                            .collect();
                        if history.is_empty() {
                            f.text(
                                "empty_history",
                                "故事开始后，对话会留在这里。",
                                [115., 210., 980., 60.],
                                25.,
                                MUTED,
                            );
                        }
                        for (i, node) in history.into_iter().rev().enumerate() {
                            let row_height = if self.settings.text_mode.bilingual() {
                                132.
                            } else {
                                81.
                            };
                            let y = 190. + i as f32 * row_height;
                            let name = self.dialogue_speaker(&node);
                            f.text(
                                format!("history_name{i}"),
                                if name.is_empty() {
                                    if self.settings.text_mode.primary() == FontTarget::Japanese {
                                        "地の文".into()
                                    } else {
                                        "旁白".into()
                                    }
                                } else {
                                    name
                                },
                                [115., y, 112., 72.],
                                18.,
                                ROSE,
                            );
                            f.text.last_mut().unwrap().font = self.settings.text_mode.primary();
                            let blocks = text::language_blocks(
                                &self.resolve_node_names(&node, &node.text, false),
                                &self.resolve_node_names(&node, node.japanese(), true),
                                self.settings.text_mode,
                                [235., y, 900., row_height - 4.],
                                20.,
                                1,
                            );
                            text::draw_blocks(
                                &mut f,
                                &format!("history_text{i}"),
                                &blocks,
                                None,
                                INK,
                            );
                        }
                        self.button(
                            &mut f,
                            "history_older",
                            "较早的话语",
                            [750., 610., 190., 42.],
                            Action::Scroll(self.history_page_size() as i32),
                            true,
                            false,
                        );
                        self.button(
                            &mut f,
                            "history_newer",
                            "较近的话语",
                            [965., 610., 190., 42.],
                            Action::Scroll(-(self.history_page_size() as i32)),
                            true,
                            false,
                        );
                    }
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
                            format!(
                                "已读完当前路线截至{}的制作内容。",
                                self.director
                                    .state
                                    .date
                                    .split('·')
                                    .next()
                                    .unwrap_or("4月26日")
                                    .trim()
                            ),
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
            let offset = phase.sin() * amplitude as f32;
            for q in &mut f.quads {
                q.rect[0] += offset;
            }
            for text in &mut f.text {
                text.rect[0] += offset;
            }
        }
        self.draw_settings_overlay(&mut f);
        self.menu_finish_frame(&mut f, menu_start);
        if let Some((message, started)) = &self.toast {
            // System feedback stays above all UI text and outside scene shake.
            toast::draw(&mut f, message, started.elapsed());
        }
        f
    }
}
fn draw_stage(f: &mut Frame, resource: &str, portraits: &[String], alpha: f32) {
    if resource == "AKA" {
        f.rect([0., 0., 1280., 720.], [1., 0., 0., alpha]);
    } else if let Some(art) = clannad_remake::assets::art(resource) {
        f.image([0., 0., 1280., 720.], art.texture, alpha);
    } else {
        draw_scene(f, resource_scene(resource), alpha);
    }
    for portrait in portraits {
        if let Some(art) = clannad_remake::assets::portrait_art(portrait, resource) {
            f.image(art.sprite_rect, art.texture, alpha);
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
                    1,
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
        _ => clannad_remake::assets::MUSIC_ASSETS
            .iter()
            .find(|(id, _)| *id == resource)
            .map(|(id, _)| *id)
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
            ui.draw_direction_layers(&mut frame, 1.);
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
    fn end_save_and_back_keep_the_end_view_and_pause_keeps_the_clock() {
        let (mut ui, path) = temporary_ui("end");
        let final_node = "misae.10014760".to_owned();
        ui.perform(Action::Jump(final_node));
        ui.perform(Action::Advance);
        let cues = ui.director.tick(10000);
        ui.apply_cues(cues);
        // Inspection does not autosave; a deliberate save can retain its exact end state.
        ui.save(0);
        assert_eq!(ui.view, View::End);
        ui.perform(Action::Back);
        assert_eq!(ui.view, View::End);
        ui.load(0);
        assert_eq!(ui.view, View::End);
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
