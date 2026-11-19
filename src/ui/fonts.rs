use super::settings_design::{color, rounded_all_corners};
use super::settings_input::SliderTarget;
use super::{Action, Button, DEFAULT_FAMILY, FontTarget, Frame, INK, MUTED, Signal, Ui};
use crate::fonts::{FontColor, TextMode};
use crate::render::Rect;
use winit::keyboard::{Key, NamedKey};

const VISIBLE_FONTS: usize = 7;
const OPTION_HEIGHT: f32 = 33.;
const FONT_SELECTOR: Rect = [248., 346., 365., 39.];
const FONT_EDITOR: Rect = [116., 279., 1048., 174.];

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
            self.font_preview_target = Some(target);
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
        let animated = !self.settings.no_window_animation;
        let selected = TextMode::ALL
            .iter()
            .position(|&mode| mode == self.settings.text_mode)
            .unwrap();
        let position = self
            .settings_design
            .subtitle_selection
            .selection_sample(selected, animated);
        frame.text(
            "text_mode_label",
            "字幕模式",
            [117., 242., 120., 30.],
            20.,
            INK,
        );
        self.draw_segmented_choices(
            frame,
            "text_mode",
            [230., 232., 934., 41.],
            TextMode::ALL.map(|mode| (mode.label(), Action::TextMode(mode))),
            selected,
            position,
        );

        rounded_all_corners(frame, FONT_EDITOR, color([247, 254, 240], 0.22), 14., 0.);
        rounded_all_corners(frame, FONT_EDITOR, color([64, 122, 91], 0.20), 14., 1.);
        frame.text(
            "font_target_label",
            "字体设置",
            [130., 298., 110., 30.],
            20.,
            INK,
        );
        let target = self.font_edit_target;
        let position = self
            .settings_design
            .font_selection
            .selection_sample(target.index(), animated);
        self.draw_segmented_choices(
            frame,
            "font_target",
            [248., 289., 462., 40.],
            [
                ("中文", Action::FontEditTarget(FontTarget::Game)),
                ("日文", Action::FontEditTarget(FontTarget::Japanese)),
                ("UI", Action::FontEditTarget(FontTarget::Ui)),
            ],
            target.index(),
            position,
        );

        let label = match target {
            FontTarget::Game => "中文字体",
            FontTarget::Japanese => "日文字体",
            FontTarget::Ui => "UI 字体",
        };
        frame.text(
            "font_family_label",
            label,
            [130., 355., 110., 30.],
            18.,
            INK,
        );
        let [x, y, w, h] = FONT_SELECTOR;
        rounded_all_corners(
            frame,
            FONT_SELECTOR,
            color([240, 249, 238], 0.60),
            h / 2.,
            0.,
        );
        rounded_all_corners(
            frame,
            FONT_SELECTOR,
            color([74, 130, 99], 0.25),
            h / 2.,
            0.8,
        );
        let (ink, _, lift) = self.settings_hover_style(FONT_SELECTOR);
        frame.text(
            format!("font_selector{}", target.index()),
            display_family(self.font_preferences.family(target)),
            [x + 14., y + 9. - lift, w - 53., 23.],
            16.,
            ink,
        );
        frame.text(
            "font_arrow",
            if self.font_dropdown == Some(target) {
                "▴"
            } else {
                "▾"
            },
            [x + w - 30., y + 8., 20., 26.],
            16.,
            ink,
        );
        self.buttons.push(Button {
            rect: FONT_SELECTOR,
            action: Action::FontDropdown(target),
        });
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
            self.labeled_settings_toggle(
                frame,
                &format!("font_effect{index}"),
                [815. + index as f32 * 115., 345., 108., 40.],
                label,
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
        let (label, dialogue_mode) = match self.font_preview_target {
            Some(FontTarget::Game) => ("中文字体", Some(TextMode::Chinese)),
            Some(FontTarget::Japanese) => ("日文字体", Some(TextMode::Japanese)),
            Some(FontTarget::Ui) => ("UI 字体", None),
            None => (
                self.settings.text_mode.label(),
                Some(self.settings.text_mode),
            ),
        };
        frame.text(
            "font_preview_label",
            format!("文本效果预览 · {label}"),
            [116., 469., 1048., 27.],
            18.,
            MUTED,
        );
        if let Some(mode) = dialogue_mode {
            rounded_all_corners(
                frame,
                [116., 501., 1048., 110.],
                color([62, 98, 82], self.settings.window_opacity),
                8.,
                0.,
            );
            let mut blocks = super::text::language_blocks(
                "「你喜欢这所学校吗？」",
                "「この学校は、好きですか」",
                mode,
                [136., 0., 1008., 62.],
                27.,
                1,
            );
            let first_y = blocks[0].rect[1];
            let last = blocks.last().unwrap();
            let text_height = last.rect[1] + last.rect[3] - first_y;
            let speaker_y = 501. + (110. - 31. - text_height) * 0.5;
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
                [136., speaker_y, 1008., 27.],
                18.,
                [223, 235, 255, 255],
            );
            frame.text.last_mut().unwrap().font = mode.primary();
            super::text::draw_blocks(frame, "font_preview0", &blocks, None, [242, 246, 254, 255]);
        } else {
            rounded_all_corners(
                frame,
                [116., 501., 1048., 110.],
                color([229, 242, 232], 0.94),
                8.,
                0.,
            );
            frame.text(
                "font_preview1",
                "开始游戏　继续游戏　环境设置\n保存故事　返回　CLANNAD 123",
                [136., 518., 1008., 78.],
                26.,
                INK,
            );
        }
        if let Some(target) = self.font_dropdown {
            self.draw_font_dropdown(frame, target);
        }
        if let Some(kind) = self.font_color_picker {
            self.draw_font_color_picker(frame, kind);
        }
    }

    fn draw_font_color_control(
        &mut self,
        frame: &mut Frame,
        index: usize,
        target: FontTarget,
        kind: FontColor,
    ) {
        let hit = [131. + index as f32 * 342., 398., 321., 42.];
        let [x, y, w, _] = hit;
        let (ink, scale, lift) = self.settings_hover_style(hit);
        let rgb = self.font_preferences.color(target, kind);
        let radius = 9. * scale;
        let cy = y + 21. - lift;
        let cx = x + 16.;
        rounded_all_corners(
            frame,
            [
                cx - radius - 1.5,
                cy - radius - 1.5,
                2. * radius + 3.,
                2. * radius + 3.,
            ],
            color([245, 254, 238], 0.9),
            radius + 1.5,
            0.,
        );
        rounded_all_corners(
            frame,
            [cx - radius, cy - radius, 2. * radius, 2. * radius],
            color(rgb, 1.),
            radius,
            0.,
        );
        let [r, g, b] = rgb;
        frame.text(
            format!("font_color{index}"),
            format!("{}   #{r:02X}{g:02X}{b:02X}", kind.label()),
            [x + 36., y + 10. - lift, w - 43., 27.],
            16.,
            ink,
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
            self.settings_slider(
                frame,
                &format!("color_channel{channel}_slider"),
                [405., y, 490., 36.],
                slider,
                true,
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
    fn preview_follows_the_last_font_or_subtitle_selection() {
        let (mut ui, path) = temporary_ui("font-preview-language");
        ui.perform(Action::Open(View::Fonts));
        for mode in TextMode::ALL {
            ui.perform(Action::TextMode(mode));
            for target in [FontTarget::Game, FontTarget::Japanese, FontTarget::Ui] {
                ui.perform(Action::FontEditTarget(target));
                let frame = ui.frame();
                assert_eq!(ui.settings.text_mode, mode);
                if target == FontTarget::Ui {
                    assert!(
                        frame
                            .text
                            .iter()
                            .any(|t| t.id == "font_preview1" && t.font == target)
                    );
                } else {
                    let sample = frame.text.iter().find(|t| t.id == "font_preview0").unwrap();
                    let speaker = frame
                        .text
                        .iter()
                        .find(|t| t.id == "font_preview_speaker")
                        .unwrap();
                    let (line, name) = if target == FontTarget::Japanese {
                        ("「この学校は、好きですか」", "女の子")
                    } else {
                        ("「你喜欢这所学校吗？」", "女孩")
                    };
                    assert_eq!((sample.font, sample.value.as_str()), (target, line));
                    assert_eq!((speaker.font, speaker.value.as_str()), (target, name));
                    assert!(!frame.text.iter().any(|t| t.id == "font_preview0.secondary"));
                }
                // Repeating the current subtitle selection must also restore its preview.
                ui.perform(Action::TextMode(mode));
                let frame = ui.frame();
                assert_eq!(ui.font_edit_target, target);
                let primary = frame.text.iter().find(|t| t.id == "font_preview0").unwrap();
                assert_eq!(primary.font, mode.primary());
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
