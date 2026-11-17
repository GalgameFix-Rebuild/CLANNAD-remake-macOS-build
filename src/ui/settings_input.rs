//! Pointer capture, keyboard focus and scoped resets for settings surfaces.
use super::settings::SettingChange;
use super::{Action, Button, Frame, INK, Rect, Signal, Ui, View, contains};
use crate::{audio::AudioBus, settings::Settings};
use winit::keyboard::{Key, NamedKey};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderTarget {
    FontColor(crate::fonts::FontTarget, crate::fonts::FontColor, usize),
    TextSpeed,
    Opacity,
    Audio(AudioBus),
    Duck,
    Character(usize),
}
#[derive(Clone, Copy, Debug)]
pub enum ResetScope {
    Page(usize),
    Character(usize),
    All,
}
#[derive(Clone, Copy)]
pub(super) struct SliderHit {
    pub rect: Rect,
    pub target: SliderTarget,
}
#[derive(Default)]
pub(super) struct PanelState {
    pub focus: Option<Rect>,
    pub sliders: Vec<SliderHit>,
    pub dragging: Option<SliderHit>,
    pub reset: Option<ResetScope>,
    shift: bool,
}
pub(super) const CANCEL_RECT: Rect = [420., 421., 190., 46.];
const CONFIRM_RECT: Rect = [650., 421., 210., 46.];
fn same_rect(a: Rect, b: Rect) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01)
}

impl Ui {
    pub fn set_settings_shift(&mut self, value: bool) {
        self.panel.shift = value;
    }
    pub(super) fn slider_value(&self, target: SliderTarget) -> f32 {
        match target {
            SliderTarget::FontColor(target, kind, channel) => {
                self.font_preferences.color(target, kind)[channel] as f32
            }
            SliderTarget::TextSpeed => self.settings.text_speed,
            SliderTarget::Opacity => self.settings.window_opacity,
            SliderTarget::Audio(bus) => self.settings.audio.volumes[bus.index()],
            SliderTarget::Duck => self.settings.audio.bgm_duck_volume,
            SliderTarget::Character(i) => self.settings.audio.character_volumes[i],
        }
    }
    pub(super) fn slider_change(target: SliderTarget, delta: f32) -> SettingChange {
        match target {
            SliderTarget::FontColor(target, kind, channel) => {
                SettingChange::FontColor(target, kind, channel, delta)
            }
            SliderTarget::TextSpeed => SettingChange::TextSpeed(delta),
            SliderTarget::Opacity => SettingChange::WindowOpacity(delta),
            SliderTarget::Audio(bus) => SettingChange::AudioVolume(bus, delta),
            SliderTarget::Duck => SettingChange::DuckVolume(delta),
            SliderTarget::Character(i) => SettingChange::CharacterVolume(i, delta),
        }
    }
    pub(super) fn slider_range(target: SliderTarget) -> (f32, f32, f32) {
        if matches!(target, SliderTarget::FontColor(..)) {
            (0., 255., 1.)
        } else if matches!(target, SliderTarget::Character(_)) {
            (0., 2., 0.01)
        } else if target == SliderTarget::TextSpeed {
            (10., 120., 1.)
        } else {
            (0., 1., 0.01)
        }
    }
    pub fn slider_pressed(&mut self) {
        if !matches!(self.view, View::Settings | View::Fonts)
            || !self.menu.pointer_ready()
            || self.panel.reset.is_some()
            || self.font_dropdown.is_some()
        {
            return;
        }
        self.panel.dragging = self
            .panel
            .sliders
            .iter()
            .find(|s| contains(s.rect, self.cursor))
            .copied();
        self.drag_slider();
    }
    pub(super) fn drag_slider(&mut self) {
        if let Some(slider) = self.panel.dragging {
            let (min, max, step) = Self::slider_range(slider.target);
            let fraction =
                ((self.cursor.0 - slider.rect[0] - 8.) / (slider.rect[2] - 16.)).clamp(0., 1.);
            let value = ((min + fraction * (max - min)) / step).round() * step;
            if (value - self.slider_value(slider.target)).abs() > 0.0001 {
                self.change_setting(Self::slider_change(
                    slider.target,
                    value - self.slider_value(slider.target),
                ));
            }
        }
    }
    pub fn finish_slider(&mut self) -> bool {
        let Some(dragging) = self.panel.dragging.take() else {
            return false;
        };
        if matches!(dragging.target, SliderTarget::FontColor(..)) {
            self.save_font_preferences();
        } else {
            self.save_settings();
        }
        true
    }
    pub(super) fn settings_key(&mut self, key: &Key) -> Option<Signal> {
        if self.font_color_picker.is_some() && matches!(key, Key::Named(NamedKey::Escape)) {
            self.perform(Action::CloseFontColor);
            return Some(Signal::None);
        }
        if self.font_dropdown.is_some() {
            if matches!(key, Key::Named(NamedKey::Tab)) {
                self.font_dropdown = None;
            } else {
                return self.font_dropdown_key(key).or(Some(Signal::None));
            }
        }
        if self.view == View::Settings && self.settings_tab == 3 && self.panel.reset.is_none() {
            if matches!(key, Key::Named(NamedKey::PageUp | NamedKey::PageDown)) {
                self.perform(Action::ScrollVoice(
                    if matches!(key, Key::Named(NamedKey::PageUp)) {
                        -38.
                    } else {
                        38.
                    },
                ));
                return Some(Signal::None);
            }
        }
        // A fresh frame makes focus/hit targets agree even with rapid key events.
        self.frame();
        let mut controls = self.buttons.clone();
        // Focus is stored in panel coordinates; hit targets follow the moving panel.
        for button in &mut controls {
            button.rect = self.menu.local_rect(false, button.rect);
        }
        controls.retain(|button| !matches!(button.action, Action::Ignore));
        controls.retain(|button| {
            !(matches!(button.action, Action::CloseFontColor) && button.rect[2] > 1200.)
        });
        controls.sort_by(|a, b| {
            a.rect[1]
                .total_cmp(&b.rect[1])
                .then(a.rect[0].total_cmp(&b.rect[0]))
        });
        controls.dedup_by(|a, b| a.rect == b.rect);
        if matches!(key, Key::Named(NamedKey::Escape)) {
            self.perform(Action::Back);
            return Some(Signal::None);
        }
        let current = self
            .panel
            .focus
            .and_then(|r| controls.iter().position(|b| same_rect(b.rect, r)));
        match key {
            Key::Named(NamedKey::Tab) => {
                if !controls.is_empty() {
                    let index = match current {
                        Some(i) if self.panel.shift => (i + controls.len() - 1) % controls.len(),
                        Some(i) => (i + 1) % controls.len(),
                        None if self.panel.shift => controls.len() - 1,
                        None => 0,
                    };
                    self.panel.focus = Some(controls[index].rect);
                }
            }
            Key::Named(NamedKey::Enter | NamedKey::Space) => {
                if let Some(i) = current {
                    return Some(self.perform(controls[i].action.clone()));
                }
                self.panel.focus = controls.first().map(|b| b.rect);
            }
            Key::Named(
                NamedKey::ArrowLeft | NamedKey::ArrowRight | NamedKey::Home | NamedKey::End,
            ) => {
                if let Some(i) = current
                    && let Action::Slider(target) = controls[i].action
                {
                    let (min, max, step) = Self::slider_range(target);
                    let old = self.slider_value(target);
                    let next = match key {
                        Key::Named(NamedKey::Home) => min,
                        Key::Named(NamedKey::End) => max,
                        Key::Named(NamedKey::ArrowLeft) => old - step,
                        _ => old + step,
                    }
                    .clamp(min, max);
                    return Some(self.change_setting(Self::slider_change(target, next - old)));
                }
                self.move_settings_focus(&controls, key);
            }
            Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown) => {
                self.move_settings_focus(&controls, key)
            }
            _ if self.panel.reset.is_some() => {}
            _ => return None,
        }
        Some(Signal::None)
    }
    fn move_settings_focus(&mut self, controls: &[Button], key: &Key) {
        let Some(rect) = self.panel.focus else {
            self.panel.focus = controls.first().map(|b| b.rect);
            return;
        };
        let center = |r: Rect| (r[0] + r[2] / 2., r[1] + r[3] / 2.);
        let (x, y) = center(rect);
        let direction = match key {
            Key::Named(NamedKey::ArrowLeft) => (-1., 0.),
            Key::Named(NamedKey::ArrowRight) => (1., 0.),
            Key::Named(NamedKey::ArrowUp) => (0., -1.),
            Key::Named(NamedKey::ArrowDown) => (0., 1.),
            _ => return,
        };
        self.panel.focus = controls
            .iter()
            .filter_map(|b| {
                let (bx, by) = center(b.rect);
                let along = (bx - x) * direction.0 + (by - y) * direction.1;
                let across = ((bx - x) * direction.1 - (by - y) * direction.0).abs();
                (along > 1.).then_some((along + across * 4., b.rect))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, r)| r)
            .or(Some(rect));
    }
    pub(super) fn draw_settings_overlay(&mut self, f: &mut Frame) {
        if !matches!(self.view, View::Settings | View::Fonts) {
            return;
        }
        if let Some(scope) = self.panel.reset {
            self.buttons.clear();
            self.panel.sliders.clear();
            f.begin_overlay();
            f.rect([0., 0., 1280., 720.], [0.06, 0.10, 0.12, 0.65]);
            f.rect(
                [340., 228., 600., 270.],
                super::settings_design::color([225, 243, 226], 1.),
            );
            let (heading, detail) = match scope {
                ResetScope::Character(_) => (
                    "恢复该角色的语音设置？",
                    "将开启该角色的配音，并恢复 100% 相对音量。\n其他角色的语音设置保持不变。",
                ),
                ResetScope::All => (
                    "恢复所有设置？",
                    "将恢复所有页面和三套文字样式的默认设置，\n并还原窗口模式。存档和已读记录保留。",
                ),
                ResetScope::Page(5) => (
                    "恢复文本与字体默认设置？",
                    "将恢复中文、日文和界面样式及仅中文模式。\n其他页面设置与游戏进度保持不变。",
                ),
                ResetScope::Page(0) => (
                    "恢复显示默认设置？",
                    "将恢复窗口模式、动画和不透明度。\n字体、声音与阅读偏好保持不变。",
                ),
                ResetScope::Page(_) => (
                    "恢复本页默认设置？",
                    "仅恢复当前页面的选项。\n其他页面、字体与游戏进度保持不变。",
                ),
            };
            f.text("reset_heading", heading, [380., 253., 520., 48.], 28., INK);
            f.text("reset_detail", detail, [380., 315., 525., 90.], 20., INK);
            self.button(
                f,
                "reset_cancel",
                "取消",
                CANCEL_RECT,
                Action::CancelReset,
                true,
                false,
            );
            self.button(
                f,
                "reset_confirm",
                "确认恢复",
                CONFIRM_RECT,
                Action::ConfirmReset,
                true,
                false,
            );
        }
        if let Some(rect) = self.panel.focus
            && self.buttons.iter().any(|b| same_rect(b.rect, rect))
        {
            let [x, y, w, h] = rect;
            for r in [
                [x - 2., y - 2., w + 4., 2.],
                [x - 2., y + h, w + 4., 2.],
                [x - 2., y, 2., h],
                [x + w, y, 2., h],
            ] {
                f.rect(r, [0.25, 0.40, 0.48, 1.]);
            }
        }
    }
    pub(super) fn confirm_settings_reset(&mut self) -> Signal {
        let Some(scope) = self.panel.reset.take() else {
            return Signal::None;
        };
        self.panel.focus = None;
        let d = Settings::default();
        match scope {
            ResetScope::All => return self.perform(Action::ResetSettings),
            ResetScope::Character(i) => {
                self.settings.audio.character_volumes[i] = 1.;
                self.settings.audio.character_enabled[i] = true;
            }
            ResetScope::Page(5) => {
                self.perform(Action::ResetFonts);
                self.settings.text_mode = d.text_mode;
            }
            ResetScope::Page(0) => {
                self.settings.fullscreen = d.fullscreen;
                self.settings.window_size = d.window_size;
                self.settings.transition_speed = d.transition_speed;
                self.settings.no_transition_animation = d.no_transition_animation;
                self.settings.no_window_animation = d.no_window_animation;
                self.settings.click_skip_transitions = d.click_skip_transitions;
                self.settings.window_opacity = d.window_opacity;
            }
            ResetScope::Page(1) => {
                self.reveal_all |= self.complete();
                self.settings.text_speed = d.text_speed;
                self.settings.text_mode = d.text_mode;
                self.settings.instant_text = d.instant_text;
                self.settings.auto_speed = d.auto_speed;
                self.settings.skip_unread = d.skip_unread;
                self.settings.wheel_advance = d.wheel_advance;
                self.settings.show_date = d.show_date;
                self.settings.audio.continue_voice = d.audio.continue_voice;
            }
            ResetScope::Page(2) => {
                self.settings.audio.volumes = d.audio.volumes;
                self.settings.audio.enabled = d.audio.enabled;
                self.settings.audio.bgm_ducking = d.audio.bgm_ducking;
                self.settings.audio.bgm_duck_volume = d.audio.bgm_duck_volume;
                self.settings.audio.mute_unfocused = d.audio.mute_unfocused;
            }
            ResetScope::Page(3) => {
                self.settings.audio.character_volumes = d.audio.character_volumes;
                self.settings.audio.character_enabled = d.audio.character_enabled;
            }
            ResetScope::Page(_) => {
                self.settings.reduce_cpu = d.reduce_cpu;
                self.settings.audio.keep_device_alive = d.audio.keep_device_alive;
            }
        }
        self.apply_settings();
        self.save_settings();
        self.notify("已恢复默认设置");
        if matches!(scope, ResetScope::Page(0)) {
            Signal::ApplyWindowSettings
        } else {
            Signal::None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::temporary_ui;
    use super::*;
    use crate::fonts::FontTarget;

    #[test]
    fn reset_dialog_defaults_to_cancel_and_blocks_underlying_actions() {
        let (mut ui, path) = temporary_ui("reset-dialog");
        ui.perform(Action::Open(View::Settings));
        ui.change_setting(SettingChange::TextSpeed(20.));
        let before = ui.settings.clone();
        ui.perform(Action::RequestReset(ResetScope::All));
        ui.frame();
        assert!(
            ui.buttons
                .iter()
                .all(|b| matches!(b.action, Action::CancelReset | Action::ConfirmReset))
        );
        ui.settings_key(&Key::Named(NamedKey::Enter));
        assert!(ui.panel.reset.is_none());
        assert_eq!(ui.settings, before);
        ui.perform(Action::RequestReset(ResetScope::All));
        ui.settings_key(&Key::Named(NamedKey::Escape));
        assert_eq!(ui.view, View::Settings);
        assert_eq!(ui.settings, before);
        ui.perform(Action::ConfirmReset); // No pending request is inert.
        assert_eq!(ui.settings, before);
        ui.perform(Action::RequestReset(ResetScope::All));
        ui.perform(Action::ConfirmReset);
        assert_eq!(ui.settings, Settings::default());
        assert_eq!(Ui::new(path.clone()).unwrap().settings, Settings::default());
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn page_reset_preserves_other_pages_fonts_and_story() {
        let (mut ui, path) = temporary_ui("scoped-reset");
        ui.perform(Action::Jump("hill.question".into()));
        let story = ui.director.snapshot();
        ui.change_setting(SettingChange::AudioVolume(AudioBus::Music, 0.2));
        ui.change_setting(SettingChange::CharacterVolume(0, -0.4));
        ui.change_setting(SettingChange::ContinueVoice);
        ui.change_setting(SettingChange::KeepDeviceAlive);
        ui.change_setting(SettingChange::TextSpeed(30.));
        ui.font_preferences.game_bold = true;
        ui.perform(Action::RequestReset(ResetScope::Page(2)));
        ui.perform(Action::ConfirmReset);
        assert_eq!(ui.settings.audio.volumes, Settings::default().audio.volumes);
        assert_eq!(ui.settings.text_speed, 57.);
        assert!((ui.settings.audio.character_volumes[0] - 0.6).abs() < 0.001);
        assert!(ui.settings.audio.continue_voice && ui.settings.audio.keep_device_alive);
        assert!(ui.font_preferences.game_bold);
        assert_eq!(ui.director.snapshot(), story);
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn drag_updates_live_clamps_and_saves_once_on_release() {
        let (mut ui, path) = temporary_ui("slider-capture");
        ui.perform(Action::Open(View::Settings));
        ui.perform(Action::SettingsTab(2));
        ui.settings_design.tick(400, true);
        ui.save_settings();
        let disk = std::fs::read(&ui.settings_path).unwrap();
        ui.frame();
        let slider = *ui
            .panel
            .sliders
            .iter()
            .find(|s| s.target == SliderTarget::Audio(AudioBus::Music))
            .unwrap();
        ui.pointer_moved((slider.rect[0] + slider.rect[2] / 2., slider.rect[1] + 18.));
        ui.slider_pressed();
        assert!((ui.settings.audio.volumes[1] - 0.5).abs() < 0.001);
        assert_eq!(std::fs::read(&ui.settings_path).unwrap(), disk);
        ui.pointer_moved((2000., slider.rect[1]));
        assert_eq!(ui.settings.audio.volumes[1], 1.);
        ui.pointer_moved((-1., -1.)); // Leaving the window must not jump to zero.
        assert_eq!(ui.settings.audio.volumes[1], 1.);
        ui.pointer_moved((0., slider.rect[1]));
        assert_eq!(ui.settings.audio.volumes[1], 0.);
        assert!(ui.finish_slider());
        assert_eq!(
            Settings::load(&ui.settings_path).unwrap().audio.volumes[1],
            0.
        );
        assert!(!ui.finish_slider());
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn keyboard_reaches_tabs_sliders_fonts_and_returns_by_layer() {
        let (mut ui, path) = temporary_ui("settings-keyboard");
        ui.perform(Action::Open(View::Settings));
        for _ in 0..5 {
            ui.menu.tick(37, true);
            ui.settings_key(&Key::Named(NamedKey::Tab));
        }
        ui.settings_key(&Key::Named(NamedKey::Enter));
        assert_eq!(ui.settings_tab, 1);
        ui.settings_design.tick(400, true);
        ui.frame();
        let slider = *ui
            .panel
            .sliders
            .iter()
            .find(|s| s.target == SliderTarget::TextSpeed)
            .unwrap();
        ui.panel.focus = Some(ui.menu.local_rect(false, slider.rect));
        ui.menu.tick(55, true);
        ui.settings_key(&Key::Named(NamedKey::ArrowRight));
        assert_eq!(ui.settings.text_speed, 28.);
        ui.settings_key(&Key::Named(NamedKey::End));
        assert_eq!(ui.settings.text_speed, 120.);
        ui.settings_key(&Key::Named(NamedKey::Home));
        assert_eq!(ui.settings.text_speed, 10.);
        ui.perform(Action::Open(View::Fonts));
        ui.set_available_fonts(vec!["Alternative".into()]);
        ui.settings_design.tick(400, true);
        ui.frame();
        let select = ui
            .buttons
            .iter()
            .find(|b| matches!(b.action, Action::FontDropdown(FontTarget::Game)))
            .unwrap()
            .rect;
        ui.panel.focus = Some(ui.menu.local_rect(false, select));
        ui.settings_key(&Key::Named(NamedKey::Enter));
        assert_eq!(ui.font_dropdown, Some(FontTarget::Game));
        ui.settings_key(&Key::Named(NamedKey::End));
        ui.settings_key(&Key::Named(NamedKey::Enter));
        assert_eq!(ui.font_preferences.game, "Alternative");
        ui.settings_key(&Key::Named(NamedKey::Escape));
        assert_eq!(ui.view, View::Title);
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn preview_uses_current_scene_and_resets_keep_visible_text() {
        let (mut ui, path) = temporary_ui("preview-and-reset");
        ui.perform(Action::Jump("hill.question".into()));
        ui.perform(Action::Open(View::Settings));
        ui.menu.tick(440, true);
        let frame = ui.frame();
        assert!(frame.quads.iter().any(|q| q.rect[0] == 835.
            && q.texture == crate::render::scene_texture(clannad_remake::story::Scene::NagisaC)));
        for scope in [ResetScope::Page(1), ResetScope::All] {
            ui.reveal_all = false;
            ui.settings.instant_text = true;
            ui.director.now_ms = ui.director.state.message_started_ms;
            assert!(ui.complete());
            ui.perform(Action::RequestReset(scope));
            ui.perform(Action::ConfirmReset);
            assert!(!ui.settings.instant_text);
            assert!(ui.complete());
        }
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn scene_preset_does_not_disable_the_independent_window_animation() {
        let (mut ui, path) = temporary_ui("animation-preset");
        ui.change_setting(SettingChange::TransitionSpeed(2));
        assert!(ui.settings.no_transition_animation);
        assert!(!ui.settings.no_window_animation);
        assert_ne!(ui.settings.transition_speed, 2);
        ui.change_setting(SettingChange::TransitionSpeed(0));
        assert!(!ui.settings.no_transition_animation);
        std::fs::remove_dir_all(path).unwrap();
    }
}
