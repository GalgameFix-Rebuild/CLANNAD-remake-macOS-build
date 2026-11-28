//! Story choices share typography with dialogue, with their own visual treatment.
use super::{Action, Button, Frame, Rect, Signal, Ui, View, contains};

use winit::keyboard::{Key, NamedKey};

const WIDTH: f32 = 560.;
const FONT_SIZE: f32 = 23.;
const TEXT_INSET: f32 = 76.;
const HEIGHT: f32 = 36.;
const GAP: f32 = 12.;
const BOTTOM: f32 = 520.;

#[derive(Default)]
pub(super) struct ChoiceState {
    event: Option<usize>,
    elapsed_ms: u64,
    selection: Option<usize>,
    keyboard_focus: bool,
    emphasis: Vec<f32>,
    last_focus: Option<usize>,
    bilingual: bool,
    bottom: f32,
    row_height: f32,
}
impl ChoiceState {
    fn sync(&mut self, event: usize, count: usize) {
        if count == 0 {
            *self = Self::default();
        } else if self.event != Some(event) || self.emphasis.len() != count {
            *self = Self {
                event: Some(event),
                emphasis: vec![0.; count],
                ..Self::default()
            };
        }
    }
    pub(super) fn focused(&self, pointer: (f32, f32)) -> Option<usize> {
        if self.keyboard_focus {
            self.selection
        } else {
            (0..self.emphasis.len()).find(|&i| {
                contains(
                    choice_rect_mode(i, self.emphasis.len(), self.bilingual, self.bottom, self.row_height),
                    pointer,
                )
            })
        }
    }
    fn focus_changed(&mut self, pointer: (f32, f32)) -> bool {
        let focused = self.focused(pointer);
        let entered = focused.is_some() && focused != self.last_focus;
        self.last_focus = focused;
        entered
    }
}

#[cfg(test)]
fn choice_rect(index: usize, count: usize) -> Rect {
    choice_rect_mode(index, count, false, BOTTOM, 0.)
}

fn choice_rect_mode(index: usize, count: usize, bilingual: bool, bottom: f32, row_height: f32) -> Rect {
    let bottom = if bottom > 0. { bottom } else { BOTTOM };
    let height = if row_height > 0. { row_height } else if bilingual {
        if count >= 5 { 64. } else { 72. }
    } else {
        HEIGHT
    };
    let width = if bilingual { 760. } else { WIDTH };
    let total = count as f32 * height + count.saturating_sub(1) as f32 * GAP;
    [
        (1280. - width) * 0.5,
        bottom - total + index as f32 * (height + GAP),
        width,
        height,
    ]
}

impl Ui {
    fn update_choice_layout(&mut self) {
        let count = self.director.choice_options().len();
        self.choices.bilingual = self.settings.text_mode.bilingual();
        let scale = self.settings.text_mode.languages().iter()
            .map(|&target| self.font_preferences.size_scale(target)).fold(0., f32::max);
        self.choices.bottom = if self.choices.bilingual || (scale - 1.).abs() > 0.001 {
            (self.dialogue_blocks()[0].rect[1] - (25. * self.font_preferences.size_scale(self.settings.text_mode.primary()) * 1.5 + 28.).max(70.)).min(BOTTOM)
        } else { BOTTOM };
        let base = if self.choices.bilingual { if count >= 5 { 64. } else { 72. } } else { HEIGHT };
        let available = (self.choices.bottom - 20. - count.saturating_sub(1) as f32 * GAP) / count.max(1) as f32;
        self.choices.row_height = (base * scale).min(available).max(20.);
    }
    pub(super) fn choice_pointer_moved(&mut self, pointer: (f32, f32)) {
        self.choices
            .sync(self.director.cursor(), self.director.choice_options().len());
        self.update_choice_layout();
        self.choices.keyboard_focus = false;
        if self.view != View::Play {
            self.choices.last_focus = None;
            return;
        }
        self.sound_choice_focus(pointer);
    }

    fn sound_choice_focus(&mut self, pointer: (f32, f32)) {
        if self.choices.focus_changed(pointer) {
            self.audio.play_choice_hover();
        }
    }

    pub(super) fn tick_choices(&mut self, delta: u64) {
        let count = self.director.choice_options().len();
        self.choices.sync(self.director.cursor(), count);
        self.update_choice_layout();
        if self.view != View::Play || count == 0 {
            return;
        }
        self.choices.elapsed_ms = self.choices.elapsed_ms.saturating_add(delta).min(220);
        let focused = self.choices.focused(self.cursor);
        let blend = 1. - (-(delta as f32) / 55.).exp();
        for (index, emphasis) in self.choices.emphasis.iter_mut().enumerate() {
            let target = if focused == Some(index) { 1. } else { 0. };
            *emphasis += (target - *emphasis) * blend;
            if (*emphasis - target).abs() < 0.001 {
                *emphasis = target;
            }
        }
    }

    pub(super) fn choice_key(&mut self, key: &Key) -> Option<Signal> {
        let count = self.director.choice_options().len();
        if count == 0 {
            return None;
        }
        self.choices.sync(self.director.cursor(), count);
        self.update_choice_layout();
        match key {
            Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown) => {
                let down = matches!(key, Key::Named(NamedKey::ArrowDown));
                let focused = self.choices.focused(self.cursor);
                self.choices.selection = Some(match (focused, down) {
                    (Some(i), true) => (i + 1) % count,
                    (Some(i), false) => (i + count - 1) % count,
                    (None, true) => 0,
                    (None, false) => count - 1,
                });
                self.choices.keyboard_focus = true;
                self.sound_choice_focus(self.cursor);
                Some(Signal::None)
            }
            Key::Named(NamedKey::Enter) => {
                // A continuation key cannot accidentally accept a new choice.
                if let Some(index) = self.choices.focused(self.cursor) {
                    return Some(self.perform(Action::Choice(index)));
                }
                Some(Signal::None)
            }
            _ => None,
        }
    }

    pub(super) fn draw_choices(&mut self, frame: &mut Frame) {
        if self.view != View::Play {
            return;
        }
        let count = self.director.choice_options().len();
        if count == 0 {
            return;
        }
        self.choices.sync(self.director.cursor(), count);
        self.update_choice_layout();
        let progress = if self.settings.no_window_animation {
            1.
        } else {
            (self.choices.elapsed_ms as f32 / 220.).min(1.)
        };
        let alpha = 1. - (1. - progress).powi(3);
        for (index, option) in self.director.choice_options().iter().enumerate() {
            let rect = choice_rect_mode(index, count, self.choices.bilingual, self.choices.bottom, self.choices.row_height);
            let [x, top, w, h] = rect;
            let y = top + (1. - alpha) * 6.;
            let active = self.choices.emphasis[index];
            let pale = [
                0.91 - active * 0.14,
                0.97 - active * 0.04,
                1.,
                (0.82 + active * 0.12) * alpha,
            ];
            let blue = [
                0.78 - active * 0.14,
                0.90 - active * 0.04,
                0.97,
                (0.86 + active * 0.10) * alpha,
            ];
            // Feathered ends keep the scenery visible; the centre stays legible.
            frame.horizontal_gradient([x, y, 36., h], [pale[0], pale[1], pale[2], 0.], pale);
            frame.horizontal_gradient([x + 36., y, w - 72., h], pale, blue);
            frame.horizontal_gradient(
                [x + w - 36., y, 36., h],
                blue,
                [blue[0], blue[1], blue[2], 0.],
            );
            frame.horizontal_gradient(
                [x + 36., y, (w - 72.) * 0.5, 1.],
                [1., 1., 1., 0.],
                [1., 1., 1., 0.75 * alpha],
            );
            frame.horizontal_gradient(
                [x + w * 0.5, y, (w - 72.) * 0.5, 1.],
                [1., 1., 1., 0.75 * alpha],
                [1., 1., 1., 0.],
            );
            frame.rect(
                [x + 60., y + h - 1., w - 120., 1.],
                [0.32, 0.58, 0.73, (0.12 + active * 0.35) * alpha],
            );
            frame.text(
                format!("choice_focus{index}"),
                "◇",
                [x + 46., y + (h - 22.5) * 0.5, 24., 22.5],
                15.,
                [40, 101, 130, (255. * active * alpha) as u8],
            );
            let japanese = self
                .engine
                .japanese_choice(option.text_id)
                .unwrap_or(&option.text);
            let suffix = option.level_suffix(&self.director.state.flags);
            let chinese = format!("{}{suffix}", option.text);
            let japanese = format!("{japanese}{suffix}");
            let blocks = super::text::language_blocks(
                &chinese,
                &japanese,
                self.settings.text_mode,
                [x + TEXT_INSET, y + 1., w - TEXT_INSET * 2., h],
                FONT_SIZE,
                1, &self.font_preferences,
            );
            let text_start = frame.text.len();
            super::text::draw_blocks(
                frame,
                &format!("choice{index}"),
                &blocks,
                None,
                [
                    42 - (active * 20.) as u8,
                    66 + (active * 12.) as u8,
                    84 + (active * 25.) as u8,
                    (255. * alpha) as u8,
                ],
            );
            for text in &mut frame.text[text_start..] {
                text.style.centered = true;
                text.style.tracking = 0.04;
            }
            // Geometry is stable throughout the entrance and hover transition.
            self.buttons.push(Button {
                rect,
                action: Action::Choice(index),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fonts::FontTarget;

    #[test]
    fn focus_sound_fires_on_entry_or_change_but_not_motion_or_exit() {
        let mut state = ChoiceState::default();
        state.sync(10, 2);
        assert!(state.focus_changed((640., 454.)));
        assert!(!state.focus_changed((650., 455.)));
        assert!(!state.focus_changed((650., 455.)));
        assert!(state.focus_changed((640., 502.)));
        assert!(!state.focus_changed((640., 478.))); // Gap.
        assert!(state.focus_changed((640., 502.))); // Re-enter.
        state.keyboard_focus = true;
        state.selection = Some(1);
        assert!(!state.focus_changed((-1., -1.))); // Same item, new input mode.
        state.selection = Some(0);
        assert!(state.focus_changed((-1., -1.)));
        assert!(!state.focus_changed((-1., -1.)));
        state.sync(11, 0);
        assert!(!state.focus_changed((640., 454.)));
    }

    #[test]
    fn keyboard_requires_focus_and_selects_the_same_branch_as_mouse() {
        let (mut ui, path) = super::super::tests::temporary_ui("choice-keyboard");
        ui.perform(Action::Jump("chapter1.02520".into()));
        ui.perform(Action::Advance);
        assert_eq!(ui.director.choice_options().len(), 2);
        let saved = ui.director.snapshot();
        ui.menu_key(&Key::Named(NamedKey::Enter));
        assert_eq!(ui.director.snapshot(), saved);
        ui.menu_key(&Key::Named(NamedKey::ArrowUp));
        assert_eq!(ui.choices.selection, Some(1));
        ui.menu_key(&Key::Named(NamedKey::ArrowDown));
        assert_eq!(ui.choices.selection, Some(0));
        ui.menu_key(&Key::Named(NamedKey::Space));
        assert!(ui.hidden);
        assert_eq!(ui.director.snapshot(), saved);
        ui.menu_key(&Key::Named(NamedKey::Space));
        assert!(!ui.hidden);
        assert_eq!(ui.director.snapshot(), saved);
        ui.menu_key(&Key::Named(NamedKey::Enter));
        assert_eq!(ui.engine.node().id, "chapter1.02900");
        if path.exists() {
            std::fs::remove_dir_all(path).unwrap();
        }
    }

    #[test]
    fn pointer_and_reentry_clear_stale_choice_focus() {
        let (mut ui, path) = super::super::tests::temporary_ui("choice-focus");
        ui.perform(Action::Jump("chapter1.02520".into()));
        ui.perform(Action::Advance);
        ui.tick_choices(220);
        ui.menu_key(&Key::Named(NamedKey::ArrowDown));
        assert_eq!(ui.choices.focused(ui.cursor), Some(0));
        ui.pointer_moved((10., 10.));
        assert_eq!(ui.choices.focused(ui.cursor), None);
        let frame = ui.frame();
        assert_eq!(
            frame
                .text
                .iter()
                .filter(|t| t.id == "choice0" && t.font == FontTarget::Game)
                .count(),
            1
        );
        let rect = choice_rect(1, 2);
        ui.pointer_moved((rect[0] + 200., rect[1] + 20.));
        assert_eq!(ui.choices.focused(ui.cursor), Some(1));
        ui.perform(Action::Choice(1));
        ui.tick_choices(220);
        ui.perform(Action::Jump("chapter1.02520".into()));
        ui.perform(Action::Advance);
        ui.pointer_moved((-1., -1.));
        ui.tick_choices(220);
        assert_eq!(ui.choices.focused(ui.cursor), None);
        if path.exists() {
            std::fs::remove_dir_all(path).unwrap();
        }
    }
}
