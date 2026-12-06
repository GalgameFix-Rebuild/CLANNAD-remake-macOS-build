use super::Button;
use super::settings_input::SliderTarget;
use super::{Action, Frame, INK, MUTED, Ui};
use crate::{audio::AudioBus, render::Rect};

#[derive(Clone, Debug)]
pub enum SettingChange {
    FontSize(crate::fonts::FontTarget, f32),
    FontColor(
        crate::fonts::FontTarget,
        crate::fonts::FontColor,
        usize,
        f32,
    ),
    TextSpeed(f32),
    InstantText,
    AutoSpeed(usize),
    TransitionSpeed(usize),
    WindowOpacity(f32),
    ShowDate,
    SkipUnread,
    WheelAdvance,
    ClickSkipTransitions,
    ReduceCpu,
    HdArt,
    OriginalArt(bool),
    Fullscreen(bool),
    NoWindowAnimation,
    AudioVolume(AudioBus, f32),
    AudioEnabled(AudioBus),
    BgmDucking,
    DuckVolume(f32),
    MuteUnfocused,
    ContinueVoice,
    CharacterVolume(usize, f32),
    CharacterEnabled(usize),
}

const SAMPLE: &str = "这条长长的坡道，\n我们一起攀登吧。";
pub(super) const TAB_RAIL: Rect = [110., 174., 1060., 46.];
pub(super) const SETTINGS_TABS: [(usize, &str); 6] = [
    (0, "显示与画面"),
    (5, "文本与字体"),
    (1, "阅读与操作"),
    (2, "声音"),
    (3, "角色语音"),
    (4, "系统"),
];

impl Ui {
    pub(super) fn draw_settings(&mut self, f: &mut Frame) {
        self.draw_settings_tabs(f);
        self.settings_footer(f);
        let start = self.settings_content_start(f);
        if self.paint_settings_outgoing(f) {
            return;
        }
        match self.settings_tab {
            0 => self.draw_display_settings(f),
            1 => self.draw_reading_settings(f),
            2 => self.draw_audio_settings(f),
            3 => self.draw_character_designer(f),
            5 => self.draw_font_settings(f),
            _ => self.draw_system_designer(f),
        }
        self.finish_settings_content(f, start);
    }
    pub(super) fn settings_tab_rect(tab: usize) -> Rect {
        let position = SETTINGS_TABS
            .iter()
            .position(|&(id, _)| id == tab)
            .unwrap_or(0);
        let [x, y, width, height] = TAB_RAIL;
        let cell = width / SETTINGS_TABS.len() as f32;
        [x + position as f32 * cell, y + 2., cell, height - 4.]
    }
    pub(super) fn settings_toggle(
        &mut self,
        f: &mut Frame,
        id: &str,
        x: f32,
        y: f32,
        value: bool,
        change: SettingChange,
    ) {
        self.settings_toggle_at_end(f, id, [x, y, 108., 40.], value, change);
    }
    pub(super) fn settings_toggle_at_end(
        &mut self,
        f: &mut Frame,
        id: &str,
        rect: Rect,
        value: bool,
        change: SettingChange,
    ) {
        self.labeled_settings_toggle(
            f,
            id,
            rect,
            if value { "开启" } else { "关闭" },
            value,
            Action::Setting(change),
        );
    }

    pub(super) fn labeled_settings_toggle(
        &mut self,
        f: &mut Frame,
        id: &str,
        rect: Rect,
        label: &str,
        value: bool,
        action: impl Into<Option<Action>>,
    ) {
        use super::settings_design::color;
        let action = action.into();

        let x = rect[0] + rect[2] - 108.;
        let y = rect[1];
        let (ink, scale, lift) = if action.is_some() {
            self.settings_hover_style(rect)
        } else {
            (MUTED, 1., 0.)
        };
        let track_center = [x + 21., y + 20. - lift];
        f.rect(
            [
                track_center[0] - 18. * scale,
                track_center[1] - 10. * scale,
                36. * scale,
                20. * scale,
            ],
            color(
                if value {
                    [64, 140, 115]
                } else {
                    [119, 160, 139]
                },
                if action.is_none() {
                    0.28
                } else if value {
                    1.
                } else {
                    0.5
                },
            ),
        );
        let q = f.quads.last_mut().unwrap();
        q.rounding = [10. * scale, 0.];
        q.shape = 4.;
        let knob_offset = if value { 8. } else { -8. };
        f.rect(
            [
                track_center[0] + (knob_offset - 7.) * scale,
                track_center[1] - 7. * scale,
                14. * scale,
                14. * scale,
            ],
            color([255, 252, 233], 1.),
        );
        let q = f.quads.last_mut().unwrap();
        q.rounding = [7. * scale, 0.];
        q.shape = 4.;
        let text_width = 58.;
        f.text(
            id,
            label,
            [
                x + 50. + text_width * 0.5 * (scale - 1.),
                y + 9. - lift,
                text_width,
                30.,
            ],
            17.,
            ink,
        );
        f.text.last_mut().unwrap().style.scale = scale;
        if let Some(action) = action {
            self.buttons.push(Button { rect, action });
        }
    }

    fn settings_label(f: &mut Frame, id: &str, label: &str, y: f32) {
        f.text(id, label, [120., y + 6., 245., 36.], 21., INK);
        f.text.last_mut().unwrap().style.weight = glyphon::Weight::SEMIBOLD;
    }
    pub(super) fn settings_slider(
        &mut self,
        f: &mut Frame,
        id: &str,
        rect: Rect,
        target: SliderTarget,
        enabled: bool,
    ) {
        let value = self.slider_value(target);
        self.settings_slider_presented(f, id, rect, target, enabled, value);
    }
    fn draw_display_settings(&mut self, f: &mut Frame) {
        let row_y = |row: u8| 236. + 48. * f32::from(row);
        Self::settings_label(f, "display_mode_label", "画面模式", row_y(0));
        let animated = !self.settings.no_window_animation;
        let selected = usize::from(self.settings.fullscreen);
        let motion = self
            .settings_design
            .display_mode_selection
            .selection_sample(selected, animated);
        self.draw_segmented_choices(
            f,
            "display_mode",
            [375., row_y(0), 216., 40.],
            [
                ("窗口", Action::Setting(SettingChange::Fullscreen(false))),
                ("全屏", Action::Setting(SettingChange::Fullscreen(true))),
            ],
            selected,
            motion,
        );
        let original = self.settings.original_art;
        Self::settings_label(f, "art_style_label", "游戏美术", row_y(1));
        let selected = usize::from(original);
        let motion = self
            .settings_design
            .art_selection
            .selection_sample(selected, animated);
        self.draw_segmented_choices(
            f,
            "art_style",
            [375., row_y(1), 216., 40.],
            [
                ("重绘", Action::Setting(SettingChange::OriginalArt(false))),
                ("原版", Action::Setting(SettingChange::OriginalArt(true))),
            ],
            selected,
            motion,
        );
        if self.artwork.busy() {
            f.text(
                "original_art_status",
                "正在读取原版目录…",
                [605., row_y(1) + 9., 210., 30.],
                16.,
                MUTED,
            );
        }
        Self::settings_label(f, "hd_art_label", "高清素材", row_y(2));
        if cfg!(target_os = "macos") {
            self.draw_hd_import_controls(f, row_y(2), original);
        } else if original {
            f.text.last_mut().unwrap().color = MUTED;
            let enabled = crate::render::hd_art::available() && self.settings.hd_art;
            self.labeled_settings_toggle(
                f,
                "hd_art",
                [375., row_y(2), 108., 40.],
                if enabled { "开启" } else { "关闭" },
                enabled,
                None,
            );
            f.text(
                "hd_art_inactive",
                "仅用于重绘美术",
                [505., row_y(2) + 9., 260., 30.],
                16.,
                MUTED,
            );
        } else {
            let available = crate::render::hd_art::available();
            self.settings_toggle(
                f,
                "hd_art",
                375.,
                row_y(2),
                available && self.settings.hd_art,
                SettingChange::HdArt,
            );
            if !available {
                f.text(
                    "hd_art_missing",
                    "未安装高清包",
                    [505., row_y(2) + 9., 225., 30.],
                    16.,
                    MUTED,
                );
            }
        }
        Self::settings_label(f, "transition_speed_label", "场景转场", row_y(3));
        let selected = if self.settings.no_transition_animation {
            2
        } else {
            self.settings.transition_speed
        };
        let motion = self
            .settings_design
            .transition_selection
            .selection_sample(selected, animated);
        self.draw_segmented_choices(
            f,
            "transition_speed",
            [375., row_y(3), 320., 40.],
            [("正常", 0), ("加快", 1), ("无动画", 2)].map(|(label, speed)| {
                (
                    label,
                    Action::Setting(SettingChange::TransitionSpeed(speed)),
                )
            }),
            selected,
            motion,
        );
        Self::settings_label(f, "window_animation_label", "文本窗与菜单动画", row_y(4));
        self.settings_toggle(
            f,
            "window_animation",
            375.,
            row_y(4),
            !self.settings.no_window_animation,
            SettingChange::NoWindowAnimation,
        );
        Self::settings_label(f, "click_skip_label", "单击跳过转场", row_y(5));
        self.settings_toggle(
            f,
            "click_skip",
            375.,
            row_y(5),
            self.settings.click_skip_transitions,
            SettingChange::ClickSkipTransitions,
        );
        Self::settings_label(f, "window_opacity_label", "对话框不透明度", row_y(6));
        self.settings_slider(
            f,
            "window_opacity",
            [375., row_y(6), 420., 40.],
            SliderTarget::Opacity,
            true,
        );
        Self::settings_label(f, "reduce_cpu_label", "限制帧率（30 FPS）", row_y(7));
        self.settings_toggle(
            f,
            "reduce_cpu",
            375.,
            row_y(7),
            self.settings.reduce_cpu,
            SettingChange::ReduceCpu,
        );
        let preview = [835., 236., 310., 310. * 9. / 16.];
        self.settings_preview(f, "display", preview, false);
        if !self.settings.fullscreen {
            f.text(
                "window_drag_note",
                "拖动窗口边缘即可调整大小",
                [preview[0], preview[1] + preview[3] + 12., preview[2], 30.],
                16.,
                MUTED,
            );
        }
    }
    fn draw_reading_settings(&mut self, f: &mut Frame) {
        Self::settings_label(f, "text_speed_label", "文字速度", 236.);
        self.settings_slider(
            f,
            "text_speed",
            [375., 236., 420., 40.],
            SliderTarget::TextSpeed,
            !self.settings.instant_text,
        );
        Self::settings_label(f, "instant_text_label", "立即显示整句", 286.);
        self.settings_toggle(
            f,
            "instant_text",
            375.,
            286.,
            self.settings.instant_text,
            SettingChange::InstantText,
        );
        Self::settings_label(f, "auto_speed_label", "自动阅读等待", 336.);
        // Display short first while retaining the saved timing values (0 = long, 1 = short).
        let waits = [("较短", 1), ("较长", 0), ("不等待", 2)];
        let selected = waits
            .iter()
            .position(|&(_, speed)| speed == self.settings.auto_speed)
            .unwrap_or(2);
        let motion = self
            .settings_design
            .reading_wait_selection
            .selection_sample(selected, !self.settings.no_window_animation);
        self.draw_segmented_choices(
            f,
            "auto_speed",
            [375., 336., 240., 40.],
            waits.map(|(label, speed)| (label, Action::Setting(SettingChange::AutoSpeed(speed)))),
            selected,
            motion,
        );
        for (row, id, label, value, change) in [
            (
                0,
                "skip_unread",
                "允许快进未读文字",
                self.settings.skip_unread,
                SettingChange::SkipUnread,
            ),
            (
                1,
                "wheel_advance",
                "滚轮向下推进",
                self.settings.wheel_advance,
                SettingChange::WheelAdvance,
            ),
            (
                2,
                "continue_voice",
                "换句时继续配音",
                self.settings.audio.continue_voice,
                SettingChange::ContinueVoice,
            ),
            (
                3,
                "show_date",
                "剧情日期显示",
                self.settings.show_date,
                SettingChange::ShowDate,
            ),
        ] {
            let y = 386. + row as f32 * 50.;
            Self::settings_label(f, &format!("{id}_label"), label, y);
            self.settings_toggle(f, id, 375., y, value, change);
        }
        let skip = self.settings.bindings.get(crate::bindings::Shortcut::Skip);
        f.text(
            "skip_help",
            if skip.is_empty() {
                "快进尚未绑定键位".into()
            } else {
                format!(
                    "按住 {} 快进",
                    skip.iter()
                        .map(|s| crate::bindings::label(s))
                        .collect::<Vec<_>>()
                        .join(" / ")
                )
            },
            [510., 394., 280., 30.],
            18.,
            MUTED,
        );
        f.text(
            "wheel_help",
            match self.settings.bindings.owner("WheelDown") {
                Some((crate::bindings::Shortcut::Advance, _)) => {
                    "控制向下滚动是否推进对话。".into()
                }
                Some((group, _)) => format!("向下滚动可{}", group.title()),
                None => "滚轮向下未绑定".into(),
            },
            [510., 444., 290., 30.],
            18.,
            MUTED,
        );
        self.settings_preview(f, "reading", [835., 236., 310., 250.], true);
        self.button(
            f,
            "preview_replay",
            "重播文字预览",
            [835., 440., 310., 42.],
            Action::ReplayPreview,
            true,
            false,
        );
        f.text(
            "auto_wait_preview",
            format!(
                "此句等待 {:.2} 秒\n有配音时，等待配音结束",
                self.settings
                    .auto_wait_ms(SAMPLE.chars().filter(|c| *c != '\n').count())
                    as f32
                    / 1000.
            ),
            [835., 500., 320., 66.],
            18.,
            MUTED,
        );
    }
    pub(super) fn settings_scene_image(&self, f: &mut Frame, rect: Rect, preview_art: bool) {
        let [x, y, w, h] = rect;
        let scene = if self.title_background() {
            clannad_remake::story::Scene::Hill
        } else {
            super::resource_scene(&self.director.state.resource)
        };
        let texture = if self.title_background() {
            crate::render::scene_texture(scene)
        } else {
            clannad_remake::assets::art(&self.director.state.resource)
                .map(|a| a.texture)
                .unwrap_or_else(|| crate::render::scene_texture(scene))
        };
        match scene {
            clannad_remake::story::Scene::Black => f.rect([x, y, w, h], [0., 0., 0., 1.]),
            clannad_remake::story::Scene::White => f.rect([x, y, w, h], [1., 1., 1., 1.]),
            _ if preview_art && f.original_pack.is_some() => {
                let resource = if self.title_background() {
                    "BG011"
                } else {
                    &self.director.state.resource
                };
                f.rect(rect, [0., 0., 0., 1.]);
                f.picture_in(resource, texture, rect, [16., 9.], 1.);
            }
            _ => {
                f.image(rect, texture, 1.);
                let visible = (h / (w * 9. / 16.)).min(1.);
                f.quads.last_mut().unwrap().uv = [0., (1. - visible) / 2., 1., visible];
            }
        }
    }
    pub(super) fn settings_preview(&self, f: &mut Frame, id: &str, rect: Rect, animated: bool) {
        let [x, y, w, _] = rect;
        let h = w * 9. / 16.;
        // Preserve the scene's aspect ratio; the lower reading band uses the
        // same colors, opacity and soft edge as the actual story window.
        self.settings_scene_image(f, [x, y, w, h], id == "display");
        let blocks = super::text::language_blocks(
            SAMPLE,
            "この長い坂道を、\n一緒に登っていこう。",
            self.settings.text_mode,
            [x + 16., y + 46., w - 32., h - 56.],
            22.,
            1, &self.font_preferences,
        );
        // Anchor the speaker badge to the actual text, including bilingual
        // layouts, instead of leaving it at a fixed height over a short line.
        let text_y = blocks[0].rect[1];
        let name_y = text_y - 31.;
        let band_y = text_y - 7.;
        let alpha = self.settings.window_opacity;
        f.vertical_gradient(
            [x, band_y - 16., w, 16.],
            [0.025, 0.065, 0.14, 0.],
            [0.025, 0.065, 0.14, alpha],
        );
        f.rect([x, band_y, w, y + h - band_y], [0.025, 0.065, 0.14, alpha]);
        f.rect([x + 10., name_y - 1., 48., 28.], [0.04, 0.10, 0.21, alpha]);
        let border = self.menu_accent(0.3);
        for edge in [
            [x, y, w, 1.],
            [x, y + h - 1., w, 1.],
            [x, y, 1., h],
            [x + w - 1., y, 1., h],
        ] {
            f.rect(edge, border);
        }
        f.game_text(
            format!("{id}_preview_name"),
            "渚",
            [x + 16., name_y, 36., 27.],
            18.,
            [223, 235, 255, 255],
        );
        let visible = (animated && !self.settings.instant_text).then_some(
            (self.settings_preview_started.elapsed().as_secs_f32() * self.settings.text_speed)
                as usize,
        );
        super::text::draw_blocks(
            f,
            &format!("{id}_preview_text"),
            &blocks,
            visible,
            [242, 246, 254, 255],
        );
    }
    fn draw_audio_settings(&mut self, f: &mut Frame) {
        for (i, bus) in AudioBus::ALL.into_iter().enumerate() {
            let y = if i == 0 {
                236.
            } else {
                290. + (i - 1) as f32 * 46.
            };
            f.text(
                format!("audio_label{i}"),
                bus.label(),
                [120., y + 6., 186., 32.],
                22.,
                INK,
            );
            self.settings_slider(
                f,
                &format!("audio_volume{i}"),
                [310., y, 370., 40.],
                SliderTarget::Audio(bus),
                true,
            );
            self.settings_toggle(
                f,
                &format!("audio_enabled{i}"),
                700.,
                y,
                self.settings.audio.enabled[i],
                SettingChange::AudioEnabled(bus),
            );
        }
        f.rect([120., 281., 688., 1.], [0.40, 0.48, 0.43, 0.3]);
        f.text(
            "ducking_label",
            "配音时降低音乐",
            [120., 542., 245., 34.],
            22.,
            INK,
        );
        self.settings_toggle(
            f,
            "bgm_ducking",
            355.,
            536.,
            self.settings.audio.bgm_ducking,
            SettingChange::BgmDucking,
        );
        self.settings_slider(
            f,
            "duck_volume",
            [480., 536., 328., 40.],
            SliderTarget::Duck,
            self.settings.audio.bgm_ducking,
        );
        f.text(
            "duck_help",
            "比例为降低后保留的音量；例如 75% 表示降低四分之一。",
            [120., 581., 710., 28.],
            18.,
            MUTED,
        );
        self.draw_audio_preview_controls(f);
    }
}
