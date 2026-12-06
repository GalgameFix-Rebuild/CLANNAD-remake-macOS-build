//! Title menu adapted from _system_title.ss to 16:9.
use super::settings_design::color;
use super::*;
use crate::title_lettering::{SIZE, Word};
use clannad_remake::direction::MusicState;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;
use winit::keyboard::{Key, NamedKey};

// _system_title.ss #Pre_Menu. Menu items appear together after the logo.
#[derive(Clone, Copy)]
struct TitleIntro {
    hold: u64,
    fade: u64,
    pause: u64,
    logo: u64,
    from_black: bool,
    warm: bool,
}

impl TitleIntro {
    const STARTUP: Self = Self { hold: 1200, fade: 1500, pause: 0, logo: 1000, from_black: false, warm: false };

    fn from_ending(flags: &HashMap<String, i32>) -> Self {
        // Shared staff rolls return directly with the slow, warm preset (seen9999).
        let (hold, fade, pause, logo) = match flags.get("@タイトル＿速さ") {
            Some(2) => (2200, 4000, 2000, 1500),
            Some(0) => (1200, 1500, 0, 1000),
            _ => (1800, 2400, 0, 1500),
        };
        let fade_mode = flags.get("@タイトル＿フェード").copied().unwrap_or(2);
        Self { hold, fade, pause,
            logo: if flags.get("@タイトル＿順序") == Some(&0) { 0 } else { logo },
            from_black: fade_mode == 0, warm: fade_mode == 2,
        }
    }

    fn menu_start(self) -> u64 { self.hold + self.fade + self.pause + self.logo }
    fn duration(self) -> u64 { self.menu_start() + 1500 }
}
const TITLE_AXIS: f32 = 1000.;
const MENU_Y: f32 = 293.76;
const MENU_STEP: f32 = 52.;
const MENU_WIDTH: f32 = 403.2;
const MENU_HEIGHT: f32 = 46.85;
const LIFT_MS: f32 = 260.;
const TRAVEL_MS_PER_EM: f32 = 56.;
const LIFT_SCALE: f32 = 1.22;
const LIFT_Y: f32 = -0.2 * SIZE;

// Centers in the original 1280 × 960 grove, in collection order. Each atlas cell
// contains only the light so the repainted grass remains visible through its halo.
const ORB_CENTERS: [(u16, u16); 13] = [
    (274, 759),
    (367, 776),
    (261, 836),
    (227, 651),
    (367, 847),
    (448, 902),
    (162, 740),
    (411, 719),
    (430, 785),
    (311, 659),
    (250, 899),
    (165, 647),
    (361, 687),
];
const SIGNAL_FADE_MS: u64 = 4000;
static TITLE_SIGNAL: LazyLock<HashMap<usize, MusicState>> = LazyLock::new(|| {
    HashMap::from([(
        1,
        MusicState {
            resource: Some("TSIGNAL".into()),
            fade_to: 1.,
            fade_duration_ms: SIGNAL_FADE_MS,
            ..MusicState::default()
        },
    )])
});

// STT_LUM00.gan holds the peak between its two ramps, then rests before repeating.
fn full_orb_pulse(ms: u64) -> f32 {
    match ms % 3780 {
        t @ 200..1160 => (t - 200) as f32 / 960.,
        1160..1320 => 1.,
        t @ 1320..2280 => (2280 - t) as f32 / 960.,
        _ => 0.,
    }
}

#[derive(Default, Clone, Copy)]
struct LetterMotion {
    phase: f32,
    tilt: f32,
}

#[derive(Default)]
struct WordMotion {
    hover_ms: u64,
    idle_ms: u64,
    letters: Vec<LetterMotion>,
    underline: f32,
    halo: f32,
}

impl WordMotion {
    fn tick(&mut self, word: Word, delta: u64, focused: bool, animated: bool) {
        let before = self.hover_ms as f32;
        self.hover_ms = if focused {
            self.hover_ms.saturating_add(delta)
        } else {
            0
        };
        if !focused {
            self.idle_ms = self.idle_ms.saturating_add(delta);
            if self.letters.is_empty() {
                return;
            }
        }
        let layout = word.layout();
        self.letters
            .resize(layout.letters.len(), LetterMotion::default());
        let dt = delta as f32;
        // Count only the part of this frame after the wave reaches a given position.
        let since = |delay: f32| (self.hover_ms as f32 - delay).max(0.) - (before - delay).max(0.);
        let target = if focused { 1. } else { 0. };
        self.underline = if !animated {
            target
        } else if focused {
            (self.underline + dt / 360.).min(1.)
        } else {
            (self.underline - dt / 180.).max(0.)
        };
        for (motion, letter) in self.letters.iter_mut().zip(&layout.letters) {
            if !animated {
                motion.phase = target;
                motion.tilt = 0.;
            } else if focused {
                let advance = since(letter.start / SIZE * TRAVEL_MS_PER_EM) / LIFT_MS;
                motion.phase = (motion.phase + advance).min(1.);
                let slope = if motion.phase == 1. {
                    0.
                } else {
                    (PI * motion.phase).sin()
                };
                motion.tilt += (slope - motion.tilt).clamp(-PI * advance, PI * advance);
            } else {
                motion.phase = (motion.phase - dt / 180.).max(0.);
                motion.tilt = (motion.tilt - dt / 180.).max(0.);
            }
        }
        let end = layout
            .letters
            .last()
            .map_or(0., |l| l.start / SIZE * TRAVEL_MS_PER_EM)
            + LIFT_MS;
        self.halo = if !animated {
            target
        } else if focused {
            (self.halo + since(end) / 420.).min(1.)
        } else {
            (self.halo - dt / 180.).max(0.)
        };
    }
}

#[derive(Default)]
pub(super) struct TitleState {
    pub elapsed_ms: u64,
    ending_intro: Option<TitleIntro>,
    orb_elapsed_ms: u64,
    pub selection: usize,
    pub pending: Option<(usize, u64)>,
    has_focus: bool,
    motion: [WordMotion; MENU_ITEMS.len()],
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ui(label: &str) -> (Ui, PathBuf) {
        let path =
            std::env::temp_dir().join(format!("clannad-title-{label}-{}", std::process::id()));
        (Ui::new(path.clone()).unwrap(), path)
    }
    #[test]
    fn space_and_h_toggle_dialogue_without_revealing_or_advancing() {
        let (mut ui, path) = super::super::tests::temporary_ui("space-hide");
        ui.perform(Action::Jump("hill.question".into()));
        ui.director.tick(500); // Let the dialogue window finish opening.
        ui.reveal_all = false;
        let before = ui.director.snapshot();
        let node = ui.engine.node().id.clone();
        for (key, hidden) in [
            (Key::Named(NamedKey::Space), true),
            (Key::Character("H".into()), false),
            (Key::Character("h".into()), true),
            (Key::Named(NamedKey::Space), false),
        ] {
            assert!(ui.menu_key(&key).is_some());
            assert_eq!(ui.hidden, hidden);
            assert_eq!(ui.director.snapshot(), before);
            assert_eq!(ui.engine.node().id, node);
            assert!(!ui.reveal_all);
            assert_eq!(
                ui.frame().text.iter().any(|t| t.id.starts_with("dialogue")),
                !hidden
            );
        }
        ui.perform(Action::Open(View::Pause));
        ui.menu_key(&Key::Named(NamedKey::Space));
        assert_eq!(ui.view, View::Play);
        assert!(!ui.hidden);
        std::fs::remove_dir_all(path).ok();
    }
    #[test]
    fn true_ending_title_uses_ushio_grove_after_viewing_the_ending() {
        let (mut ui, _) = ui("ushio-grove");
        ui.story_progress.flags.insert("@光".into(), 13);
        for (rescued, seen, original, count) in [
            (0, 0, "STT_BG00", 13), (1, 0, "STT_BG00", 0), (1, 1, "STT_BG10", 0),
        ] {
            ui.story_progress.flags.insert("@渚は助けた".into(), rescued);
            ui.story_progress.flags.insert("@トゥルーエンドを見た".into(), seen);
            let mut frame = Frame::default();
            ui.draw_title_background(&mut frame);
            assert_eq!(ui.title_art().resource, original);
            assert_eq!(frame.quads[0].texture, ui.title_art().texture);
            assert_eq!(frame.quads.len(), 1 + count);
        }
    }

    #[test]
    fn ending_intro_uses_authored_white_black_and_skip_timing() {
        let (mut ui, _) = ui("ending-intro-timing");
        let flags = [
            ("@タイトル＿速さ".into(), 2),
            ("@タイトル＿順序".into(), 1),
            ("@タイトル＿フェード".into(), 2),
        ].into();
        let intro = TitleIntro::from_ending(&flags);
        assert_eq!((intro.menu_start(), intro.duration()), (9700, 11200));
        ui.title.ending_intro = Some(intro);
        ui.tick_title(4200);
        let frame = ui.frame();
        assert!(frame.quads.iter().any(|q| q.rect == [0., 0., 1280., 720.] && q.tint == [1., 1., 1., 0.5]));
        assert!(frame.quads.iter().any(|q| q.texture == crate::render::TITLE_WORDMARK_TEXTURE && q.tint[3] == 0.));
        assert!(ui.buttons.is_empty());
        ui.tick_title(4750);
        let frame = ui.frame();
        assert!(frame.quads.iter().any(|q| q.texture == crate::render::TITLE_WORDMARK_TEXTURE && q.tint[3] == 0.5));
        assert!(ui.buttons.is_empty());
        ui.tick_title(2250);
        ui.frame();
        assert!(ui.title.ready() && ui.title.ending_intro.is_none());
        assert_eq!(ui.buttons.len(), MENU_ITEMS.len());

        let black = TitleIntro::from_ending(&[
            ("@タイトル＿速さ".into(), 0),
            ("@タイトル＿順序".into(), 0),
            ("@タイトル＿フェード".into(), 0),
        ].into());
        ui.title = TitleState { ending_intro: Some(black), ..Default::default() };
        assert!(ui.frame().quads.iter().any(|q| q.rect == [0., 0., 1280., 720.] && q.tint == [0., 0., 0., 1.]));
        ui.perform(Action::Advance);
        ui.tick_title(0);
        assert!(ui.title.ready() && ui.title.pending.is_none());
        assert_eq!(ui.view, View::Title);
    }

    #[test]
    fn intro_skip_never_starts_story_and_selection_waits_for_departure() {
        let (mut ui, _) = ui("intro");
        let before = ui.director.snapshot();
        ui.frame();
        assert!(ui.buttons.is_empty());
        ui.perform(Action::Advance);
        assert_eq!(ui.view, View::Title);
        assert!(ui.title.ready());
        assert_eq!(ui.director.snapshot(), before);
        ui.frame();
        assert_eq!(ui.buttons.len(), 6);
        ui.perform(Action::Advance);
        assert_eq!(ui.view, View::Title);
        assert!(ui.title.pending.is_some());
        ui.perform(Action::TitleSelect(4)); // Repeated input cannot replace a queued action.
        ui.tick_title(999);
        assert_eq!(ui.view, View::Title);
        ui.tick_title(1);
        assert_eq!(ui.view, View::Play);
    }
    #[test]
    fn keyboard_routes_initial_menu_and_return_preserves_story_clock() {
        for (index, view) in [
            (1, View::Load),
            (3, View::Settings),
            (4, View::Extras),
            (5, View::QuitConfirm),
        ] {
            let (mut ui, _) = ui(&format!("route-{index}"));
            let before = ui.director.snapshot();
            for _ in 0..=index {
                ui.menu_key(&Key::Named(NamedKey::ArrowDown));
            }
            ui.menu_key(&Key::Named(NamedKey::Enter));
            ui.tick_title(1000);
            assert_eq!(ui.view, view);
            assert!(ui.title_background());
            assert_eq!(ui.director.snapshot(), before);
            if view == View::Extras {
                ui.tick_collection(600);
                assert!(ui.frame().text.iter().any(|t| t.value == "音乐鉴赏"));
                ui.menu_key(&Key::Named(NamedKey::ArrowUp));
                ui.menu_key(&Key::Named(NamedKey::Enter));
                assert_eq!(ui.view, View::Achievements);
                assert!(ui.frame().text.iter().any(|t| t.value == "本地成就"));
                ui.escape();
                assert_eq!(ui.view, View::Extras);
                ui.menu_key(&Key::Named(NamedKey::ArrowUp));
                ui.menu_key(&Key::Named(NamedKey::Enter));
                assert_eq!(ui.view, View::Credits);
                let credits = ui.frame();
                let credit = |name: &str| credits.text.iter().find(|t| t.value == name).unwrap();
                assert!(credit("Murongxin").size > credit("sanpaji").size);
                ui.escape();
                assert_eq!(ui.view, View::Extras);
                ui.menu_key(&Key::Named(NamedKey::ArrowDown));
                ui.menu_key(&Key::Named(NamedKey::ArrowDown));
                ui.menu_key(&Key::Named(NamedKey::Enter));
                assert_eq!(ui.view, View::MusicRoom);
                assert!(ui.frame().text.iter().any(|t| t.value == "音乐鉴赏室"));
                ui.escape();
                assert_eq!(ui.view, View::Extras);
                ui.menu_key(&Key::Named(NamedKey::ArrowDown));
                ui.menu_key(&Key::Named(NamedKey::ArrowDown));
                ui.menu_key(&Key::Named(NamedKey::Enter));
                assert_eq!(ui.view, View::Timeline);
                assert!(ui.frame().text.iter().any(|t| t.value == "← 返回特别收录"));
                ui.menu_key(&Key::Named(NamedKey::Escape));
                assert_eq!(ui.view, View::Extras);
                ui.menu_key(&Key::Named(NamedKey::Enter));
                assert_eq!(ui.view, View::Timeline);
                ui.perform(Action::Timeline(super::timeline::Control::Exit));
                assert_eq!(ui.view, View::Extras);
            }
            ui.escape();
            assert_eq!(ui.view, View::Title);
            if view == View::Extras {
                ui.tick_collection(350);
                assert_eq!(ui.extras.progress, 0.);
                assert_eq!(ui.title.focused(), Some(index));
            }
            assert!(ui.title.ready());
            assert_eq!(ui.director.snapshot(), before);
        }
    }
    #[test]
    fn collection_skips_both_transitions_when_animations_are_disabled() {
        let (mut ui, _) = ui("extras-motion");
        ui.settings.no_window_animation = true;
        ui.title.finish();
        ui.perform(Action::TitleSelect(4));
        assert_eq!(ui.extras.progress, 1.);
        assert!(ui.frame().text.iter().any(|t| t.value == "音乐鉴赏"));
        ui.escape();
        assert_eq!(ui.view, View::Title);
        assert_eq!(ui.extras.progress, 0.);
        assert_eq!(ui.title.focused(), Some(4));
    }
    #[test]
    fn title_load_exposes_and_restores_the_quick_save() {
        let (mut ui, path) = ui("quick-load");
        ui.perform(Action::Jump("hill.question".into()));
        let before = ui.director.snapshot();
        ui.save(0);
        ui.perform(Action::Open(View::Title));
        ui.perform(Action::TitleSelect(1));
        ui.tick_title(1000);
        ui.frame();
        assert!(
            ui.buttons
                .iter()
                .any(|button| matches!(button.action, Action::PickArchive(0)))
        );
        ui.perform(Action::PickArchive(0));
        assert_eq!(ui.view, View::Load);
        ui.perform(Action::PickArchive(0));
        assert_eq!(ui.view, View::Play);
        assert_eq!(ui.engine.node().id, "hill.question");
        assert_eq!(ui.director.snapshot(), before);
        std::fs::remove_dir_all(path).unwrap();
    }
}
impl TitleState {
    fn intro(&self) -> TitleIntro { self.ending_intro.unwrap_or(TitleIntro::STARTUP) }

    pub fn ready(&self) -> bool {
        self.elapsed_ms >= self.intro().duration() && self.pending.is_none()
    }
    pub fn finish(&mut self) {
        self.elapsed_ms = self.elapsed_ms.max(self.intro().duration());
    }
    fn phase(&self, start: u64, duration: u64) -> f32 {
        (self.elapsed_ms.saturating_sub(start) as f32 / duration as f32).min(1.)
    }
    fn focused(&self) -> Option<usize> {
        if let Some((index, _)) = self.pending {
            Some(index)
        } else {
            (self.ready() && self.has_focus).then_some(self.selection)
        }
    }
}

const MENU_ITEMS: [(Word, Action); 6] = [
    (Word::NewGame, Action::Start(false)),
    (Word::Load, Action::Open(View::Load)),
    (Word::AfterStory, Action::StartAfterStory),
    (Word::Config, Action::Open(View::Settings)),
    (Word::Extras, Action::Open(View::Extras)),
    (Word::Quit, Action::Open(View::QuitConfirm)),
];

fn menu_rect(index: usize) -> Rect {
    [
        TITLE_AXIS - MENU_WIDTH * 0.5,
        MENU_Y + index as f32 * MENU_STEP,
        MENU_WIDTH,
        MENU_HEIGHT,
    ]
}

impl Ui {
    pub(super) fn show_story_end(&mut self) {
        self.audio.play_voice(None);
        self.audio.stop_effects();
        if !self.director.is_story_ending() {
            self.view = View::End;
            return;
        }

        self.stop_skipping();
        self.automatic = false;
        self.hidden = false;
        self.buttons.clear();
        self.navigation.clear();
        self.previous = View::Title;
        self.view = View::Title;
        self.audio.stop_music();
        self.audio.stop_preview();
        self.title = TitleState {
            ending_intro: Some(TitleIntro::from_ending(&self.director.state.flags)),
            ..TitleState::default()
        };
        self.menu.change(View::Title, false);
        if self.settings.no_window_animation {
            self.title.finish();
            self.tick_title(0);
        }
    }

    fn ushio_title(&self) -> bool {
        self.story_progress.flags.get("@トゥルーエンドを見た") == Some(&1)
            || (self.review_mode && self.director.is_story_ending()
                && self.director.state.flags.get("@トゥルーエンドを見た") == Some(&1))
    }

    fn title_orb_count(&self) -> usize {
        let flags = &self.story_progress.flags;
        if self.ushio_title() || flags.get("@渚は助けた").copied().unwrap_or(0) != 0
        {
            return 0;
        }
        flags
            .get("@光")
            .copied()
            .unwrap_or(0)
            .clamp(0, ORB_CENTERS.len() as i32) as usize
    }
    pub(super) fn start_title_audio(&mut self) {
        self.title.orb_elapsed_ms = 0;
        self.audio.stop_ambient();
        self.audio.set_music_gain(1.);
        self.audio.set_theme("title");
        if self.audio.available() {
            self.heard_music("title");
        }
        if self.title_orb_count() == ORB_CENTERS.len() {
            self.audio.sync_ambient(&TITLE_SIGNAL, 0);
        }
    }
    pub(super) fn tick_title_orbs(&mut self, delta: u64) {
        if self.title.ending_intro.is_some() { return; }
        let previous = self.title.orb_elapsed_ms;
        self.title.orb_elapsed_ms = previous.saturating_add(delta);
        if previous < SIGNAL_FADE_MS && self.title_orb_count() == ORB_CENTERS.len() {
            self.audio
                .sync_ambient(&TITLE_SIGNAL, self.title.orb_elapsed_ms);
        }
    }
    pub(super) fn title_background(&self) -> bool {
        self.view == View::Title
            || (self.previous == View::Title
                && matches!(
                    self.view,
                    View::Continue
                        | View::Load
                        | View::Settings
                        | View::Fonts
                        | View::Extras
                        | View::Timeline | View::MusicRoom | View::CgGallery | View::Achievements
                        | View::Credits
                        | View::QuitConfirm
                ))
    }
    pub fn pointer_moved(&mut self, pointer: (f32, f32)) {
        if self.hd_import.help { self.cursor = pointer; return; }
        if pointer == (-1., -1.) && self.panel.dragging.is_some() {
            return;
        }
        if self.view == View::Timeline { self.timeline.pointer_moved(pointer); }
        if pointer != self.cursor {
            self.collection_pointer(pointer);
            if self.view == View::Title && self.title.ready() && self.extras.progress == 0. {
                let hovered = (0..MENU_ITEMS.len()).find(|i| contains(menu_rect(*i), pointer));
                self.title.has_focus = hovered.is_some();
                if let Some(index) = hovered {
                    self.title.selection = index;
                }
            }
            self.menu.keyboard = false;
            self.pause_pointer_moved(pointer);
            self.choice_pointer_moved(pointer);
            self.hover_font_result(pointer);
            if self.panel.reset.is_none() {
                self.panel.focus = None;
            }
        }
        self.cursor = pointer;
        self.drag_slider();
    }
    pub(super) fn focus_title_view(&mut self, view: View) {
        let Some(index) = MENU_ITEMS.iter().position(|(_, action)| matches!(action, Action::Open(target) if *target == view)) else { return; };
        self.title.selection = index;
        self.title.has_focus = true;
        self.title.finish();
    }
    pub(super) fn activate_title(&mut self) -> Signal {
        if !self.title.ready() {
            self.title.finish();
            return Signal::None;
        }
        self.select_title(self.title.selection);
        Signal::None
    }
    pub(super) fn select_title(&mut self, index: usize) {
        if self.title.ready() && index < MENU_ITEMS.len() {
            self.title.selection = index;
            self.audio.play_title_select();
            if matches!(MENU_ITEMS[index].1, Action::Open(View::Extras)) {
                self.title.has_focus = true;
                self.perform_inner(Action::Open(View::Extras));
            } else {
                self.title.pending = Some((index, 0));
            }
        }
    }
    pub(super) fn tick_title(&mut self, delta: u64) {
        self.title.elapsed_ms = self.title.elapsed_ms.saturating_add(delta);
        if let Some(intro) = self.title.ending_intro
            && self.title.elapsed_ms >= intro.duration()
        {
            self.title.ending_intro = None;
            self.title.finish();
            self.start_title_audio();
        }
        let focused = self.title.focused();
        for (index, motion) in self.title.motion.iter_mut().enumerate() {
            motion.tick(
                MENU_ITEMS[index].0,
                delta,
                focused == Some(index),
                !self.settings.no_window_animation,
            );
        }
        if let Some((index, elapsed)) = self.title.pending.as_mut() {
            *elapsed = elapsed.saturating_add(delta);
            if *elapsed >= 1000 {
                let index = *index;
                let action = MENU_ITEMS[index].1.clone();
                self.title.pending = None;
                self.title.has_focus = false;
                self.title.selection = 0;
                self.title.motion = Default::default();
                self.perform(action);
            }
        }
    }
    pub fn menu_key(&mut self, key: &Key) -> Option<Signal> {
        if self.hd_import.help {
            if matches!(key, Key::Named(NamedKey::Escape)) { self.close_hd_help(); }
            return Some(Signal::None);
        }
        if self.view == View::Timeline { return self.timeline_key(key); }
        if let Some(signal) = self.collection_key(key) {
            return Some(signal);
        }
        if matches!(self.view, View::TitleConfirm | View::QuitConfirm) {
            return self.navigation_confirmation_key(key);
        }
        if matches!(self.view, View::Save | View::Load) {
            return self.archive_key(key);
        }
        if self.view == View::History {
            return self.history_key(key);
        }
        if self.view == View::Continue {
            return self.review_key(key);
        }
        if let Some(signal) = self.pause_key(key) {
            return Some(signal);
        }
        if self.view == View::Play {
            let choices = !self.director.choice_options().is_empty();
            if choices && matches!(key, Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown)) {
                return self.choice_key(key);
            }
            let input = crate::bindings::keyboard(key)?;
            let action = self.mapped_action(&input)?;
            if choices && matches!(action, Action::Advance) {
                return self.choice_key(&Key::Named(NamedKey::Enter));
            }
            return Some(self.perform(action));
        }
        if matches!(self.view, View::Settings | View::Fonts) {
            return self.settings_key(key);
        }
        if self.view != View::Title {
            return None;
        }
        if self.title.pending.is_some() {
            return Some(Signal::None);
        }
        match key {
            Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown) => {
                self.title.finish();
                let count = MENU_ITEMS.len();
                let up = matches!(key, Key::Named(NamedKey::ArrowUp));
                self.title.selection = match (self.title.focused(), up) {
                    (Some(i), true) => (i + count - 1) % count,
                    (Some(i), false) => (i + 1) % count,
                    (None, true) => count - 1,
                    (None, false) => 0,
                };
                self.title.has_focus = true;
                Some(Signal::None)
            }
            Key::Named(NamedKey::Enter | NamedKey::Space) => {
                self.title.has_focus = true;
                Some(self.perform(Action::Advance))
            }
            _ => None,
        }
    }
    pub(super) fn title_art(&self) -> &'static clannad_remake::assets::Art {
        use clannad_remake::assets::{art, Art};
        static GROVE: Art = Art {
            resource: "STT_BG00",
            texture: crate::render::TITLE_BACKGROUND_TEXTURE,
            path: crate::render::TITLE_BACKGROUND_ASSET,
            bytes: clannad_remake::asset_data::AssetData::Embedded(include_bytes!("../../assets/art/title-v1/grove.png")),
            size: [1672., 941.],
            sprite_rect: [0., 0., 1280., 720.],
        };
        if self.ushio_title() {
            art("STT_BG10").expect("true-ending title grove")
        } else {
            &GROVE
        }
    }

    #[cfg(test)]
    pub(super) fn after_story_button(&self) -> Action {
        self.buttons.iter().find(|button| matches!(button.action,
            Action::TitleSelect(i) if matches!(MENU_ITEMS[i].1, Action::StartAfterStory)
        )).expect("After Story title button").action.clone()
    }

    pub(super) fn draw_title_background(&self, frame: &mut Frame) {
        let art = self.title_art();
        let height = 1280. * art.size[1] / art.size[0];
        frame.image([0., (720. - height) * 0.5, 1280., height], art.texture, 1.);
        let count = self.title_orb_count();
        let ms = self.title.orb_elapsed_ms;
        for (i, &(x, y)) in ORB_CENTERS.iter().take(count).enumerate() {
            let alpha = if self.settings.no_window_animation {
                0.78
            } else if count == ORB_CENTERS.len() {
                0.58 + 0.42 * full_orb_pulse(ms)
            } else {
                let period = 3900 + 137 * i as u64;
                let phase = (ms % period) as f32 / period as f32 + i as f32 * 0.37;
                0.73 + 0.08 * (TAU * phase).sin()
            };
            // Scale uniformly by height, then align the cluster with the new tree roots.
            frame.image(
                [
                    65. + (f32::from(x) - 64.) * 0.75,
                    -22. + (f32::from(y) - 64.) * 0.75,
                    96.,
                    96.,
                ],
                crate::render::TITLE_LIGHTS_TEXTURE,
                alpha,
            );
            let light = frame.quads.last_mut().unwrap();
            light.uv = [(i % 4) as f32 * 0.25, (i / 4) as f32 * 0.25, 0.25, 0.25];
            light.additive = true;
        }
    }
    pub(super) fn draw_title(&mut self, frame: &mut Frame) {
        self.title_layers(frame, 1., 1., true);
    }
    pub(super) fn title_layers(
        &mut self,
        frame: &mut Frame,
        chrome: f32,
        extras: f32,
        interactive: bool,
    ) {
        let intro = self.title.intro();
        let background = self.title.phase(intro.hold, intro.fade);
        let shade = if intro.from_black { 0. } else { 1. };
        let screen = [0., 0., 1280., 720.];
        if intro.warm && background < 1. {
            frame.rect(screen, [1., 1., 1., (96. / 255.) * (1. - background)]);
            frame.quads.last_mut().unwrap().additive = true;
        }
        frame.rect(screen, [shade, shade, shade, 1. - background]);
        let leaving = self
            .title
            .pending
            .map_or(0., |(_, elapsed)| (elapsed as f32 / 1000.).min(1.).powi(2));
        let logo = chrome
            * if intro.logo == 0 { background } else { self.title.phase(intro.menu_start() - intro.logo, intro.logo) }
            * if self.title.pending.is_some_and(|(index, _)| {
                MENU_ITEMS
                    .get(index)
                    .is_some_and(|(_, action)| matches!(action, Action::Open(View::Load)))
            }) {
                1. - leaving
            } else {
                1.
            };
        frame.image(
            [800., 88., 400., 400. * 110. / 480.],
            crate::render::TITLE_WORDMARK_TEXTURE,
            logo,
        );
        frame.image(
            [892., 185., 216., 42.],
            crate::render::TITLE_RUBY_TEXTURE,
            logo,
        );
        frame.rect([790., 243., 420., 1.], [0.12, 0.28, 0.28, logo * 0.35]);
        frame.image(
            [13., 681., 256., 32.],
            crate::render::TITLE_COPYRIGHT_TEXTURE,
            logo,
        );
        let menu = self.title.phase(intro.menu_start(), 1500).powi(2) * (1. - leaving);
        for (index, (word, _)) in MENU_ITEMS.iter().enumerate() {
            let rect = menu_rect(index);
            if menu > 0. {
                self.draw_title_word(
                    frame,
                    *word,
                    index,
                    menu * if matches!(word, Word::Extras) {
                        extras
                    } else {
                        chrome
                    },
                );
            }
            if interactive && self.title.ready() {
                self.buttons.push(Button {
                    rect,
                    action: Action::TitleSelect(index),
                });
            }
        }
    }
    fn draw_title_word(&self, frame: &mut Frame, word: Word, row: usize, alpha: f32) {
        let rect = menu_rect(row);
        let layout = word.layout();
        let motion = &self.title.motion[row];
        let animated = !self.settings.no_window_animation;
        let x = TITLE_AXIS - layout.width * 0.5;
        let y = rect[1] + (rect[3] - SIZE) * 0.5;
        let baseline = 0.85 * SIZE;
        let held_scale = if animated { LIFT_SCALE } else { 1. };
        if motion.halo > 0. {
            let [dx, dy, w, h] = layout.halo_rect;
            let pulse = if animated {
                0.28 + 0.36 * (1. - (TAU * (self.title.elapsed_ms % 3200) as f32 / 3200.).cos())
            } else {
                1.
            };
            frame.image(
                [
                    TITLE_AXIS + (dx - layout.width * 0.5) * held_scale,
                    y + baseline
                        + (dy - baseline) * held_scale
                        + if animated { LIFT_Y } else { 0. },
                    w * held_scale,
                    h * held_scale,
                ],
                crate::render::TITLE_LETTERS_TEXTURE,
                alpha,
            );
            let halo = frame.quads.last_mut().unwrap();
            halo.uv = layout.halo_uv;
            halo.tint = color([255, 245, 217], alpha * motion.halo * pulse);
            halo.bottom_tint = halo.tint;
        }
        for (i, letter) in layout.letters.iter().enumerate() {
            let pose = motion.letters.get(i).copied().unwrap_or_default();
            let rise = 0.5 - 0.5 * (PI * pose.phase).cos();
            let lift = if animated { rise } else { 0. };
            let scale = 1. + (LIFT_SCALE - 1.) * lift;
            let idle = if animated && lift < 1. {
                let phase = (motion.idle_ms % 4600) as f32 + 5400.
                    - row as f32 * 820.
                    - letter.index as f32 * 155.;
                (1. - (TAU * phase / 4600.).cos()) * (0.5 * 0.085 * SIZE) * (1. - lift)
            } else {
                0.
            };
            let pivot = [
                TITLE_AXIS + (letter.center - layout.width * 0.5) * scale,
                y + baseline + LIFT_Y * lift - idle,
            ];
            let [dx, dy, w, h] = letter.rect;
            frame.image(
                [
                    pivot[0] + (dx - letter.center) * scale,
                    pivot[1] + (dy - baseline) * scale,
                    w * scale,
                    h * scale,
                ],
                crate::render::TITLE_LETTERS_TEXTURE,
                alpha,
            );
            let quad = frame.quads.last_mut().unwrap();
            quad.shape = 16.;
            quad.uv = letter.uv;
            quad.pivot = pivot;
            quad.rotation = 6_f32.to_radians() * pose.tilt;
            quad.tint = color([45, 73, 72], alpha);
            quad.bottom_tint = quad.tint;
            quad.overlay_tint = color([255, 255, 255], rise);
            quad.bottom_overlay_tint = quad.overlay_tint;
        }
        if motion.underline > 0. {
            let width = (layout.width + 0.37 * SIZE) * held_scale;
            frame.rect(
                [
                    x + layout.width * 0.5 - width * 0.5,
                    y + SIZE - 6.,
                    width * (0.28 + 0.72 * motion.underline),
                    8.,
                ],
                color([185, 133, 146], 0.9 * motion.underline * alpha),
            );
            frame.quads.last_mut().unwrap().shape = 17.;
        }
    }
}
