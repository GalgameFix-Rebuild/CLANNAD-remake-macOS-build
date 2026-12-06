use super::{Action, Signal, Ui, View, settings::SettingChange};
use crate::settings;
use clannad_remake::direction::Gate;
use std::time::Instant;

impl Ui {
    pub(super) fn change_setting(&mut self, change: SettingChange) -> Signal {
        use SettingChange::*;
        let font_color = matches!(change, FontColor(..) | FontSize(..));
        let keep_revealed = matches!(change, TextSpeed(_) | InstantText) && self.complete();
        let mut window_changed = false;
        match change {
            FontSize(target, delta) => {
                let value = self.font_preferences.size(target) + delta;
                self.font_preferences.set_size(target, value);
                self.font_preview_target = Some(target);
            }
            FontColor(target, kind, channel, delta) => {
                let mut color = self.font_preferences.color(target, kind);
                if let Some(value) = color.get_mut(channel) {
                    *value = (f32::from(*value) + delta).round().clamp(0., 255.) as u8;
                }
                self.font_preferences.set_color(target, kind, color);
            }
            TextSpeed(delta) => self.settings.text_speed += delta,
            InstantText => self.settings.instant_text = !self.settings.instant_text,
            AutoSpeed(speed) => self.settings.auto_speed = speed.min(2),
            TransitionSpeed(speed) => {
                self.settings.transition_speed = speed.min(1);
                self.settings.no_transition_animation = speed >= 2;
            }
            WindowOpacity(delta) => self.settings.window_opacity += delta,
            ShowDate => self.settings.show_date = !self.settings.show_date,
            SkipUnread => self.settings.skip_unread = !self.settings.skip_unread,
            WheelAdvance => self.settings.wheel_advance = !self.settings.wheel_advance,
            ClickSkipTransitions => {
                self.settings.click_skip_transitions = !self.settings.click_skip_transitions
            }
            ReduceCpu => self.settings.reduce_cpu = !self.settings.reduce_cpu,
            OriginalArt(true) => {
                self.select_original_art(true);
                return Signal::None;
            }
            OriginalArt(false) => self.cancel_artwork_selection(),
            HdArt => {
                if self.settings.original_art {
                    return Signal::None;
                }
                if !crate::render::hd_art::available() {
                    if cfg!(target_os = "macos") {
                        self.notify("请下载官方高清素材 ZIP，再点击选择资源包");
                    } else {
                        self.notify("请到游戏发布页下载高清素材包，解压到 assets 后重启游戏");
                    }
                    return Signal::None;
                }
                self.settings.hd_art = !self.settings.hd_art;
            }
            NoWindowAnimation => {
                self.settings.no_window_animation = !self.settings.no_window_animation
            }
            Fullscreen(enabled) => {
                self.settings.fullscreen = enabled;
                window_changed = true;
            }
            AudioVolume(bus, delta) => self.settings.audio.volumes[bus.index()] += delta,
            AudioEnabled(bus) => {
                let enabled = &mut self.settings.audio.enabled[bus.index()];
                *enabled = !*enabled;
            }
            BgmDucking => self.settings.audio.bgm_ducking = !self.settings.audio.bgm_ducking,
            DuckVolume(delta) => self.settings.audio.bgm_duck_volume += delta,
            MuteUnfocused => {
                self.settings.audio.mute_unfocused = !self.settings.audio.mute_unfocused
            }
            ContinueVoice => {
                self.settings.audio.continue_voice = !self.settings.audio.continue_voice
            }
            CharacterVolume(character, delta) => {
                if let Some(volume) = self.settings.audio.character_volumes.get_mut(character) {
                    *volume += delta;
                }
            }
            CharacterEnabled(character) => {
                if let Some(enabled) = self.settings.audio.character_enabled.get_mut(character) {
                    *enabled = !*enabled;
                }
            }
        }
        self.settings_preview_started = Instant::now();
        self.settings.normalize();
        if font_color {
            if self.panel.dragging.is_none() {
                self.save_font_preferences();
            }
            return Signal::None;
        }
        self.apply_settings();
        if keep_revealed {
            self.reveal_all = true;
        }
        if self.panel.dragging.is_none() {
            self.save_settings();
        }
        if window_changed {
            Signal::ApplyWindowSettings
        } else {
            Signal::None
        }
    }

    pub(super) fn apply_settings(&mut self) {
        self.speed = self.settings.text_speed;
        self.audio.apply_settings(&self.settings.audio);
        self.director.set_visual_preferences(
            self.settings.transition_speed,
            self.settings.no_transition_animation,
            self.settings.no_window_animation,
        );
    }

    pub(crate) fn save_settings(&mut self) {
        if let Err(error) = self.settings.save(&self.settings_path) {
            self.notify(format!("设置已应用，但保存失败：{error}"));
        }
    }

    pub(super) fn voice_preview_id(&self, character: usize) -> Option<String> {
        crate::audio::voice_preview_id(character).map(str::to_owned)
    }

    pub fn is_fast_forwarding(&self) -> bool {
        self.view == View::Play && !self.skip_blocked && (self.skipping || self.skip_held)
    }

    pub fn set_skip_held(&mut self, held: bool) {
        if held != self.skip_held {
            self.skip_blocked = false;
        }
        self.skip_held = held;
        if held {
            self.automatic = false;
        }
    }

    pub(super) fn stop_skipping(&mut self) {
        self.inputs.held.clear();
        self.skipping = false;
        self.skip_held = false;
        self.skip_blocked = false;
    }

    pub(super) fn record_read(&mut self) {
        if self.view == View::Play
            && !self.review_mode
            && self.director.is_message()
            && self.complete()
        {
            self.read_dirty |= self
                .read_progress
                .nodes
                .insert(self.engine.node().id.clone());
        }
    }

    pub fn flush_read_progress(&mut self) {
        if self.read_dirty {
            match settings::write_json(&self.read_progress_path, &self.read_progress) {
                Ok(()) => self.read_dirty = false,
                Err(error) => eprintln!("无法保存已读记录：{error}"),
            }
        }
    }

    pub(super) fn update_skipping(&mut self) {
        if self.director.state.effects.true_credits.is_some() || self.director.state.effects.movie.as_ref().is_some_and(|m| m.resource == "SZZC") { return; }
        if !self.is_fast_forwarding() {
            return;
        }
        match self.director.gate {
            Gate::Message => {
                if !self.settings.skip_unread
                    && !self.read_progress.nodes.contains(&self.engine.node().id)
                {
                    self.skipping = false;
                    self.skip_blocked = true;
                    self.notify("已到未读文本，快进已停止");
                } else {
                    self.reveal_all = true;
                    self.perform(Action::Advance);
                }
            }
            Gate::Time {
                interruptible: true,
                ..
            } => {
                let cues = self.director.advance();
                self.apply_cues(cues);
            }
            Gate::Choice | Gate::Finished => {
                self.skipping = false;
                self.skip_blocked = true;
            }
            _ => {}
        }
    }

    pub fn wheel(&mut self, y: f32) -> Signal {
        if self.hd_import.help || y == 0. {
            return Signal::None;
        }
        if self.view == View::Timeline {
            self.timeline.wheel(y,self.cursor);
            return Signal::None;
        }
        if self.view == View::Continue {
            return self.review_wheel(y);
        }
        if self.view == View::CgGallery {
            self.gallery_wheel(y);
            return Signal::None;
        }
        if self.view == View::MusicRoom {
            self.scroll_music(if y > 0. { -3 } else { 3 });
            return Signal::None;
        }
        if self.view == View::Achievements {
            self.achievement_wheel(y);
            return Signal::None;
        }
        let input = if y > 0. { "WheelUp" } else { "WheelDown" };
        if self.inputs.edit.is_some() {
            return self.perform(Action::Binding(super::BindingAction::Input(input.into())));
        }
        if matches!(self.view, View::Fonts | View::Settings) && self.font_dropdown.is_some() {
            if self.pointer_in_font_list() {
                self.perform(Action::FontDropdownScroll(if y > 0. { -1 } else { 1 }));
            }
        } else if self.view == View::Settings
            && self.settings_tab == 3
            && self.panel.reset.is_none()
            && self.menu.pointer_ready()
        {
            self.perform(Action::ScrollVoice(if y > 0. { -38. } else { 38. }));
        } else if self.view == View::History {
            self.perform(Action::Scroll(if y > 0. { -52 } else { 52 }));
        } else if self.view == View::Play {
            if let Some(action) = self.mapped_action(input) {
                return self.perform(action);
            }
        }
        Signal::None
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::temporary_ui;
    use super::*;
    use crate::audio::AudioBus;
    use clannad_remake::direction::Barrier;

    #[test]
    fn changes_persist_and_reset_covers_all_settings_and_both_fonts() {
        let (mut ui, path) = temporary_ui("full-settings");
        ui.perform(Action::Setting(SettingChange::TextSpeed(15.)));
        ui.perform(Action::Setting(SettingChange::AudioVolume(
            AudioBus::System,
            -0.1,
        )));
        ui.perform(Action::Setting(SettingChange::AutoSpeed(2)));
        ui.perform(Action::Setting(SettingChange::WheelAdvance));
        ui.perform(Action::Setting(SettingChange::CharacterEnabled(0)));
        assert_eq!(Ui::new(path.clone()).unwrap().settings, ui.settings);
        ui.perform(Action::ResetSettings);
        assert_eq!(ui.settings, crate::settings::Settings::default());
        assert_eq!(Ui::new(path.clone()).unwrap().settings, ui.settings);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn unread_skip_stops_without_advancing_and_read_progress_survives_restart() {
        let (mut ui, path) = temporary_ui("read-progress");
        ui.perform(Action::Start(false));
        ui.director.seek("hill.question").unwrap();
        ui.engine.seek("hill.question").unwrap();
        ui.line_changed();
        ui.set_skip_held(true);
        ui.update_skipping();
        assert_eq!(ui.engine.node().id, "hill.question");
        assert!(ui.skip_blocked);
        ui.reveal_all = true;
        ui.record_read();
        ui.flush_read_progress();
        let mut reopened = Ui::new(path.clone()).unwrap();
        assert!(reopened.read_progress.nodes.contains("hill.question"));
        reopened.perform(Action::Jump("hill.question".into()));
        reopened.set_skip_held(true);
        reopened.update_skipping();
        assert_ne!(reopened.engine.node().id, "hill.question");
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn display_and_wheel_preferences_change_the_actual_reading_frame_and_input() {
        let (mut ui, path) = temporary_ui("display-input-settings");
        ui.perform(Action::Jump("chapter1.00700".into()));
        ui.director.now_ms += 500;
        assert!(ui.frame().text.iter().any(|text| text.id == "chapter"));
        ui.change_setting(SettingChange::ShowDate);
        ui.change_setting(SettingChange::WindowOpacity(-0.5));
        let frame = ui.frame();
        assert!(!frame.text.iter().any(|text| text.id == "chapter"));
        let band = frame
            .quads
            .iter()
            .find(|quad| quad.rect == [0., 572., 1280., 148.])
            .unwrap();
        assert!((band.tint[3] - 0.36).abs() < 0.001);
        ui.settings.wheel_advance = false;
        ui.wheel(-1.);
        assert_eq!(ui.engine.node().id, "chapter1.00700");
        ui.settings.wheel_advance = true;
        ui.wheel(-1.);
        assert_ne!(ui.engine.node().id, "chapter1.00700");
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn auto_wait_starts_after_reveal_and_skip_respects_forced_waits() {
        let (mut ui, _) = temporary_ui("auto-and-skip-waits");
        ui.perform(Action::Jump("hill.question".into()));
        ui.settings.auto_speed = 2;
        ui.automatic = true;
        ui.update();
        assert_eq!(ui.engine.node().id, "hill.question");
        ui.last_tick = Instant::now() - std::time::Duration::from_millis(110);
        ui.update();
        assert_ne!(ui.engine.node().id, "hill.question");
        ui.perform(Action::Jump("hill.question".into()));
        let now = ui.director.now_ms;
        ui.director.gate = Gate::Time {
            until_ms: now + 6000,
            interruptible: false,
            barrier: Barrier::Wait,
        };
        ui.set_skip_held(true);
        ui.update_skipping();
        assert!(matches!(
            ui.director.gate,
            Gate::Time {
                interruptible: false,
                ..
            }
        ));
        ui.director.gate = Gate::Time {
            until_ms: now + 6000,
            interruptible: true,
            barrier: Barrier::Wait,
        };
        ui.update_skipping();
        assert_eq!(ui.director.now_ms, now);
        assert_ne!(ui.engine.node().id, "hill.question");
    }

    #[test]
    fn changing_text_preferences_keeps_an_already_visible_sentence_revealed() {
        let (mut ui, path) = temporary_ui("preserve-revealed-text");
        ui.perform(Action::Jump("hill.question".into()));
        ui.reveal_all = false;
        ui.director.now_ms = ui.director.state.message_started_ms + 1000;
        assert!(ui.complete());
        ui.perform(Action::Open(View::Settings));
        ui.change_setting(SettingChange::TextSpeed(-17.));
        assert!(ui.reveal_all && ui.complete());
        ui.reveal_all = false;
        ui.settings.instant_text = true;
        ui.change_setting(SettingChange::InstantText);
        assert!(ui.reveal_all && ui.complete());
        std::fs::remove_dir_all(path).unwrap();
    }
}
