use super::settings_input::{SliderHit, SliderTarget};
use super::{Action, Frame, INK, MUTED, Ui};
use super::{Button, contains};
use crate::{audio::AudioBus, render::Rect};

#[derive(Clone, Debug)]
pub enum SettingChange {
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
    Fullscreen(bool),
    NoWindowAnimation,
    AudioVolume(AudioBus, f32),
    AudioEnabled(AudioBus),
    BgmDucking,
    DuckVolume(f32),
    MuteUnfocused,
    ContinueVoice,
    KeepDeviceAlive,
    CharacterVolume(usize, f32),
    CharacterEnabled(usize),
}

const SAMPLE: &str = "这条长长的坡道，\n我们一起攀登吧。";

impl Ui {
    pub(super) fn draw_settings(&mut self, f: &mut Frame) {
        f.rect(
            [71., 174., 1138., 45.],
            super::settings_design::color([245, 250, 244], 0.18),
        );
        f.rect(
            [71., 219., 1138., 1.],
            super::settings_design::color([32, 105, 81], 0.22),
        );
        for (position, (index, label)) in [
            (0, "显示与画面"),
            (5, "文本与字体"),
            (1, "阅读与操作"),
            (2, "声音"),
            (3, "角色语音"),
            (4, "系统"),
        ]
        .into_iter()
        .enumerate()
        {
            self.settings_choice(
                f,
                &format!("settings_tab{index}"),
                label,
                [115. + position as f32 * 175., 176., 160., 42.],
                Action::SettingsTab(index),
                self.settings_tab == index,
                true,
            );
        }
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
        let position = [0, 5, 1, 2, 3, 4]
            .iter()
            .position(|&id| id == tab)
            .unwrap_or(0);
        [115. + position as f32 * 175., 176., 160., 42.]
    }
    pub(super) fn settings_choice(
        &mut self,
        f: &mut Frame,
        id: &str,
        label: &str,
        rect: Rect,
        action: Action,
        selected: bool,
        enabled: bool,
    ) {
        self.button(f, id, label, rect, action, enabled, false);
        if selected {
            f.rect(rect, self.menu_control(true));
            f.rect(
                [rect[0], rect[1] + rect[3] - 3., rect[2], 3.],
                self.menu_accent(0.9),
            );
            if enabled {
                let text = f.text.last_mut().unwrap();
                text.color = super::settings_design::ACCENT;
                text.style.weight = glyphon::Weight::BOLD;
            }
        }
    }
    pub(super) fn settings_check(
        &mut self,
        f: &mut Frame,
        id: &str,
        label: &str,
        rect: Rect,
        value: bool,
        action: Action,
    ) {
        let [x, y, w, h] = rect;
        let hover = contains(rect, self.menu.local_point(false, self.cursor));
        f.rect(
            rect,
            if value {
                self.menu_control(true)
            } else {
                self.menu_control(false)
            },
        );
        f.rect(
            [x + 10., y + 11., 18., 18.],
            if value {
                super::settings_design::color([40, 119, 91], 1.)
            } else {
                super::settings_design::color([100, 147, 126], 1.)
            },
        );
        if !value {
            f.rect([x + 12., y + 13., 14., 14.], [0.96, 0.95, 0.91, 1.]);
        } else {
            f.text(
                format!("{id}_check"),
                "✓",
                [x + 10., y + 6., 22., 27.],
                18.,
                [255, 255, 255, 255],
            );
        }
        f.text(
            id,
            label,
            [x + 38., y + 6., w - 42., h - 6.],
            20.,
            if hover {
                super::settings_design::ACCENT
            } else {
                INK
            },
        );
        f.text.last_mut().unwrap().style.weight = glyphon::Weight::MEDIUM;
        self.buttons.push(Button { rect, action });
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
        let rect = [x, y, 108., 40.];
        let hover = contains(rect, self.menu.local_point(false, self.cursor));
        if hover {
            f.rect(rect, super::settings_design::control(false));
        }
        f.rect(
            [x + 3., y + 10., 36., 20.],
            super::settings_design::color(
                if value {
                    [64, 140, 115]
                } else {
                    [119, 160, 139]
                },
                if value { 1. } else { 0.5 },
            ),
        );
        let q = f.quads.last_mut().unwrap();
        q.rounding = [10., 0.];
        q.shape = 4.;
        f.rect(
            [x + 6. + if value { 16. } else { 0. }, y + 13., 14., 14.],
            super::settings_design::color([255, 252, 233], 1.),
        );
        let q = f.quads.last_mut().unwrap();
        q.rounding = [7., 0.];
        q.shape = 4.;
        f.text(
            id,
            if value { "开启" } else { "关闭" },
            [x + 50., y + 9., 58., 30.],
            17.,
            super::settings_design::INK,
        );
        self.buttons.push(Button {
            rect,
            action: Action::Setting(change),
        });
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
    pub(super) fn settings_slider_presented(
        &mut self,
        f: &mut Frame,
        id: &str,
        rect: Rect,
        target: SliderTarget,
        enabled: bool,
        displayed: f32,
    ) {
        let [x, y, w, h] = rect;
        let value = self.slider_value(target);
        let (min, max, step) = Self::slider_range(target);
        let displayed = displayed.clamp(min, max);
        let ratio = (displayed - min) / (max - min);
        self.button(
            f,
            &format!("{id}_minus"),
            "−",
            [x, y, 36., h],
            Action::Setting(Self::slider_change(target, -step)),
            enabled && value > min,
            false,
        );
        self.button(
            f,
            &format!("{id}_plus"),
            "＋",
            [x + w - 36., y, 36., h],
            Action::Setting(Self::slider_change(target, step)),
            enabled && value < max,
            false,
        );
        let track = [x + 44., y, w - 174., h];
        let color = if enabled {
            self.menu_accent(0.9)
        } else {
            [0.57, 0.60, 0.57, 0.6]
        };
        f.rect(
            [track[0] + 8., y + 18., track[2] - 16., 5.],
            [0.40, 0.48, 0.43, 0.25],
        );
        f.rect(
            [track[0] + 8., y + 18., (track[2] - 16.) * ratio, 5.],
            color,
        );
        f.rect(
            [
                track[0] + 8. + (track[2] - 16.) * ratio - 5.,
                y + 11.,
                10.,
                20.,
            ],
            color,
        );
        let label = if target == SliderTarget::TextSpeed {
            format!("{}字/秒", displayed.round() as u32)
        } else {
            format!("{}%", (displayed * 100.).round() as u32)
        };
        f.styled_text(
            format!("{id}_value"),
            label,
            [x + w - 123., y + 6., 82., h - 6.],
            20.,
            if enabled { INK } else { MUTED },
            crate::render::TextStyle {
                centered: true,
                ..Default::default()
            },
        );
        if enabled {
            self.panel.sliders.push(SliderHit {
                rect: track,
                target,
            });
            self.buttons.push(Button {
                rect: track,
                action: Action::Slider(target),
            });
        }
    }
    fn draw_display_settings(&mut self, f: &mut Frame) {
        Self::settings_label(f, "display_mode_label", "画面模式", 236.);
        for (i, label) in ["窗口", "全屏"].into_iter().enumerate() {
            self.settings_choice(
                f,
                &format!("display_mode{i}"),
                label,
                [375. + i as f32 * 150., 236., 135., 40.],
                Action::Setting(SettingChange::Fullscreen(i == 1)),
                self.settings.fullscreen == (i == 1),
                true,
            );
        }
        Self::settings_label(f, "transition_speed_label", "场景转场", 296.);
        let selected = if self.settings.no_transition_animation {
            2
        } else {
            self.settings.transition_speed
        };
        for (i, label) in ["正常", "加快", "无动画"].into_iter().enumerate() {
            self.settings_choice(
                f,
                &format!("transition_speed{i}"),
                label,
                [375. + i as f32 * 140., 296., 128., 40.],
                Action::Setting(SettingChange::TransitionSpeed(i)),
                selected == i,
                true,
            );
        }
        Self::settings_label(f, "window_animation_label", "文本窗与菜单动画", 356.);
        self.settings_toggle(
            f,
            "window_animation",
            375.,
            356.,
            !self.settings.no_window_animation,
            SettingChange::NoWindowAnimation,
        );
        Self::settings_label(f, "click_skip_label", "单击跳过转场", 416.);
        self.settings_toggle(
            f,
            "click_skip",
            375.,
            416.,
            self.settings.click_skip_transitions,
            SettingChange::ClickSkipTransitions,
        );
        Self::settings_label(f, "window_opacity_label", "对话框不透明度", 476.);
        self.settings_slider(
            f,
            "window_opacity",
            [375., 476., 420., 40.],
            SliderTarget::Opacity,
            true,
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
        for (i, label) in ["较长", "较短", "无额外等待"].into_iter().enumerate() {
            self.settings_choice(
                f,
                &format!("auto_speed{i}"),
                label,
                [375. + i as f32 * 140., 336., 130., 40.],
                Action::Setting(SettingChange::AutoSpeed(i)),
                self.settings.auto_speed == i,
                true,
            );
        }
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
        f.text(
            "skip_help",
            "按住 Ctrl 快进",
            [510., 394., 280., 30.],
            18.,
            MUTED,
        );
        f.text(
            "wheel_help",
            "向上滚动回看上一句",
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
    pub(super) fn settings_preview(&self, f: &mut Frame, id: &str, rect: Rect, animated: bool) {
        let [x, y, w, _] = rect;
        let h = w * 9. / 16.;
        // Preserve the scene's aspect ratio; the lower reading band uses the
        // same colors, opacity and soft edge as the actual story window.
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
            _ => f.image([x, y, w, h], texture, 1.),
        }
        let blocks = super::text::language_blocks(
            SAMPLE,
            "この長い坂道を、\n一緒に登っていこう。",
            self.settings.text_mode,
            [x + 16., y + 46., w - 32., h - 56.],
            22.,
            1,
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
        f.text(
            "audition_heading",
            "试听与后台声音",
            [850., 236., 300., 36.],
            23.,
            INK,
        );
        for (i, label) in ["试听音乐", "试听语音", "音乐与语音一起试听"]
            .into_iter()
            .enumerate()
        {
            self.button(
                f,
                &format!("audio_preview{i}"),
                label,
                [850., 282. + i as f32 * 46., 295., 40.],
                Action::AudioPreview(i),
                true,
                false,
            );
        }
        self.button(
            f,
            "audio_preview_stop",
            if self.audio.preview_active() {
                "正在试听 · 停止"
            } else {
                "停止试听"
            },
            [850., 420., 295., 40.],
            Action::AudioPreview(3),
            self.audio.preview_active(),
            false,
        );
        self.settings_check(
            f,
            "mute_unfocused",
            "切换窗口时静音",
            [850., 480., 295., 40.],
            self.settings.audio.mute_unfocused,
            Action::Setting(SettingChange::MuteUnfocused),
        );
        let note = if !self.settings.audio.enabled[0] || self.settings.audio.volumes[0] <= 0. {
            "总音量已静音，请先开启。"
        } else {
            "试听最多 20 秒，可随时停止。"
        };
        f.text(
            "audio_help",
            format!("{note}\n影片音量为后续内容预设。"),
            [850., 539., 300., 66.],
            18.,
            MUTED,
        );
    }
}
