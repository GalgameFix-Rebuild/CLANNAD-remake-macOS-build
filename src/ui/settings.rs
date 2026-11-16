use super::settings_input::{ResetScope, SliderHit, SliderTarget};
use super::{Action, Frame, INK, MUTED, ROSE, Ui};
use super::{Button, contains};
use crate::{
    audio::{AudioBus, VOICE_CHARACTERS},
    render::Rect,
    settings::WINDOW_SIZES,
};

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
    WindowSize(usize),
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

const VOICE_PAGE_SIZE: usize = 5;
const SAMPLE: &str = "这条长长的坡道，\n我们一起攀登吧。";

impl Ui {
    pub(super) fn draw_settings(&mut self, f: &mut Frame) {
        for (position, (index, label)) in [
            (0, "显示"),
            (5, "文本与字体"),
            (1, "阅读"),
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
        f.rect([115., 614., 1045., 1.], [0.40, 0.48, 0.43, 0.25]);
        f.text(
            "settings_saved_note",
            "自动保存　·　Tab 切换焦点　方向键调整　Esc 返回",
            [120., 628., 790., 30.],
            18.,
            MUTED,
        );
        self.button(
            f,
            "settings_page_reset",
            "恢复本页默认",
            [940., 621., 220., 38.],
            Action::RequestReset(ResetScope::Page(self.settings_tab)),
            true,
            false,
        );
        match self.settings_tab {
            0 => self.draw_display_settings(f),
            1 => self.draw_reading_settings(f),
            2 => self.draw_audio_settings(f),
            3 => self.draw_character_settings(f),
            5 => self.draw_font_settings(f),
            _ => self.draw_system_settings(f),
        }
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
        if selected {
            f.rect(rect, self.menu_control(true));
            f.rect(
                [rect[0], rect[1] + rect[3] - 3., rect[2], 3.],
                self.menu_accent(0.9),
            );
        }
        self.button(f, id, label, rect, action, enabled, false);
        if selected && enabled {
            f.text.last_mut().unwrap().color = ROSE;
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
        let hover = contains(
            rect,
            (self.cursor.0 - self.menu.offset(false), self.cursor.1),
        );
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
                [0.08, 0.23, 0.36, 1.]
            } else {
                [0.43, 0.49, 0.45, 1.]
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
            if hover { ROSE } else { INK },
        );
        f.text.last_mut().unwrap().style.weight = glyphon::Weight::MEDIUM;
        self.buttons.push(Button { rect, action });
    }
    fn settings_toggle(
        &mut self,
        f: &mut Frame,
        id: &str,
        x: f32,
        y: f32,
        value: bool,
        change: SettingChange,
    ) {
        self.settings_check(
            f,
            id,
            if value { "开启" } else { "关闭" },
            [x, y, 108., 40.],
            value,
            Action::Setting(change),
        );
    }
    fn settings_label(f: &mut Frame, id: &str, label: &str, y: f32) {
        f.text(id, label, [120., y + 6., 245., 36.], 22., INK);
    }
    fn settings_slider(
        &mut self,
        f: &mut Frame,
        id: &str,
        rect: Rect,
        target: SliderTarget,
        enabled: bool,
    ) {
        let [x, y, w, h] = rect;
        let value = self.slider_value(target);
        let (min, max, step) = Self::slider_range(target);
        let ratio = (value - min) / (max - min);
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
            format!("{}字/秒", value.round() as u32)
        } else {
            format!("{}%", (value * 100.).round() as u32)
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
        Self::settings_label(f, "display_size_label", "窗口大小", 286.);
        for (i, (w, _h)) in WINDOW_SIZES.into_iter().enumerate() {
            self.settings_choice(
                f,
                &format!("display_size{i}"),
                &format!("{w}"),
                [375. + i as f32 * 105., 286., 95., 40.],
                Action::Setting(SettingChange::WindowSize(i)),
                self.settings.window_size == i,
                !self.settings.fullscreen,
            );
        }
        Self::settings_label(f, "transition_speed_label", "场景转场", 336.);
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
                [375. + i as f32 * 140., 336., 128., 40.],
                Action::Setting(SettingChange::TransitionSpeed(i)),
                selected == i,
                true,
            );
        }
        Self::settings_label(f, "window_animation_label", "文本窗与菜单动画", 386.);
        self.settings_toggle(
            f,
            "window_animation",
            375.,
            386.,
            !self.settings.no_window_animation,
            SettingChange::NoWindowAnimation,
        );
        Self::settings_label(f, "click_skip_label", "单击跳过转场", 436.);
        self.settings_toggle(
            f,
            "click_skip",
            375.,
            436.,
            self.settings.click_skip_transitions,
            SettingChange::ClickSkipTransitions,
        );
        Self::settings_label(f, "window_opacity_label", "对话框不透明度", 486.);
        self.settings_slider(
            f,
            "window_opacity",
            [375., 486., 420., 40.],
            SliderTarget::Opacity,
            true,
        );
        self.settings_preview(f, "display", [835., 236., 310., 250.], false);
        f.text(
            "opacity_help",
            "0% 透明　　100% 不透明",
            [835., 444., 315., 32.],
            18.,
            MUTED,
        );
        let (w, h) = WINDOW_SIZES[self.settings.window_size];
        f.text(
            "window_size_note",
            if self.settings.fullscreen {
                "全屏时窗口大小不可调".into()
            } else {
                format!("窗口 {w} × {h} · 16:9")
            },
            [835., 494., 320., 35.],
            18.,
            MUTED,
        );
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
        let band_y = y + h - 118.;
        let alpha = self.settings.window_opacity;
        f.vertical_gradient(
            [x, band_y - 22., w, 22.],
            [0.025, 0.065, 0.14, 0.],
            [0.025, 0.065, 0.14, alpha],
        );
        f.rect([x, band_y, w, 118.], [0.025, 0.065, 0.14, alpha]);
        f.rect([x + 12., band_y - 27., 80., 27.], [0.04, 0.10, 0.21, alpha]);
        f.game_text(
            format!("{id}_preview_name"),
            "渚",
            [x + 20., band_y - 26., 65., 28.],
            19.,
            [223, 235, 255, 255],
        );
        let blocks = super::text::language_blocks(
            SAMPLE,
            "この長い坂道を、\n一緒に登っていこう。",
            self.settings.text_mode,
            [x + 16., band_y + 8., w - 32., 102.],
            22.,
            1,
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
    fn draw_character_settings(&mut self, f: &mut Frame) {
        for (id, label, x, w) in [
            ("name", "角色", 130., 240.),
            ("volume", "相对配音音量", 393., 350.),
            ("enabled", "配音", 805., 150.),
            ("preview", "试听", 995., 140.),
        ] {
            f.text(
                format!("character_heading_{id}"),
                label,
                [x, 236., w, 31.],
                20.,
                MUTED,
            );
        }
        let pages = VOICE_CHARACTERS.len().div_ceil(VOICE_PAGE_SIZE);
        let start = self.settings_voice_page * VOICE_PAGE_SIZE;
        for (row, c) in VOICE_CHARACTERS
            .iter()
            .skip(start)
            .take(VOICE_PAGE_SIZE)
            .enumerate()
        {
            let i = usize::from(c.code);
            let y = 275. + row as f32 * 58.;
            if row % 2 == 0 {
                f.rect([120., y, 1025., 53.], [0.76, 0.82, 0.76, 0.22]);
            }
            f.text(
                format!("character_name{i}"),
                c.name,
                [135., y + 9., 235., 35.],
                22.,
                INK,
            );
            self.settings_slider(
                f,
                &format!("character_volume{i}"),
                [380., y + 5., 390., 40.],
                SliderTarget::Character(i),
                true,
            );
            self.settings_toggle(
                f,
                &format!("character_enabled{i}"),
                805.,
                y + 5.,
                self.settings.audio.character_enabled[i],
                SettingChange::CharacterEnabled(i),
            );
            let available = self.voice_preview_id(i).is_some();
            let audible = self.settings.audio.voice_gain(i as u8, true) > 0.;
            let playing = self.audio.previewing_character(i);
            self.button(
                f,
                &format!("character_preview{i}"),
                if playing {
                    "停止"
                } else if !available {
                    "无样本"
                } else if audible {
                    "试听"
                } else {
                    "已静音"
                },
                [995., y + 5., 130., 40.],
                Action::VoicePreview(i),
                playing || available && audible,
                false,
            );
        }
        self.button(
            f,
            "character_previous",
            "上一页",
            [120., 574., 160., 36.],
            Action::VoicePage(-1),
            self.settings_voice_page > 0,
            false,
        );
        f.text(
            "character_page",
            format!("{} / {pages}", self.settings_voice_page + 1),
            [600., 578., 110., 30.],
            20.,
            MUTED,
        );
        self.button(
            f,
            "character_next",
            "下一页",
            [985., 574., 160., 36.],
            Action::VoicePage(1),
            self.settings_voice_page + 1 < pages,
            false,
        );
    }
    fn draw_system_settings(&mut self, f: &mut Frame) {
        f.text(
            "system_heading",
            "性能与设备兼容",
            [120., 240., 700., 40.],
            25.,
            INK,
        );
        for (row, id, label, note, value, change) in [
            (
                0,
                "reduce_cpu",
                "节能模式",
                "将绘制间隔从 16ms 调整为 33ms，降低资源占用；动画流畅度会降低。",
                self.settings.reduce_cpu,
                SettingChange::ReduceCpu,
            ),
            (
                1,
                "keep_audio_alive",
                "保持音频设备唤醒",
                "仅在声音开始时出现延迟或杂音时尝试开启。",
                self.settings.audio.keep_device_alive,
                SettingChange::KeepDeviceAlive,
            ),
        ] {
            let y = 300. + row as f32 * 110.;
            f.text(format!("{id}_label"), label, [120., y, 650., 38.], 23., INK);
            f.text(
                format!("{id}_note"),
                note,
                [120., y + 44., 900., 32.],
                19.,
                MUTED,
            );
            self.settings_toggle(f, id, 1035., y, value, change);
        }
        f.rect([120., 527., 1025., 1.], [0.40, 0.48, 0.43, 0.3]);
        f.text(
            "reset_all_note",
            "恢复全部偏好，包括窗口与字体；保留存档和已读记录。",
            [120., 555., 780., 32.],
            19.,
            MUTED,
        );
        self.button(
            f,
            "settings_reset",
            "恢复所有设置…",
            [925., 545., 220., 44.],
            Action::RequestReset(ResetScope::All),
            true,
            false,
        );
    }
}
