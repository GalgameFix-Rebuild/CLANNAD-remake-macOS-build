use super::settings_input::{SliderHit, SliderTarget};
use super::{Action, Button, DEFAULT_FAMILY, FontTarget, Frame, INK, MUTED, Signal, Ui};
use crate::fonts::{FontColor, TextMode};
use winit::keyboard::{Key, NamedKey};

const VISIBLE_FONTS: usize = 7;
const OPTION_HEIGHT: f32 = 33.;
const FONT_SELECTOR: super::Rect = [140., 350., 490., 44.];

fn font_color_rect(index: usize) -> super::Rect {
    [140. + index as f32 * 340., 414., 320., 42.]
}
const FONT_SAMPLE: &str = "一期一会 春日物语 Aa123";

impl Ui {
    pub fn set_available_fonts(&mut self, mut families: Vec<String>) {
        families.retain(|family| family != DEFAULT_FAMILY);
        families.insert(0, DEFAULT_FAMILY.into());
        self.available_fonts = families;
        let mut missing = false;
        for target in [FontTarget::Game, FontTarget::Japanese, FontTarget::Ui] {
            if !self
                .available_fonts
                .iter()
                .any(|family| family == self.font_preferences.family(target))
            {
                self.font_preferences.set(target, DEFAULT_FAMILY.into());
                missing = true;
            }
        }
        self.show_selected_fonts();
        if missing {
            self.notify("上次选择的字体不可用，已使用默认字体");
        }
    }

    pub(super) fn show_selected_fonts(&mut self) {
        self.font_dropdown = None;
        self.font_color_picker = None;
        self.font_dropdown_offset = 0;
        self.font_dropdown_focus = 0;
    }

    pub(super) fn toggle_font_dropdown(&mut self, target: FontTarget) {
        if self.font_dropdown == Some(target) {
            self.font_dropdown = None;
            return;
        }
        self.font_dropdown = Some(target);
        self.font_dropdown_focus = self
            .available_fonts
            .iter()
            .position(|family| family == self.font_preferences.family(target))
            .unwrap_or(0);
        self.font_dropdown_offset = self
            .font_dropdown_focus
            .min(self.available_fonts.len().saturating_sub(VISIBLE_FONTS));
    }

    pub(super) fn scroll_font_dropdown(&mut self, delta: i32) {
        if self.font_dropdown.is_none() {
            return;
        }
        self.font_dropdown_offset = (self.font_dropdown_offset as i64 + i64::from(delta)).clamp(
            0,
            self.available_fonts.len().saturating_sub(VISIBLE_FONTS) as i64,
        ) as usize;
        self.font_dropdown_focus = self.font_dropdown_focus.clamp(
            self.font_dropdown_offset,
            (self.font_dropdown_offset + VISIBLE_FONTS - 1).min(self.available_fonts.len() - 1),
        );
    }

    pub(super) fn font_dropdown_key(&mut self, key: &Key) -> Option<Signal> {
        let target = self.font_dropdown?;
        let last = self.available_fonts.len() - 1;
        match key {
            Key::Named(NamedKey::Escape) => self.font_dropdown = None,
            Key::Named(NamedKey::Enter | NamedKey::Space) => {
                self.select_font(
                    target,
                    self.available_fonts[self.font_dropdown_focus].clone(),
                );
            }
            Key::Named(NamedKey::ArrowUp) => {
                self.font_dropdown_focus = self.font_dropdown_focus.saturating_sub(1)
            }
            Key::Named(NamedKey::ArrowDown) => {
                self.font_dropdown_focus = (self.font_dropdown_focus + 1).min(last)
            }
            Key::Named(NamedKey::Home) => self.font_dropdown_focus = 0,
            Key::Named(NamedKey::End) => self.font_dropdown_focus = last,
            Key::Named(NamedKey::PageUp) => {
                self.font_dropdown_focus = self.font_dropdown_focus.saturating_sub(VISIBLE_FONTS)
            }
            Key::Named(NamedKey::PageDown) => {
                self.font_dropdown_focus = (self.font_dropdown_focus + VISIBLE_FONTS).min(last)
            }
            _ => return None,
        }
        if self.font_dropdown_focus < self.font_dropdown_offset {
            self.font_dropdown_offset = self.font_dropdown_focus;
        } else if self.font_dropdown_focus >= self.font_dropdown_offset + VISIBLE_FONTS {
            self.font_dropdown_offset = self.font_dropdown_focus + 1 - VISIBLE_FONTS;
        }
        Some(Signal::None)
    }

    pub(super) fn select_font(&mut self, target: FontTarget, family: String) {
        if self.available_fonts.contains(&family) {
            self.font_preferences.set(target, family);
            self.font_dropdown = None;
            self.save_font_preferences();
        }
    }

    pub(super) fn save_font_preferences(&mut self) {
        if let Err(error) = self.font_preferences.save(&self.font_preferences_path) {
            self.notify(format!("字体已应用，但保存失败：{error}"));
        }
    }

    pub(super) fn draw_font_settings(&mut self, frame: &mut Frame) {
        frame.text(
            "text_mode_label",
            "字幕模式",
            [140., 240., 110., 30.],
            22.,
            INK,
        );
        for (index, mode) in TextMode::ALL.into_iter().enumerate() {
            self.settings_choice(
                frame,
                &format!("text_mode{index}"),
                mode.label(),
                [265. + index as f32 * 220., 232., 205., 40.],
                Action::TextMode(mode),
                self.settings.text_mode == mode,
                true,
            );
        }
        frame.text(
            "font_target_label",
            "字体设置",
            [140., 300., 110., 30.],
            22.,
            INK,
        );
        for (index, (target, label)) in [
            (FontTarget::Game, "中文"),
            (FontTarget::Japanese, "日文"),
            (FontTarget::Ui, "界面"),
        ]
        .into_iter()
        .enumerate()
        {
            self.settings_choice(
                frame,
                &format!("font_target{index}"),
                label,
                [265. + index as f32 * 292., 292., 280., 38.],
                Action::FontEditTarget(target),
                self.font_edit_target == target,
                true,
            );
        }
        let target = self.font_edit_target;
        let selector = FONT_SELECTOR;
        frame.rect(selector, self.menu_control(false));
        let family = display_family(self.font_preferences.family(target)).to_owned();
        self.button(
            frame,
            &format!("font_selector{}", target.index()),
            &family,
            selector,
            Action::FontDropdown(target),
            true,
            false,
        );
        frame
            .text
            .last_mut()
            .unwrap()
            .append_font_sample(font_sample(target), self.font_preferences.family(target));
        frame.text.last_mut().unwrap().rect[2] = 426.;
        frame.text.last_mut().unwrap().size = 18.;
        frame.text(
            "font_arrow",
            if self.font_dropdown == Some(target) {
                "▴"
            } else {
                "▾"
            },
            [591., 356., 30., 32.],
            20.,
            INK,
        );
        for (index, (label, enabled, action)) in [
            (
                "粗体",
                self.font_preferences.bold(target),
                Action::FontStyle(target, false),
            ),
            (
                "描边",
                self.font_preferences.outline(target),
                Action::FontStyle(target, true),
            ),
            (
                "阴影",
                self.font_preferences.shadow(target),
                Action::FontShadow(target),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            self.settings_check(
                frame,
                &format!("font_effect{index}"),
                label,
                [675. + index as f32 * 155., 352., 145., 40.],
                enabled,
                action,
            );
        }
        for (index, kind) in [FontColor::Text, FontColor::Outline, FontColor::Shadow]
            .into_iter()
            .enumerate()
        {
            self.draw_font_color_control(frame, index, target, kind);
        }
        frame.text(
            "font_preview_label",
            if target == FontTarget::Ui {
                "界面效果预览"
            } else if self.settings.text_mode.bilingual() {
                "文本效果预览 · 主体语言在下方"
            } else if self.settings.text_mode == TextMode::Japanese {
                "文本效果预览 · 仅日文"
            } else {
                "文本效果预览 · 仅中文"
            },
            [140., 474., 1000., 27.],
            18.,
            MUTED,
        );
        if target == FontTarget::Ui {
            frame.rect([140., 506., 1000., 100.], [0.87, 0.89, 0.84, 0.65]);
            frame.text(
                "font_preview1",
                "开始游戏　继续游戏　环境设置\n保存故事　返回　CLANNAD 123",
                [160., 517., 960., 78.],
                26.,
                INK,
            );
        } else {
            frame.rect(
                [140., 506., 1000., 100.],
                [0.025, 0.065, 0.14, self.settings.window_opacity],
            );
            let mode = self.settings.text_mode;
            let mut blocks = super::text::language_blocks(
                "「你喜欢这所学校吗？」",
                "「この学校は、好きですか」",
                mode,
                [160., 0., 960., 62.],
                27.,
                1,
            );
            let first_y = blocks[0].rect[1];
            let last = blocks.last().unwrap();
            let text_height = last.rect[1] + last.rect[3] - first_y;
            let speaker_y = 506. + (100. - 31. - text_height) * 0.5;
            for block in &mut blocks {
                block.rect[1] += speaker_y + 31. - first_y;
            }
            frame.text(
                "font_preview_speaker",
                if mode.primary() == FontTarget::Japanese {
                    "女の子"
                } else {
                    "女孩"
                },
                [160., speaker_y, 960., 27.],
                18.,
                [223, 235, 255, 255],
            );
            frame.text.last_mut().unwrap().font = mode.primary();
            super::text::draw_blocks(frame, "font_preview0", &blocks, None, [242, 246, 254, 255]);
        }
        if let Some(target) = self.font_dropdown {
            self.draw_font_dropdown(frame, target);
        }
        if let Some(kind) = self.font_color_picker {
            self.draw_font_color_picker(frame, kind);
        }
    }

    pub(super) fn tick_font_color_hover(&mut self, delta: u64) {
        let active = matches!(self.view, super::View::Settings | super::View::Fonts)
            && self.settings_tab == 5
            && self.font_color_picker.is_none()
            && self.font_dropdown.is_none()
            && self.menu.pointer_ready();
        let cursor = self.menu.local_point(false, self.cursor);
        let step = if self.settings.no_window_animation {
            1.
        } else {
            1. - (-(delta as f32) / 55.).exp()
        };
        for (index, amount) in self.font_color_hover.iter_mut().enumerate() {
            let target = if active && super::contains(font_color_rect(index), cursor) {
                1.
            } else {
                0.
            };
            *amount += (target - *amount) * step;
            if (target - *amount).abs() < 0.001 {
                *amount = target;
            }
        }
    }

    fn draw_font_color_control(
        &mut self,
        frame: &mut Frame,
        index: usize,
        target: FontTarget,
        kind: FontColor,
    ) {
        let hit = font_color_rect(index);
        let amount = self.font_color_hover[index];
        let [x, y, w, h] = [
            hit[0],
            hit[1]
                - if self.settings.no_window_animation {
                    0.
                } else {
                    2. * amount
                },
            hit[2],
            hit[3],
        ];
        let base = super::settings_design::control(false);
        let hover = super::settings_design::color([253, 255, 247], 0.7);
        frame.rect(
            [x, y, w, h],
            std::array::from_fn(|i| base[i] + (hover[i] - base[i]) * amount),
        );
        frame.quads.last_mut().unwrap().rounding = [5., 0.];
        frame.rect(
            [x, y, w, h],
            super::settings_design::color([32, 105, 81], 0.2 + 0.3 * amount),
        );
        frame.quads.last_mut().unwrap().rounding = [5., 0.8];
        let [r, g, b] = self.font_preferences.color(target, kind);
        frame.rect(
            [x + 12., y + 11., 20., 20.],
            super::settings_design::color([r, g, b], 1.),
        );
        for edge in [
            [x + 12., y + 11., 20., 1.],
            [x + 12., y + 30., 20., 1.],
            [x + 12., y + 11., 1., 20.],
            [x + 31., y + 11., 1., 20.],
        ] {
            frame.rect(
                edge,
                super::settings_design::color([32, 105, 81], 0.2 + 0.2 * amount),
            );
        }
        let ink = super::settings_design::INK;
        let accent = super::settings_design::ACCENT;
        let color = std::array::from_fn(|i| {
            (ink[i] as f32 + (accent[i] as f32 - ink[i] as f32) * amount).round() as u8
        });
        frame.styled_text(
            format!("font_color{index}"),
            format!("{}  #{r:02X}{g:02X}{b:02X}", kind.label()),
            [x + 44., y + 7., w - 52., h - 7.],
            19.,
            color,
            crate::render::TextStyle {
                weight: glyphon::Weight::MEDIUM,
                centered: true,
                ..Default::default()
            },
        );
        self.buttons.push(Button {
            rect: hit,
            action: Action::OpenFontColor(kind),
        });
    }

    fn draw_font_color_picker(&mut self, frame: &mut Frame, kind: FontColor) {
        self.buttons.clear();
        self.panel.sliders.clear();
        self.buttons.push(Button {
            rect: [0., 0., 1280., 720.],
            action: Action::CloseFontColor,
        });
        self.buttons.push(Button {
            rect: [340., 220., 600., 366.],
            action: Action::Ignore,
        });
        frame.begin_overlay();
        frame.rect([0., 0., 1280., 720.], [0.02, 0.04, 0.06, 0.35]);
        frame.rect([340., 220., 600., 366.], [0.97, 0.96, 0.92, 1.]);
        frame.text(
            "color_heading",
            kind.label(),
            [365., 234., 400., 40.],
            26.,
            INK,
        );
        self.button(
            frame,
            "color_done",
            "完成",
            [825., 235., 90., 40.],
            Action::CloseFontColor,
            true,
            false,
        );
        let target = self.font_edit_target;
        let color = self.font_preferences.color(target, kind);
        frame.rect(
            [365., 286., 75., 30.],
            [
                color[0] as f32 / 255.,
                color[1] as f32 / 255.,
                color[2] as f32 / 255.,
                1.,
            ],
        );
        frame.text(
            "color_hex",
            format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]),
            [460., 283., 400., 34.],
            22.,
            INK,
        );
        for (channel, label) in ["R", "G", "B"].into_iter().enumerate() {
            let y = 332. + channel as f32 * 50.;
            let slider = SliderTarget::FontColor(target, kind, channel);
            frame.text(
                format!("color_channel{channel}"),
                label,
                [365., y + 4., 38., 30.],
                20.,
                INK,
            );
            self.button(
                frame,
                &format!("color_minus{channel}"),
                "－",
                [405., y, 40., 36.],
                Action::Setting(super::settings::SettingChange::FontColor(
                    target, kind, channel, -1.,
                )),
                true,
                false,
            );
            let track = [450., y, 330., 36.];
            let fraction = color[channel] as f32 / 255.;
            frame.rect([458., y + 16., 314., 5.], [0.45, 0.52, 0.47, 0.28]);
            frame.rect(
                [458., y + 16., 314. * fraction, 5.],
                [0.40, 0.23, 0.29, 0.8],
            );
            frame.rect(
                [454. + 314. * fraction, y + 10., 8., 18.],
                [0.40, 0.23, 0.29, 1.],
            );
            self.panel.sliders.push(SliderHit {
                rect: track,
                target: slider,
            });
            self.buttons.push(Button {
                rect: track,
                action: Action::Slider(slider),
            });
            frame.text(
                format!("color_value{channel}"),
                color[channel].to_string(),
                [787., y + 4., 55., 31.],
                20.,
                INK,
            );
            self.button(
                frame,
                &format!("color_plus{channel}"),
                "＋",
                [855., y, 40., 36.],
                Action::Setting(super::settings::SettingChange::FontColor(
                    target, kind, channel, 1.,
                )),
                true,
                false,
            );
        }
        for (index, color) in [
            [242, 246, 254],
            [255, 231, 168],
            [151, 215, 255],
            [177, 236, 186],
            [255, 169, 187],
            [16, 22, 32],
        ]
        .into_iter()
        .enumerate()
        {
            let x = 365. + index as f32 * 90.;
            frame.rect(
                [x, 504., 70., 32.],
                [
                    color[0] as f32 / 255.,
                    color[1] as f32 / 255.,
                    color[2] as f32 / 255.,
                    1.,
                ],
            );
            self.buttons.push(Button {
                rect: [x, 504., 70., 32.],
                action: Action::FontColorPreset(color),
            });
        }
        frame.text(
            "color_help",
            "拖动 RGB 滑块或选择色块 · 即时预览并自动保存",
            [365., 549., 550., 27.],
            17.,
            MUTED,
        );
    }

    fn draw_font_dropdown(&mut self, frame: &mut Frame, target: FontTarget) {
        // The popup is modal for pointer hits and is composited above both previews.
        self.buttons
            .retain(|button| matches!(button.action, Action::FontDropdown(_)));
        self.buttons.insert(
            0,
            Button {
                rect: [0., 0., 1280., 720.],
                action: Action::CloseFontDropdown,
            },
        );
        let x = FONT_SELECTOR[0];
        let y = FONT_SELECTOR[1] + FONT_SELECTOR[3] + 2.;
        let count = self.available_fonts.len().min(VISIBLE_FONTS);
        let height = count as f32 * OPTION_HEIGHT;
        frame.begin_overlay();
        frame.rect(
            [x + 4., y + 4., 490., height + 32.],
            [0.08, 0.15, 0.17, 0.2],
        );
        frame.rect([x, y, 490., height + 32.], [0.98, 0.98, 0.95, 1.]);
        frame.rect([x, y, 490., 1.], [0.56, 0.61, 0.55, 0.6]);
        let choices: Vec<_> = self
            .available_fonts
            .iter()
            .enumerate()
            .skip(self.font_dropdown_offset)
            .take(VISIBLE_FONTS)
            .map(|(index, family)| (index, family.clone()))
            .collect();
        for (row, (index, family)) in choices.into_iter().enumerate() {
            let selected = self.font_preferences.family(target) == family;
            let rect = [
                x + 4.,
                y + 4. + row as f32 * OPTION_HEIGHT,
                472.,
                OPTION_HEIGHT,
            ];
            if selected || index == self.font_dropdown_focus {
                frame.rect(rect, [0.76, 0.83, 0.77, if selected { 0.7 } else { 0.35 }]);
            }
            self.button(
                frame,
                &format!("font_option{index}"),
                &format!(
                    "{}{}",
                    if selected { "● " } else { "　" },
                    display_family(&family)
                ),
                rect,
                Action::SelectFont(target, family.clone()),
                true,
                false,
            );
            frame
                .text
                .last_mut()
                .unwrap()
                .append_font_sample(font_sample(target), &family);
            frame.text.last_mut().unwrap().size = 18.;
        }
        if self.available_fonts.len() > VISIBLE_FONTS {
            let track = count as f32 * OPTION_HEIGHT;
            let thumb = track * VISIBLE_FONTS as f32 / self.available_fonts.len() as f32;
            let top = self.font_dropdown_offset as f32
                / (self.available_fonts.len() - VISIBLE_FONTS) as f32
                * (track - thumb);
            frame.rect([x + 481., y + 4., 4., track], [0.69, 0.74, 0.69, 0.35]);
            frame.rect([x + 481., y + 4. + top, 4., thumb], [0.38, 0.47, 0.41, 0.8]);
        }
        frame.text(
            "font_dropdown_position",
            format!(
                "{}–{} / {}",
                self.font_dropdown_offset + 1,
                self.font_dropdown_offset + count,
                self.available_fonts.len()
            ),
            [x + 14., y + 6. + height, 460., 25.],
            14.,
            MUTED,
        );
    }
}

fn font_sample(target: FontTarget) -> &'static str {
    if target == FontTarget::Japanese {
        "一期一会 春日物語 Aa123"
    } else {
        FONT_SAMPLE
    }
}

fn display_family(family: &str) -> &str {
    if family == DEFAULT_FAMILY {
        "默认 · 思源黑体"
    } else {
        family
            .strip_suffix(" (Authorization Required)")
            .unwrap_or(family)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{View, tests::temporary_ui};
    use super::*;
    use crate::fonts::FontPreferences;

    #[test]
    fn story_preview_follows_display_mode_for_either_language_editor() {
        let (mut ui, path) = temporary_ui("font-preview-language");
        ui.perform(Action::Open(View::Fonts));
        for mode in TextMode::ALL {
            ui.perform(Action::TextMode(mode));
            for target in [FontTarget::Game, FontTarget::Japanese] {
                ui.perform(Action::FontEditTarget(target));
                let frame = ui.frame();
                let primary = frame.text.iter().find(|t| t.id == "font_preview0").unwrap();
                let speaker = frame
                    .text
                    .iter()
                    .find(|t| t.id == "font_preview_speaker")
                    .unwrap();
                let japanese = mode.primary() == FontTarget::Japanese;
                assert_eq!(primary.font, mode.primary());
                assert_eq!(
                    primary.value,
                    if japanese {
                        "「この学校は、好きですか」"
                    } else {
                        "「你喜欢这所学校吗？」"
                    }
                );
                assert_eq!(speaker.value, if japanese { "女の子" } else { "女孩" });
                assert_eq!(speaker.font, mode.primary());
                let secondary = frame
                    .text
                    .iter()
                    .find(|t| t.id == "font_preview0.secondary");
                assert_eq!(secondary.is_some(), mode.bilingual());
                if let Some(secondary) = secondary {
                    assert_ne!(primary.font, secondary.font);
                    assert!(primary.rect[1] >= secondary.rect[1] + secondary.rect[3]);
                    assert!(primary.size > secondary.size);
                }
            }
        }
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn fonts_apply_independently_to_story_and_ui_and_survive_restart() {
        let (mut ui, path) = temporary_ui("font-preferences");
        let families = vec![DEFAULT_FAMILY.into(), "Game Test".into(), "UI Test".into()];
        ui.set_available_fonts(families.clone());
        ui.perform(Action::SelectFont(FontTarget::Game, "Game Test".into()));
        ui.perform(Action::SelectFont(FontTarget::Ui, "UI Test".into()));
        ui.perform(Action::Jump("hill.sigh".into()));
        ui.director.now_ms += 500; // Finish the dialogue window's entrance fade.
        let frame = ui.frame();
        for id in ["speaker", "dialogue"] {
            let text = frame.text.iter().find(|text| text.id == id).unwrap();
            assert_eq!(frame.fonts.family(text.font), "Game Test");
        }
        let settings = frame
            .text
            .iter()
            .find(|text| text.id == "preferences")
            .unwrap();
        assert_eq!(frame.fonts.family(settings.font), "UI Test");
        ui.perform(Action::Jump("chapter1.02520".into()));
        ui.perform(Action::Advance);
        let choices = ui.frame();
        let choice = choices
            .text
            .iter()
            .find(|text| text.id == "choice0")
            .unwrap();
        assert_eq!(choices.fonts.family(choice.font), "Game Test");
        ui.perform(Action::Choice(0));
        ui.perform(Action::Open(View::History));
        let history = ui.frame();
        assert!(
            history
                .text
                .iter()
                .any(|text| text.id.starts_with("history_text"))
        );
        for text in history.text.iter().filter(|text| {
            text.id.starts_with("history_text") || text.id.starts_with("history_name")
        }) {
            assert_eq!(history.fonts.family(text.font), "Game Test");
        }
        let mut reopened = Ui::new(path.clone()).unwrap();
        reopened.set_available_fonts(families);
        assert_eq!(reopened.font_preferences, ui.font_preferences);
        reopened.perform(Action::SelectFont(FontTarget::Ui, "Missing".into()));
        assert_eq!(reopened.font_preferences.ui, "UI Test");
        reopened.perform(Action::Open(View::Fonts));
        let preview = reopened.frame();
        assert_eq!(
            preview
                .text
                .iter()
                .find(|text| text.id == "font_preview0")
                .unwrap()
                .font,
            FontTarget::Game
        );
        reopened.perform(Action::FontEditTarget(FontTarget::Ui));
        let preview = reopened.frame();
        assert_eq!(
            preview
                .text
                .iter()
                .find(|text| text.id == "font_preview1")
                .unwrap()
                .font,
            FontTarget::Ui
        );
        reopened.perform(Action::ResetFonts);
        assert_eq!(
            FontPreferences::load(&reopened.font_preferences_path).unwrap(),
            FontPreferences::default()
        );
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn dropdown_scroll_keyboard_selection_and_outside_click_are_independent() {
        let (mut ui, path) = temporary_ui("font-dropdown");
        ui.font_preferences.game = "Missing".into();
        ui.set_available_fonts((0..20).map(|i| format!("Test {i}")).collect());
        assert_eq!(ui.font_preferences.game, DEFAULT_FAMILY);
        ui.perform(Action::Open(View::Settings));
        ui.perform(Action::Open(View::Fonts));
        ui.perform(Action::FontDropdown(FontTarget::Game));
        ui.perform(Action::FontDropdownScroll(100));
        assert_eq!(ui.font_dropdown_offset, 14);
        ui.perform(Action::FontDropdownScroll(-100));
        assert_eq!(ui.font_dropdown_offset, 0);
        ui.font_dropdown_key(&Key::Named(NamedKey::End));
        assert_eq!(ui.font_dropdown_focus, 20);
        ui.font_dropdown_key(&Key::Named(NamedKey::Enter));
        assert_eq!(ui.font_preferences.game, "Test 19");
        assert_eq!(ui.font_preferences.ui, DEFAULT_FAMILY);
        assert_eq!(ui.font_dropdown, None);
        ui.perform(Action::FontDropdown(FontTarget::Ui));
        ui.frame();
        assert!(ui.buttons.iter().all(|button| matches!(
            button.action,
            Action::FontDropdown(_) | Action::CloseFontDropdown | Action::SelectFont(_, _)
        )));
        ui.perform(Action::Back);
        assert_eq!(ui.view, View::Settings);
        assert_eq!(ui.font_dropdown, None);
        ui.perform(Action::Back);
        assert_eq!(ui.view, View::Title);
        std::fs::remove_dir_all(path).unwrap();
    }
}
