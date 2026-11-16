use super::{Frame, Rect, Ui};
use crate::fonts::{FontTarget, TextMode};
use clannad_remake::story::Node;
use unicode_segmentation::UnicodeSegmentation;

const LANGUAGE_GAP: f32 = 6.;

pub(super) struct LanguageBlock {
    pub target: FontTarget,
    pub text: String,
    pub rect: Rect,
    pub size: f32,
}

pub(super) fn source_text(node: &Node, target: FontTarget) -> &str {
    if target == FontTarget::Japanese {
        node.japanese()
    } else {
        &node.text
    }
}

fn lines(text: &str, width: f32, size: f32) -> usize {
    // Leave a little room for font-specific punctuation and word boundaries.
    let capacity = width * 0.92 / size;
    text.split('\n')
        .map(|line| {
            let units: f32 = line
                .graphemes(true)
                .map(|g| if g.is_ascii() { 0.65 } else { 1. })
                .sum();
            (units / capacity).ceil().max(1.) as usize
        })
        .sum()
}

pub(super) fn text_height(
    zh: &str,
    ja: &str,
    mode: TextMode,
    width: f32,
    size: f32,
    min_primary_lines: usize,
) -> f32 {
    mode.languages()
        .iter()
        .map(|&target| {
            let primary = target == mode.primary();
            let font_size = size * if primary { 1. } else { 0.67 };
            let text = if target == FontTarget::Japanese {
                ja
            } else {
                zh
            };
            lines(text, width, font_size).max(if primary { min_primary_lines } else { 1 }) as f32
                * font_size
                * 1.5
        })
        .sum::<f32>()
        + if mode.bilingual() { LANGUAGE_GAP } else { 0. }
}

pub(super) fn language_blocks(
    zh: &str,
    ja: &str,
    mode: TextMode,
    rect: Rect,
    mut size: f32,
    min_primary_lines: usize,
) -> Vec<LanguageBlock> {
    while text_height(zh, ja, mode, rect[2], size, min_primary_lines) > rect[3] && size > 10. {
        size *= 0.94;
    }
    let mut y =
        rect[1] + (rect[3] - text_height(zh, ja, mode, rect[2], size, min_primary_lines)).max(0.);
    mode.languages()
        .iter()
        .map(|&target| {
            let primary = target == mode.primary();
            let font_size = size * if primary { 1. } else { 0.67 };
            let text = if target == FontTarget::Japanese {
                ja
            } else {
                zh
            };
            let height =
                lines(text, rect[2], font_size).max(if primary { min_primary_lines } else { 1 })
                    as f32
                    * font_size
                    * 1.5;
            let block = LanguageBlock {
                target,
                text: text.into(),
                rect: [rect[0], y, rect[2], height],
                size: font_size,
            };
            y += height + if primary { 0. } else { LANGUAGE_GAP };
            block
        })
        .collect()
}

pub(super) fn draw_blocks(
    frame: &mut Frame,
    id: &str,
    blocks: &[LanguageBlock],
    visible: Option<usize>,
    color: [u8; 4],
) {
    for (index, block) in blocks.iter().enumerate() {
        let value = visible.map_or_else(
            || block.text.clone(),
            |count| block.text.graphemes(true).take(count).collect(),
        );
        frame.text(
            if index + 1 == blocks.len() {
                id.to_owned()
            } else {
                format!("{id}.secondary")
            },
            value,
            block.rect,
            block.size,
            color,
        );
        frame.text.last_mut().unwrap().font = block.target;
    }
}

impl Ui {
    pub(super) fn displayed_character_count(&self) -> usize {
        self.settings
            .text_mode
            .languages()
            .iter()
            .map(|&target| {
                source_text(self.engine.node(), target)
                    .graphemes(true)
                    .count()
            })
            .max()
            .unwrap_or(0)
    }
    pub(super) fn dialogue_blocks(&self) -> Vec<LanguageBlock> {
        let node = self.engine.node();
        let height = text_height(
            &node.text,
            node.japanese(),
            self.settings.text_mode,
            1080.,
            node.text_size,
            2,
        )
        .min(360.);
        language_blocks(
            &node.text,
            node.japanese(),
            self.settings.text_mode,
            [100., 669. - height, 1080., height],
            node.text_size,
            2,
        )
    }
    pub(super) fn dialogue_speaker(&self, node: &Node) -> String {
        let main = if self.settings.text_mode.primary() == FontTarget::Japanese {
            node.speaker_japanese()
        } else {
            &node.speaker
        };
        let secondary = if self.settings.text_mode.primary() == FontTarget::Japanese {
            &node.speaker
        } else {
            node.speaker_japanese()
        };
        if self.settings.text_mode.bilingual() && secondary != main && !secondary.is_empty() {
            format!("{secondary} / {main}")
        } else {
            main.to_owned()
        }
    }
    pub(super) fn history_page_size(&self) -> usize {
        if self.settings.text_mode.bilingual() {
            3
        } else {
            5
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fonts::{FontColor, FontPreferences};
    use crate::ui::{Action, View, tests::temporary_ui};

    #[test]
    fn four_modes_use_official_text_and_put_the_larger_primary_language_below() {
        let (mut ui, path) = temporary_ui("bilingual-four-modes");
        ui.perform(Action::Jump("hill.question".into()));
        ui.director.now_ms += 500;
        let saved = ui.engine.snapshot();
        for mode in TextMode::ALL {
            ui.perform(Action::TextMode(mode));
            let frame = ui.frame();
            let primary = frame.text.iter().find(|t| t.id == "dialogue").unwrap();
            assert_eq!(primary.font, mode.primary());
            assert_eq!(
                primary.value,
                if mode.primary() == FontTarget::Japanese {
                    "「この学校は、好きですか」"
                } else {
                    "「你喜欢这所学校吗？」"
                }
            );
            let secondary = frame.text.iter().find(|t| t.id == "dialogue.secondary");
            assert_eq!(secondary.is_some(), mode.bilingual());
            if let Some(secondary) = secondary {
                assert!(primary.rect[1] >= secondary.rect[1] + secondary.rect[3]);
                assert!(primary.size > secondary.size);
                assert_ne!(primary.font, secondary.font);
            }
            assert_eq!(ui.engine.snapshot(), saved);
        }
        assert_eq!(
            Ui::new(path.clone()).unwrap().settings.text_mode,
            TextMode::BilingualJapanese
        );
        ui.save(1);
        ui.perform(Action::Open(View::Save));
        let preview = ui.frame();
        let saved_text = preview.text.iter().find(|t| t.id == "slot_1_body").unwrap();
        assert_eq!(saved_text.value, "「この学校は、好きですか」");
        assert_eq!(saved_text.font, FontTarget::Japanese);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn language_styles_persist_independently_and_choices_use_japanese_source_ids() {
        let (mut ui, path) = temporary_ui("bilingual-styles");
        ui.font_preferences
            .set_color(FontTarget::Game, FontColor::Text, [255, 230, 180]);
        ui.font_preferences
            .set_color(FontTarget::Japanese, FontColor::Text, [165, 215, 255]);
        ui.font_preferences
            .set_color(FontTarget::Japanese, FontColor::Shadow, [18, 35, 70]);
        ui.perform(Action::FontShadow(FontTarget::Japanese));
        let loaded = FontPreferences::load(&ui.font_preferences_path).unwrap();
        assert_eq!(
            loaded.color(FontTarget::Game, FontColor::Text),
            [255, 230, 180]
        );
        assert_eq!(
            loaded.color(FontTarget::Japanese, FontColor::Text),
            [165, 215, 255]
        );
        assert!(!loaded.shadow(FontTarget::Game));
        assert!(loaded.shadow(FontTarget::Japanese));
        ui.perform(Action::TextMode(TextMode::BilingualJapanese));
        ui.perform(Action::Jump("chapter1.02390".into()));
        ui.perform(Action::Advance);
        ui.tick_choices(220);
        let frame = ui.frame();
        let primary = frame.text.iter().find(|t| t.id == "choice0").unwrap();
        let secondary = frame
            .text
            .iter()
            .find(|t| t.id == "choice0.secondary")
            .unwrap();
        assert_eq!(primary.font, FontTarget::Japanese);
        assert_eq!(secondary.font, FontTarget::Game);
        assert!(primary.rect[1] > secondary.rect[1]);
        assert!(primary.size > secondary.size);
        assert_eq!(
            primary.value,
            ui.engine
                .japanese_choice(ui.director.choice_options()[0].text_id)
                .unwrap()
        );
        ui.perform(Action::Choice(0));
        ui.perform(Action::Open(View::History));
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id.starts_with("history_text") && t.font == FontTarget::Japanese)
        );
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn bilingual_choice_menus_fit_above_the_speaker_and_color_drag_closes_cleanly() {
        let (mut ui, path) = temporary_ui("bilingual-choice-bounds");
        let menus = ["chapter1.02390", "chapter1.02520"];
        let mut checked = 0;
        for mode in [TextMode::BilingualChinese, TextMode::BilingualJapanese] {
            ui.settings.text_mode = mode;
            for id in &menus {
                ui.perform(Action::Jump((*id).into()));
                ui.perform(Action::Advance);
                ui.tick_choices(220);
                ui.frame();
                for button in ui
                    .buttons
                    .iter()
                    .filter(|b| matches!(b.action, Action::Choice(_)))
                {
                    assert!(button.rect[1] >= 0.);
                    assert!(
                        button.rect[1] + button.rect[3] < ui.dialogue_blocks()[0].rect[1] - 58.
                    );
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 8);
        ui.perform(Action::Open(View::Settings));
        ui.perform(Action::SettingsTab(5));
        ui.perform(Action::OpenFontColor(FontColor::Text));
        ui.frame();
        let slider = ui.panel.sliders[0];
        ui.cursor = (slider.rect[0] + 100., slider.rect[1] + 15.);
        ui.slider_pressed();
        assert!(ui.panel.dragging.is_some());
        ui.perform(Action::Back);
        assert!(ui.panel.dragging.is_none());
        assert!(ui.font_color_picker.is_none());
        assert_eq!(
            FontPreferences::load(&ui.font_preferences_path).unwrap(),
            ui.font_preferences
        );
        std::fs::remove_dir_all(path).unwrap();
    }
}
