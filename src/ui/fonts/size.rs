use super::*;
use crate::fonts::{MAX_FONT_SIZE, MIN_FONT_SIZE};
use crate::ui::settings_input::{SLIDER_END_INSET, SliderHit};

pub(crate) struct SizeEditor {
    target: FontTarget,
    text: String,
    replace: bool,
    original: f32,
}

impl Ui {
    pub(crate) fn font_size_edit_active(&self) -> bool {
        matches!(
            self.view,
            super::super::View::Settings | super::super::View::Fonts
        ) && self.font_size_editor.is_some()
    }

    pub(crate) fn font_size_edit_rect(&self) -> Option<Rect> {
        self.buttons
            .iter()
            .find(|b| matches!(b.action, Action::FontSizeInput))
            .map(|b| b.rect)
    }

    pub(crate) fn begin_font_size_edit(&mut self) {
        let target = self.font_edit_target;
        let original = self.font_preferences.size(target);
        self.font_size_editor = Some(SizeEditor {
            target,
            text: (original as u8).to_string(),
            replace: true,
            original,
        });
        self.panel.focus = self.font_size_edit_rect();
    }

    pub(crate) fn finish_font_size_edit(&mut self) {
        let Some(editor) = self.font_size_editor.take() else {
            return;
        };
        let value = editor
            .text
            .parse::<u16>()
            .map(f32::from)
            .unwrap_or(editor.target.default_size());
        self.font_preferences.set_size(editor.target, value);
        self.font_preview_target = Some(editor.target);
        self.save_font_preferences();
    }

    pub(crate) fn type_font_size(&mut self, text: &str) {
        let digits: String = text.chars().filter(char::is_ascii_digit).collect();
        if digits.is_empty() {
            return;
        }
        let Some(editor) = self.font_size_editor.as_mut() else {
            return;
        };
        if editor.replace {
            editor.text.clear();
            editor.replace = false;
        }
        let remaining = 3usize.saturating_sub(editor.text.len());
        editor.text.extend(digits.chars().take(remaining));
        self.preview_font_size_input();
    }

    fn preview_font_size_input(&mut self) {
        let Some(editor) = &self.font_size_editor else {
            return;
        };
        if let Ok(value) = editor.text.parse::<u8>() {
            if (MIN_FONT_SIZE..=MAX_FONT_SIZE).contains(&value) {
                self.font_preferences
                    .set_size(editor.target, f32::from(value));
                self.font_preview_target = Some(editor.target);
                self.save_font_preferences();
            }
        }
    }

    pub(crate) fn font_size_key(&mut self, key: &Key) -> Option<Signal> {
        if self.font_size_edit_active() {
            match key {
                Key::Named(NamedKey::Escape) => {
                    let editor = self.font_size_editor.take().unwrap();
                    self.font_preferences
                        .set_size(editor.target, editor.original);
                    self.save_font_preferences();
                }
                Key::Named(NamedKey::Enter) => self.finish_font_size_edit(),
                Key::Named(NamedKey::Tab) => {
                    self.finish_font_size_edit();
                    return None;
                }
                Key::Named(NamedKey::Backspace | NamedKey::Delete) => {
                    let editor = self.font_size_editor.as_mut().unwrap();
                    if editor.replace {
                        editor.text.clear();
                        editor.replace = false;
                    } else {
                        editor.text.pop();
                    }
                    self.preview_font_size_input();
                }
                Key::Character(text) => self.type_font_size(text),
                _ => {}
            }
            return Some(Signal::None);
        }
        if self.font_dropdown.is_some() {
            let slider = self
                .panel
                .sliders
                .iter()
                .find(|s| {
                    matches!(s.target, SliderTarget::FontSize(_))
                        && self.panel.focus == Some(s.rect)
                })
                .copied();
            if let Some(slider) = slider {
                let old = self.slider_value(slider.target);
                let value = match key {
                    Key::Named(NamedKey::ArrowLeft) => old - 1.,
                    Key::Named(NamedKey::ArrowRight) => old + 1.,
                    Key::Named(NamedKey::Home) => f32::from(MIN_FONT_SIZE),
                    Key::Named(NamedKey::End) => f32::from(MAX_FONT_SIZE),
                    _ => return None,
                };
                return Some(self.change_setting(Self::slider_change(slider.target, value - old)));
            }
        }
        None
    }

    pub(crate) fn draw_font_size_control(&mut self, f: &mut Frame) {
        let target = self.font_edit_target;
        let value = self.font_preferences.size(target);
        let label = match target {
            FontTarget::Game => "中文字号",
            FontTarget::Japanese => "日文字号",
            FontTarget::Ui => "UI 字号",
        };
        let y = 578.;
        f.text("font_size_label", label, [684., y, 72., 22.], 14., INK);
        f.text(
            "font_size_default",
            format!("默认 {}", target.default_size() as u8),
            [684., y + 18., 72., 16.],
            10.,
            MUTED,
        );
        let hit = [769., y, 272., 30.];
        let left = hit[0] + SLIDER_END_INSET;
        let width = hit[2] - SLIDER_END_INSET * 2.;
        let fraction =
            (value - f32::from(MIN_FONT_SIZE)) / f32::from(MAX_FONT_SIZE - MIN_FONT_SIZE);
        f.rect([left, y + 14., width, 3.], color([74, 126, 96], 0.25));
        f.rect(
            [left, y + 14., width * fraction, 3.],
            color([53, 124, 90], 0.92),
        );
        let tick = (target.default_size() - f32::from(MIN_FONT_SIZE))
            / f32::from(MAX_FONT_SIZE - MIN_FONT_SIZE);
        f.rect(
            [left + tick * width, y + 23., 1., 4.],
            color([66, 116, 85], 0.65),
        );
        rounded_all_corners(
            f,
            [left + width * fraction - 6., y + 9., 12., 12.],
            color([242, 250, 235], 1.),
            6.,
            0.,
        );
        rounded_all_corners(
            f,
            [left + width * fraction - 6., y + 9., 12., 12.],
            color([58, 126, 91], 0.92),
            6.,
            1.5,
        );
        for (id, text, x) in [("min", MIN_FONT_SIZE, 748.), ("max", MAX_FONT_SIZE, 1046.)] {
            f.text(
                format!("font_size_{id}"),
                text.to_string(),
                [x, y + 5., 23., 22.],
                11.,
                MUTED,
            );
        }
        self.panel.sliders.push(SliderHit {
            rect: hit,
            target: SliderTarget::FontSize(target),
        });
        self.buttons.push(Button {
            rect: hit,
            action: Action::Slider(SliderTarget::FontSize(target)),
        });
        let field = [1072., y, 59., 29.];
        rounded_all_corners(f, field, color([244, 251, 237], 0.67), 6., 0.);
        rounded_all_corners(
            f,
            field,
            color(
                [74, 135, 99],
                if self.font_size_edit_active() {
                    0.9
                } else {
                    0.32
                },
            ),
            6.,
            1.,
        );
        let text = self.font_size_editor.as_ref().map_or_else(
            || (value as u8).to_string(),
            |editor| format!("{}{}", editor.text, if editor.replace { "" } else { "|" }),
        );
        f.text("font_size_input", text, [1076., y + 1., 35., 27.], 17., INK);
        f.text.last_mut().unwrap().font_size_is_final = true;
        f.text(
            "font_size_unit",
            "px",
            [1111., y + 8., 18., 19.],
            10.,
            MUTED,
        );
        self.buttons.push(Button {
            rect: field,
            action: Action::FontSizeInput,
        });
        let reset = [1139., y, 25., 29.];
        f.text("font_size_reset", "↶", [1141., y + 3., 23., 27.], 19., INK);
        self.buttons.push(Button {
            rect: reset,
            action: Action::FontSizeReset(target),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{View, tests::temporary_ui};

    #[test]
    fn font_size_inputs_are_independent_and_persist_without_changing_story() {
        let (mut ui, path) = temporary_ui("font-size-inputs");
        ui.perform(Action::Open(View::Fonts));
        let id = ui.engine.node().id.clone();
        let cursor = ui.director.cursor();
        for (target, value) in [
            (FontTarget::Game, 32),
            (FontTarget::Japanese, 24),
            (FontTarget::Ui, 23),
        ] {
            ui.perform(Action::FontEditTarget(target));
            ui.perform(Action::FontSizeInput);
            ui.type_font_size(&value.to_string());
            ui.font_size_key(&Key::Named(NamedKey::Enter));
        }
        let saved = crate::fonts::FontPreferences::load(&ui.font_preferences_path).unwrap();
        assert_eq!(
            (saved.game_size, saved.japanese_size, saved.ui_size),
            (32, 24, 23)
        );
        ui.perform(Action::FontSizeReset(FontTarget::Japanese));
        assert_eq!(
            (
                ui.font_preferences.game_size,
                ui.font_preferences.japanese_size,
                ui.font_preferences.ui_size
            ),
            (32, 27, 23)
        );
        assert_eq!(ui.engine.node().id, id);
        assert_eq!(ui.director.cursor(), cursor);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn font_size_typing_limits_cancel_and_target_switch_preserve_other_roles() {
        let (mut ui, path) = temporary_ui("font-size-limits");
        ui.perform(Action::Open(View::Fonts));
        ui.perform(Action::FontSizeInput);
        ui.type_font_size("4");
        assert_eq!(ui.font_preferences.game_size, 27);
        ui.type_font_size("1");
        assert_eq!(ui.font_preferences.game_size, 41);
        ui.font_size_key(&Key::Named(NamedKey::Escape));
        assert_eq!(ui.font_preferences.game_size, 27);
        ui.perform(Action::FontSizeInput);
        ui.type_font_size("999");
        ui.perform(Action::FontEditTarget(FontTarget::Japanese));
        assert_eq!(ui.font_preferences.game_size, MAX_FONT_SIZE);
        assert_eq!(ui.font_preferences.japanese_size, 27);
        ui.perform(Action::FontSizeInput);
        ui.type_font_size("1");
        ui.font_size_key(&Key::Named(NamedKey::Enter));
        assert_eq!(ui.font_preferences.japanese_size, MIN_FONT_SIZE);
        assert_eq!(ui.font_preferences.ui_size, 20);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn font_size_layout_reflows_bilingual_text_and_uses_size_only_once() {
        let (mut ui, path) = temporary_ui("font-size-layout");
        std::fs::create_dir_all(&path).unwrap();
        ui.perform(Action::Jump("hill.question".into()));
        ui.font_preferences.set_size(FontTarget::Game, 42.);
        ui.font_preferences.set_size(FontTarget::Japanese, 18.);
        ui.settings.text_mode = TextMode::BilingualChinese;
        let blocks = ui.dialogue_blocks();
        assert!(
            blocks
                .iter()
                .all(|b| b.rect[1] >= 0. && b.rect[1] + b.rect[3] <= 670.)
        );
        assert_eq!(
            blocks
                .iter()
                .find(|b| b.target == FontTarget::Game)
                .unwrap()
                .size,
            42.
        );
        assert!(
            (blocks
                .iter()
                .find(|b| b.target == FontTarget::Japanese)
                .unwrap()
                .size
                - 18. * 0.67)
                .abs()
                < 0.01
        );
        let mut f = Frame {
            fonts: ui.font_preferences.clone(),
            ..Default::default()
        };
        crate::ui::text::draw_blocks(&mut f, "dialogue", &blocks, None, [255; 4]);
        let body = f.text.iter().find(|t| t.id == "dialogue").unwrap();
        assert!(body.font_size_is_final);
        assert_eq!(body.effective_size(&f.fonts), body.size);
        ui.perform(Action::Open(View::Fonts));
        ui.frame();
        assert!(
            ui.buttons
                .iter()
                .any(|b| matches!(b.action, Action::FontSizeInput))
        );
        assert!(
            !ui.frame()
                .text
                .iter()
                .any(|t| t.id.starts_with("font_picker_action"))
        );
        std::fs::remove_dir_all(path).unwrap();
    }
}
