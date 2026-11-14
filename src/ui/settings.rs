use super::{Action, Frame, INK, MUTED, ROSE, Ui, View};
use crate::{
    audio::{AudioBus, VOICE_CHARACTERS},
    render::Rect,
    settings::WINDOW_SIZES,
};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Debug)]
pub enum SettingChange {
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
    NoTransitionAnimation,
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
const SAMPLE: &str = "这条长长的坡道，我们一起攀登吧。";

impl Ui {
    pub(super) fn draw_settings(&mut self, f: &mut Frame) {
        self.button(
            f,
            "settings_reset",
            "恢复所有设置",
            [875., 88., 190., 45.],
            Action::ResetSettings,
            true,
            false,
        );
        for (index, label) in ["显示", "阅读", "声音", "角色语音", "系统"]
            .into_iter()
            .enumerate()
        {
            self.settings_choice(
                f,
                &format!("settings_tab{index}"),
                label,
                [115. + index as f32 * 213., 176., 196., 42.],
                Action::SettingsTab(index),
                self.settings_tab == index,
                true,
            );
        }
        match self.settings_tab {
            0 => self.draw_display_settings(f),
            1 => self.draw_reading_settings(f),
            2 => self.draw_audio_settings(f),
            3 => self.draw_character_settings(f),
            _ => self.draw_system_settings(f),
        }
        let note = if self.settings_tab == 3 {
            "设置立即生效并自动保存；无样本的角色在当前章节没有已接入配音。"
        } else {
            "设置立即生效并自动保存"
        };
        f.text(
            "settings_saved_note",
            note,
            [120., 635., 1040., 24.],
            15.,
            MUTED,
        );
    }

    fn settings_choice(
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
            f.rect(rect, [0.72, 0.80, 0.76, 0.42]);
            f.rect(
                [rect[0], rect[1] + rect[3] - 2., rect[2], 2.],
                [0.45, 0.31, 0.33, 0.55],
            );
        }
        self.button(f, id, label, rect, action, enabled, false);
        if selected && enabled {
            f.text.last_mut().unwrap().color = ROSE;
        }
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
        self.settings_choice(
            f,
            &format!("{id}_on"),
            "开",
            [x, y, 56., 36.],
            Action::Setting(change.clone()),
            value,
            true,
        );
        self.settings_choice(
            f,
            &format!("{id}_off"),
            "关",
            [x + 64., y, 56., 36.],
            Action::Setting(change),
            !value,
            true,
        );
        // A selected radio button is inert; both buttons share a toggle action.
        let selected = if value { x } else { x + 64. };
        self.buttons
            .retain(|button| button.rect != [selected, y, 56., 36.]);
    }

    fn settings_value(
        &mut self,
        f: &mut Frame,
        id: &str,
        value: &str,
        rect: Rect,
        minus: SettingChange,
        plus: SettingChange,
        enabled: bool,
    ) {
        let [x, y, width, height] = rect;
        self.button(
            f,
            &format!("{id}_minus"),
            "－",
            [x, y, 52., height],
            Action::Setting(minus),
            enabled,
            false,
        );
        f.styled_text(
            format!("{id}_value"),
            value,
            [x + 62., y + 8., width - 124., height - 8.],
            19.,
            if enabled { INK } else { MUTED },
            crate::render::TextStyle {
                centered: true,
                ..Default::default()
            },
        );
        self.button(
            f,
            &format!("{id}_plus"),
            "＋",
            [x + width - 52., y, 52., height],
            Action::Setting(plus),
            enabled,
            false,
        );
    }

    fn settings_label(f: &mut Frame, id: &str, label: &str, y: f32) {
        f.text(id, label, [120., y + 6., 295., 36.], 22., INK);
    }

    fn draw_display_settings(&mut self, f: &mut Frame) {
        Self::settings_label(f, "display_mode_label", "画面模式", 235.);
        for (index, label) in ["窗口", "全屏"].into_iter().enumerate() {
            self.settings_choice(
                f,
                &format!("display_mode{index}"),
                label,
                [435. + index as f32 * 180., 235., 155., 38.],
                Action::Setting(SettingChange::Fullscreen(index == 1)),
                self.settings.fullscreen == (index == 1),
                true,
            );
        }
        if self.settings.fullscreen {
            f.text(
                "window_size_disabled_note",
                "切换到窗口模式后可调整窗口大小。",
                [835., 245., 310., 28.],
                15.,
                MUTED,
            );
        }
        Self::settings_label(f, "display_size_label", "窗口大小", 285.);
        for (index, (width, height)) in WINDOW_SIZES.into_iter().enumerate() {
            self.settings_choice(
                f,
                &format!("display_size{index}"),
                &format!("{width} × {height}"),
                [435. + index as f32 * 178., 285., 163., 38.],
                Action::Setting(SettingChange::WindowSize(index)),
                self.settings.window_size == index,
                !self.settings.fullscreen,
            );
        }
        Self::settings_label(f, "transition_speed_label", "画面切换速度", 335.);
        for (index, label) in ["慢 · 原速", "普通 · 加快", "快 · 立即"]
            .into_iter()
            .enumerate()
        {
            self.settings_choice(
                f,
                &format!("transition_speed{index}"),
                label,
                [435. + index as f32 * 230., 335., 207., 38.],
                Action::Setting(SettingChange::TransitionSpeed(index)),
                self.settings.transition_speed == index,
                !self.settings.no_transition_animation,
            );
        }
        Self::settings_label(f, "window_opacity_label", "文本窗浓度", 385.);
        self.settings_value(
            f,
            "window_opacity",
            &format!("{}%", (self.settings.window_opacity * 100.).round() as u32),
            [435., 385., 400., 38.],
            SettingChange::WindowOpacity(-0.05),
            SettingChange::WindowOpacity(0.05),
            true,
        );
        if self.settings.no_transition_animation {
            f.text(
                "transition_speed_disabled_note",
                "已在“系统”页关闭转场动画。",
                [855., 396., 290., 28.],
                15.,
                MUTED,
            );
        }
        Self::settings_label(f, "show_date_label", "剧情日期显示", 435.);
        self.settings_toggle(
            f,
            "show_date",
            435.,
            435.,
            self.settings.show_date,
            SettingChange::ShowDate,
        );
        self.button(
            f,
            "font_settings",
            "字体设置",
            [860., 435., 270., 40.],
            Action::Open(View::Fonts),
            true,
            false,
        );
        f.rect(
            [120., 498., 1025., 113.],
            [0.08, 0.15, 0.24, self.settings.window_opacity],
        );
        f.game_text(
            "display_preview_speaker",
            "渚",
            [140., 507., 960., 31.],
            19.,
            [222, 235, 252, 255],
        );
        f.game_text(
            "display_preview_text",
            SAMPLE,
            [140., 548., 980., 45.],
            25.,
            [242, 246, 254, 255],
        );
    }

    fn draw_reading_settings(&mut self, f: &mut Frame) {
        Self::settings_label(f, "text_speed_label", "文字速度", 235.);
        self.settings_value(
            f,
            "text_speed",
            &format!("{} 字 / 秒", self.settings.text_speed.round() as u32),
            [435., 235., 400., 38.],
            SettingChange::TextSpeed(-5.),
            SettingChange::TextSpeed(5.),
            !self.settings.instant_text,
        );
        Self::settings_label(f, "instant_text_label", "立即显示整句", 287.);
        self.settings_toggle(
            f,
            "instant_text",
            435.,
            287.,
            self.settings.instant_text,
            SettingChange::InstantText,
        );
        Self::settings_label(f, "auto_speed_label", "自动阅读速度", 339.);
        for (index, label) in ["慢", "快", "不等待"].into_iter().enumerate() {
            self.settings_choice(
                f,
                &format!("auto_speed{index}"),
                label,
                [435. + index as f32 * 230., 339., 207., 38.],
                Action::Setting(SettingChange::AutoSpeed(index)),
                self.settings.auto_speed == index,
                true,
            );
        }
        Self::settings_label(f, "skip_unread_label", "允许快进未读文字", 391.);
        self.settings_toggle(
            f,
            "skip_unread",
            435.,
            391.,
            self.settings.skip_unread,
            SettingChange::SkipUnread,
        );
        f.text(
            "reading_skip_note",
            "按住 Ctrl 快进；关闭未读快进时只跳过已经读完的文字。",
            [120., 448., 1030., 30.],
            17.,
            MUTED,
        );
        f.rect(
            [120., 492., 1025., 119.],
            [0.08, 0.15, 0.24, self.settings.window_opacity],
        );
        let revealed = if self.settings.instant_text {
            SAMPLE.to_owned()
        } else {
            SAMPLE
                .graphemes(true)
                .take(
                    (self.settings_preview_started.elapsed().as_secs_f32()
                        * self.settings.text_speed) as usize,
                )
                .collect()
        };
        f.game_text(
            "reading_preview_text",
            revealed,
            [140., 506., 980., 45.],
            25.,
            [242, 246, 254, 255],
        );
        f.text(
            "auto_wait_preview",
            format!(
                "此句自动等待：{:.2} 秒 · 配音播放完毕后推进",
                self.settings.auto_wait_ms(SAMPLE.chars().count()) as f32 / 1000.
            ),
            [140., 568., 980., 29.],
            17.,
            [190, 209, 236, 255],
        );
    }

    fn draw_audio_settings(&mut self, f: &mut Frame) {
        for (index, bus) in AudioBus::ALL.into_iter().enumerate() {
            let x = 120. + (index % 2) as f32 * 535.;
            let y = 237. + (index / 2) as f32 * 87.;
            let volume = self.settings.audio.volumes[bus.index()];
            let enabled = self.settings.audio.enabled[bus.index()];
            f.text(
                format!("audio_label{index}"),
                bus.label(),
                [x, y + 4., 320., 32.],
                22.,
                INK,
            );
            self.settings_toggle(
                f,
                &format!("audio_enabled{index}"),
                x + 370.,
                y,
                enabled,
                SettingChange::AudioEnabled(bus),
            );
            self.settings_value(
                f,
                &format!("audio_volume{index}"),
                &format!("{}%", (volume * 100.).round() as u32),
                [x, y + 38., 490., 36.],
                SettingChange::AudioVolume(bus, -0.05),
                SettingChange::AudioVolume(bus, 0.05),
                true,
            );
            f.rect([x + 130., y + 78., 230., 2.], [0.50, 0.57, 0.52, 0.18]);
            f.rect(
                [x + 130., y + 78., 230. * volume, 2.],
                [0.47, 0.24, 0.30, 0.65],
            );
        }
        Self::settings_label(f, "ducking_label", "配音时降低背景音乐", 510.);
        self.settings_toggle(
            f,
            "bgm_ducking",
            435.,
            510.,
            self.settings.audio.bgm_ducking,
            SettingChange::BgmDucking,
        );
        if !self.settings.audio.enabled[AudioBus::Master.index()] {
            f.text(
                "master_disabled_note",
                "总音量已关闭；其余音量可预先调整。",
                [655., 519., 490., 28.],
                16.,
                MUTED,
            );
        }
        Self::settings_label(f, "duck_volume_label", "降低后的音乐比例", 560.);
        self.settings_value(
            f,
            "duck_volume",
            &format!(
                "{}%",
                (self.settings.audio.bgm_duck_volume * 100.).round() as u32
            ),
            [435., 560., 400., 38.],
            SettingChange::DuckVolume(-0.05),
            SettingChange::DuckVolume(0.05),
            self.settings.audio.bgm_ducking,
        );
        f.text(
            "movie_audio_note",
            "当前章节没有影片声轨。",
            [855., 566., 290., 31.],
            16.,
            MUTED,
        );
    }

    fn draw_character_settings(&mut self, f: &mut Frame) {
        f.text(
            "character_name_heading",
            "角色",
            [130., 237., 240., 31.],
            18.,
            MUTED,
        );
        f.text(
            "character_volume_heading",
            "相对配音音量",
            [410., 237., 350., 31.],
            18.,
            MUTED,
        );
        f.text(
            "character_enabled_heading",
            "配音开关",
            [813., 237., 150., 31.],
            18.,
            MUTED,
        );
        let pages = VOICE_CHARACTERS.len().div_ceil(VOICE_PAGE_SIZE);
        let start = self.settings_voice_page * VOICE_PAGE_SIZE;
        for (row, character) in VOICE_CHARACTERS
            .iter()
            .skip(start)
            .take(VOICE_PAGE_SIZE)
            .enumerate()
        {
            let index = usize::from(character.code);
            let y = 275. + row as f32 * 58.;
            if row % 2 == 0 {
                f.rect([120., y, 1025., 53.], [0.76, 0.82, 0.76, 0.16]);
            }
            f.text(
                format!("character_name{index}"),
                character.name,
                [135., y + 9., 235., 35.],
                22.,
                INK,
            );
            self.settings_value(
                f,
                &format!("character_volume{index}"),
                &format!(
                    "{}%",
                    (self.settings.audio.character_volumes[index] * 100.).round() as u32
                ),
                [393., y + 5., 350., 38.],
                SettingChange::CharacterVolume(index, -0.05),
                SettingChange::CharacterVolume(index, 0.05),
                true,
            );
            self.settings_toggle(
                f,
                &format!("character_enabled{index}"),
                805.,
                y + 5.,
                self.settings.audio.character_enabled[index],
                SettingChange::CharacterEnabled(index),
            );
            let available = self.voice_preview_id(index).is_some();
            let audible = self.settings.audio.enabled[AudioBus::Master.index()]
                && self.settings.audio.enabled[AudioBus::Voice.index()]
                && self.settings.audio.character_enabled[index]
                && self.settings.audio.volumes[AudioBus::Master.index()] > 0.
                && self.settings.audio.volumes[AudioBus::Voice.index()] > 0.
                && self.settings.audio.character_volumes[index] > 0.;
            self.button(
                f,
                &format!("character_preview{index}"),
                if !available {
                    "无样本"
                } else if audible {
                    "试听"
                } else {
                    "已静音"
                },
                [995., y + 5., 130., 38.],
                Action::VoicePreview(index),
                available && audible,
                false,
            );
        }
        self.button(
            f,
            "character_previous",
            "上一页",
            [120., 577., 160., 40.],
            Action::VoicePage(-1),
            self.settings_voice_page > 0,
            false,
        );
        f.text(
            "character_page",
            format!("{} / {pages}", self.settings_voice_page + 1),
            [585., 589., 130., 28.],
            18.,
            MUTED,
        );
        self.button(
            f,
            "character_next",
            "下一页",
            [985., 577., 160., 40.],
            Action::VoicePage(1),
            self.settings_voice_page + 1 < pages,
            false,
        );
    }

    fn draw_system_settings(&mut self, f: &mut Frame) {
        let controls = [
            (
                "wheel_advance",
                "滚轮向下推进",
                "关闭后，滚轮不会推进对话。",
                self.settings.wheel_advance,
                SettingChange::WheelAdvance,
            ),
            (
                "click_skip",
                "单击跳过画面变暗效果",
                "允许单击结束正在播放的转场。",
                self.settings.click_skip_transitions,
                SettingChange::ClickSkipTransitions,
            ),
            (
                "reduce_cpu",
                "降低 CPU 占用",
                "等待时让出处理器，减少资源占用。",
                self.settings.reduce_cpu,
                SettingChange::ReduceCpu,
            ),
            (
                "keep_audio_alive",
                "保持静音音流",
                "声卡兼容：防止音频设备空闲休眠。",
                self.settings.audio.keep_device_alive,
                SettingChange::KeepDeviceAlive,
            ),
            (
                "mute_unfocused",
                "失去焦点时静音",
                "切换到其他窗口时暂时静音。",
                self.settings.audio.mute_unfocused,
                SettingChange::MuteUnfocused,
            ),
            (
                "continue_voice",
                "换句时继续配音",
                "下一段配音开始时替换上一句。",
                self.settings.audio.continue_voice,
                SettingChange::ContinueVoice,
            ),
            (
                "no_window_animation",
                "关闭文本窗动画",
                "立即显示或隐藏文本窗。",
                self.settings.no_window_animation,
                SettingChange::NoWindowAnimation,
            ),
            (
                "no_transition_animation",
                "关闭画面变暗效果",
                "场景切换时不播放转场动画。",
                self.settings.no_transition_animation,
                SettingChange::NoTransitionAnimation,
            ),
        ];
        for (index, (id, label, note, enabled, change)) in controls.into_iter().enumerate() {
            let x = 120. + (index % 2) as f32 * 535.;
            let y = 240. + (index / 2) as f32 * 87.;
            f.text(
                format!("{id}_label"),
                label,
                [x, y + 7., 345., 34.],
                20.,
                INK,
            );
            self.settings_toggle(f, id, x + 370., y, enabled, change);
            f.text(
                format!("{id}_note"),
                note,
                [x, y + 44., 490., 28.],
                16.,
                MUTED,
            );
        }
    }
}
