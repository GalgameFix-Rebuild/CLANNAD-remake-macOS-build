use super::{Action, Button, DEFAULT_FAMILY, FontTarget, Frame, INK, MUTED, Signal, Ui};
use winit::keyboard::{Key, NamedKey};

const VISIBLE_FONTS: usize = 7;
const OPTION_HEIGHT: f32 = 37.;
const FONT_SAMPLE: &str = "一期一会 春日物语 Aa123";

impl Ui {
    pub fn set_available_fonts(&mut self, mut families: Vec<String>) {
        families.retain(|family| family != DEFAULT_FAMILY);
        families.insert(0, DEFAULT_FAMILY.into());
        self.available_fonts = families;
        let mut missing = false;
        for target in [FontTarget::Game, FontTarget::Ui] {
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
        self.button(
            frame,
            "fonts_reset",
            "恢复默认",
            [900., 88., 160., 45.],
            Action::RequestReset(super::settings_input::ResetScope::Fonts),
            true,
            false,
        );
        for (target, label, description) in [
            (FontTarget::Game, "游戏字体", "对话、姓名、选项与历史正文"),
            (FontTarget::Ui, "界面字体", "菜单、按钮与系统提示"),
        ] {
            let column = target.index();
            let x = 115. + column as f32 * 535.;
            frame.text(
                format!("font_heading{column}"),
                label,
                [x, 180., 490., 42.],
                26.,
                INK,
            );
            frame.text(
                format!("font_description{column}"),
                description,
                [x, 224., 490., 30.],
                19.,
                MUTED,
            );
            let selector = [x, 270., 490., 46.];
            let opened = self.font_dropdown == Some(target);
            frame.rect(selector, [0.84, 0.88, 0.84, 0.7]);
            frame.rect(
                [x, 314., 490., 2.],
                [0.48, 0.36, 0.37, if opened { 0.7 } else { 0.3 }],
            );
            let family = display_family(self.font_preferences.family(target)).to_owned();
            self.button(
                frame,
                &format!("font_selector{column}"),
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
                .append_font_sample(FONT_SAMPLE, self.font_preferences.family(target));
            frame.text.last_mut().unwrap().rect[2] = 426.;
            frame.text.last_mut().unwrap().size = 18.;
            frame.text(
                format!("font_arrow{column}"),
                if opened { "▴" } else { "▾" },
                [x + 451., 278., 30., 32.],
                20.,
                INK,
            );

            for (outline, label) in [(false, "粗体"), (true, "描边")] {
                let enabled = if outline {
                    self.font_preferences.outline(target)
                } else {
                    self.font_preferences.bold(target)
                };
                let rect = [x + if outline { 250. } else { 0. }, 340., 240., 36.];
                self.settings_check(
                    frame,
                    &format!("font_style{column}_{outline}"),
                    label,
                    rect,
                    enabled,
                    Action::FontStyle(target, outline),
                );
            }
            frame.text(
                format!("font_preview_label{column}"),
                "预览",
                [x, 402., 490., 30.],
                18.,
                MUTED,
            );
            if target == FontTarget::Game {
                self.settings_preview(frame, "font", [x + 75., 432., 340., 191.], false);
                frame.text.last_mut().unwrap().id = "font_preview0".into();
            } else {
                frame.rect([x, 444., 490., 150.], [0.87, 0.89, 0.84, 0.65]);
                frame.text(
                    "font_preview1",
                    "开始游戏　继续游戏　环境设置\n保存故事　返回　CLANNAD 123",
                    [x + 14., 463., 464., 110.],
                    22.,
                    INK,
                );
            }
        }
        frame.text(
            "font_help",
            "自动保存　·　Tab 切换焦点　方向键浏览字体　Esc 收起或返回",
            [115., 633., 1030., 30.],
            18.,
            MUTED,
        );
        if let Some(target) = self.font_dropdown {
            self.draw_font_dropdown(frame, target);
        }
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
        let x = 115. + target.index() as f32 * 535.;
        let count = self.available_fonts.len().min(VISIBLE_FONTS);
        let height = count as f32 * OPTION_HEIGHT;
        frame.begin_overlay();
        frame.rect([x + 4., 323., 490., height + 32.], [0.08, 0.15, 0.17, 0.2]);
        frame.rect([x, 319., 490., height + 32.], [0.98, 0.98, 0.95, 1.]);
        frame.rect([x, 319., 490., 1.], [0.56, 0.61, 0.55, 0.6]);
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
                323. + row as f32 * OPTION_HEIGHT,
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
                .append_font_sample(FONT_SAMPLE, &family);
            frame.text.last_mut().unwrap().size = 18.;
        }
        if self.available_fonts.len() > VISIBLE_FONTS {
            let track = count as f32 * OPTION_HEIGHT;
            let thumb = track * VISIBLE_FONTS as f32 / self.available_fonts.len() as f32;
            let top = self.font_dropdown_offset as f32
                / (self.available_fonts.len() - VISIBLE_FONTS) as f32
                * (track - thumb);
            frame.rect([x + 481., 323., 4., track], [0.69, 0.74, 0.69, 0.35]);
            frame.rect([x + 481., 323. + top, 4., thumb], [0.38, 0.47, 0.41, 0.8]);
        }
        frame.text(
            "font_dropdown_position",
            format!(
                "{}–{} / {}",
                self.font_dropdown_offset + 1,
                self.font_dropdown_offset + count,
                self.available_fonts.len()
            ),
            [x + 14., 325. + height, 460., 25.],
            14.,
            MUTED,
        );
    }
}

fn display_family(family: &str) -> &str {
    if family == DEFAULT_FAMILY {
        "默认 · 思源宋体"
    } else {
        family
    }
}

#[cfg(test)]
mod tests {
    use super::super::{View, tests::temporary_ui};
    use super::*;
    use crate::fonts::FontPreferences;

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
        assert_eq!(ui.view, View::Fonts);
        assert_eq!(ui.font_dropdown, None);
        ui.perform(Action::Back);
        assert_eq!(ui.view, View::Settings);
        std::fs::remove_dir_all(path).unwrap();
    }
}
