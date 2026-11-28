use super::{Frame, Rect, Ui};
use crate::fonts::{FontPreferences, FontTarget, TextMode};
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

pub(super) fn lines(text: &str, width: f32, size: f32) -> usize {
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
    fonts: &FontPreferences,
) -> f32 {
    mode.languages()
        .iter()
        .map(|&target| {
            let primary = target == mode.primary();
            let font_size = size * fonts.size_scale(target) * if primary { 1. } else { 0.67 };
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
    fonts: &FontPreferences,
) -> Vec<LanguageBlock> {
    while text_height(zh, ja, mode, rect[2], size, min_primary_lines, fonts) > rect[3] && size > 10. {
        size *= 0.94;
    }
    let mut y =
        rect[1] + (rect[3] - text_height(zh, ja, mode, rect[2], size, min_primary_lines, fonts)).max(0.);
    mode.languages()
        .iter()
        .map(|&target| {
            let primary = target == mode.primary();
            let font_size = size * fonts.size_scale(target) * if primary { 1. } else { 0.67 };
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

pub(super) fn story_dialogue_blocks(zh: &str, ja: &str, mode: TextMode, size: f32, fonts: &FontPreferences) -> Vec<LanguageBlock> {
    let height = text_height(zh, ja, mode, 1080., size, 2, fonts).min(360.);
    language_blocks(zh, ja, mode, [100., 669. - height, 1080., height], size, 2, fonts)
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
        frame.text.last_mut().unwrap().font_size_is_final = true;
    }
}

pub(super) fn resolve_names(
    value: &str,
    japanese: bool,
    flags: &std::collections::HashMap<String, i32>,
) -> String {
    let named = |flag: &str| flags.get(flag).copied().unwrap_or(0) == 1;
    let nagisa = if named("@名前＿渚＿渚") {
        "渚"
    } else {
        "古河"
    };
    let address_nagisa = if named("@呼称＿朋也→渚＿渚") {
        "渚"
    } else {
        "古河"
    };
    let address_tomoya = match (named("@呼称＿渚→朋也＿朋也くん"), japanese) {
        (true, true) => "朋也くん",
        (true, false) => "朋也君",
        (false, true) => "岡崎さん",
        (false, false) => "冈崎同学",
    };
    let address_sanae = match (named("@呼称＿早苗→朋也＿朋也さん"), japanese) {
        (true, true) => "朋也さん",
        (true, false) => "朋也",
        (false, true) => "岡崎さん",
        (false, false) => "冈崎同学",
    };
    // Original Chinese localization uses the teacher form for both name slots.
    let address_kouko = match (named("@呼称＿朋也→公子＿伊吹先生"), japanese) {
        (true, true) => "伊吹先生",
        (false, true) => "伊吹さん",
        (_, false) => "伊吹老师",
    };
    value
        .replace("《＄呼称＿朋也→渚》", address_nagisa)
        .replace("《＄呼称＿渚→朋也》", address_tomoya)
        .replace("《＄呼称＿早苗→朋也》", address_sanae)
        .replace("《＄呼称＿朋也→公子》", address_kouko)
        .replace("＄名前＿渚", nagisa)
        // The Fuko scripts use short aliases for the same saved name slots.
        .replace("＄渚", nagisa)
        .replace("＄朋也くん", address_tomoya)
        .replace("＄朋也君", address_tomoya)
        .replace(
            "＄名前＿秋生",
            if named("@名前＿秋生＿秋生") {
                "秋生"
            } else if japanese {
                "男"
            } else {
                "男人"
            },
        )
}

impl Ui {
    pub(super) fn resolve_node_names(&self, node: &Node, value: &str, japanese: bool) -> String {
        let flags = if self.director.state.message.as_deref() == Some(node.id.as_str()) {
            &self.director.state.flags
        } else {
            self.direction_history
                .iter()
                .rev()
                .find(|s| s.state.message.as_deref() == Some(node.id.as_str()))
                .map(|s| &s.state.flags)
                .unwrap_or(&self.director.state.flags)
        };
        resolve_names(value, japanese, flags)
    }

    pub(super) fn displayed_character_count(&self) -> usize {
        self.settings
            .text_mode
            .languages()
            .iter()
            .map(|&target| {
                self.resolve_node_names(
                    self.engine.node(),
                    source_text(self.engine.node(), target),
                    target == FontTarget::Japanese,
                )
                .graphemes(true)
                .count()
            })
            .max()
            .unwrap_or(0)
    }
    pub(super) fn dialogue_blocks(&self) -> Vec<LanguageBlock> {
        let node = self.engine.node();
        let zh = self.resolve_node_names(node, &node.text, false);
        let ja = self.resolve_node_names(node, node.japanese(), true);
        story_dialogue_blocks(&zh, &ja, self.settings.text_mode, node.text_size, &self.font_preferences)
    }
    pub(super) fn dialogue_speaker(&self, node: &Node) -> String {
        let zh = self.resolve_node_names(node, &node.speaker, false);
        let ja = self.resolve_node_names(node, node.speaker_japanese(), true);
        let main = if self.settings.text_mode.primary() == FontTarget::Japanese {
            &ja
        } else {
            &zh
        };
        let secondary = if self.settings.text_mode.primary() == FontTarget::Japanese {
            &zh
        } else {
            &ja
        };
        if self.settings.text_mode.bilingual() && secondary != main && !secondary.is_empty() {
            format!("{secondary} / {main}")
        } else {
            main.to_string()
        }
    }

}

#[cfg(test)]
mod tests {
    #[test]
    fn transfer_caption_keeps_the_name_and_language_font_and_beams_keep_direction() {
        let (mut ui, path) = temporary_ui("transfer-caption");
        ui.perform(Action::Jump("chapter1.00700".into()));
        for (mode, expected, font, direction) in [
            (
                crate::fonts::TextMode::Chinese,
                "春原阳平",
                crate::fonts::FontTarget::Game,
                -1,
            ),
            (
                crate::fonts::TextMode::Japanese,
                "春原陽平",
                crate::fonts::FontTarget::Japanese,
                1,
            ),
        ] {
            ui.settings.text_mode = mode;
            let now = ui.director.now_ms;
            ui.director.state.effects=serde_json::from_value(serde_json::json!({
                "transfer_student":{"text":"神秘的转校生","japanese":"謎の転校生","started_ms":now,"duration_ms":4544},
                "diagonal_beam":[now,352,direction]
            })).unwrap();
            let frame = ui.frame();
            let name = frame.text.iter().find(|t| t.id == "transfer.name").unwrap();
            assert_eq!(name.value, expected);
            assert_eq!(name.font, font);
            assert!(
                frame
                    .quads
                    .iter()
                    .any(|q| (q.rotation - direction as f32 * -0.38).abs() < 0.001)
            );
        }
        if path.exists() {
            std::fs::remove_dir_all(path).unwrap();
        }
    }

    #[test]
    fn may11_sanae_names_follow_each_history_lines_flags() {
        let (mut ui, path) = temporary_ui("may11-sanae");
        let mut node = ui.engine.node().clone();
        node.id = "before-sanae-name".into();
        let mut old = ui.director.snapshot();
        old.state.message = Some(node.id.clone());
        old.state.flags.clear();
        ui.direction_history.push(old);
        ui.director
            .state
            .flags
            .insert("@呼称＿早苗→朋也＿朋也さん".into(), 1);
        ui.director.state.message = Some("after-sanae-name".into());
        let value = "《＄呼称＿早苗→朋也》";
        assert_eq!(ui.resolve_node_names(&node, value, false), "冈崎同学");
        assert_eq!(ui.resolve_node_names(&node, value, true), "岡崎さん");
        node.id = "after-sanae-name".into();
        assert_eq!(ui.resolve_node_names(&node, value, false), "朋也");
        assert_eq!(ui.resolve_node_names(&node, value, true), "朋也さん");
        std::fs::remove_dir_all(path).ok();
    }

    #[test]
    fn route_names_use_each_lines_saved_flags_in_both_languages() {
        let (mut ui, path) = temporary_ui("route-names");
        let mut node = ui.engine.node().clone();
        node.id = "old-name".into();
        let mut old = ui.director.snapshot();
        old.state.message = Some(node.id.clone());
        old.state.flags.clear();
        ui.direction_history.push(old);
        for flag in [
            "@名前＿渚＿渚",
            "@呼称＿朋也→渚＿渚",
            "@呼称＿渚→朋也＿朋也くん",
        ] {
            ui.director.state.flags.insert(flag.into(), 1);
        }
        ui.director.state.message = Some("current-name".into());
        let text = "＄名前＿渚:《＄呼称＿朋也→渚》/《＄呼称＿渚→朋也》";
        let fuko_zh = "＄渚:「＄朋也君，＄渚也会来。」";
        let fuko_ja = "＄渚:「＄朋也くん、＄渚も来ます」";
        assert_eq!(
            ui.resolve_node_names(&node, text, false),
            "古河:古河/冈崎同学"
        );
        assert_eq!(
            ui.resolve_node_names(&node, text, true),
            "古河:古河/岡崎さん"
        );
        assert_eq!(
            ui.resolve_node_names(&node, fuko_zh, false),
            "古河:「冈崎同学，古河也会来。」"
        );
        assert_eq!(
            ui.resolve_node_names(&node, fuko_ja, true),
            "古河:「岡崎さん、古河も来ます」"
        );
        node.id = "current-name".into();
        assert_eq!(ui.resolve_node_names(&node, text, false), "渚:渚/朋也君");
        assert_eq!(ui.resolve_node_names(&node, text, true), "渚:渚/朋也くん");
        assert_eq!(
            ui.resolve_node_names(&node, fuko_zh, false),
            "渚:「朋也君，渚也会来。」"
        );
        assert_eq!(
            ui.resolve_node_names(&node, fuko_ja, true),
            "渚:「朋也くん、渚も来ます」"
        );
        if path.exists() {
            std::fs::remove_dir_all(path).unwrap();
        }
    }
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
