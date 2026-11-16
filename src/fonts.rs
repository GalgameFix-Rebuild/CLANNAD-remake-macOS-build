use anyhow::{Context, Result};
use glyphon::{
    FontSystem,
    cosmic_text::skrifa::{FontRef, MetadataProvider},
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, io::Write, path::Path, sync::Arc};

pub const DEFAULT_FAMILY: &str = "Noto Sans CJK SC";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FontTarget {
    Game,
    Japanese,
    #[default]
    Ui,
}
impl FontTarget {
    pub fn index(self) -> usize {
        match self {
            Self::Game => 0,
            Self::Japanese => 1,
            Self::Ui => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TextMode {
    #[default]
    Chinese,
    Japanese,
    BilingualChinese,
    BilingualJapanese,
}
impl TextMode {
    pub const ALL: [Self; 4] = [
        Self::Chinese,
        Self::Japanese,
        Self::BilingualChinese,
        Self::BilingualJapanese,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Chinese => "仅中文",
            Self::Japanese => "仅日文",
            Self::BilingualChinese => "双语·中文主体",
            Self::BilingualJapanese => "双语·日文主体",
        }
    }
    pub fn bilingual(self) -> bool {
        matches!(self, Self::BilingualChinese | Self::BilingualJapanese)
    }
    pub fn primary(self) -> FontTarget {
        if matches!(self, Self::Japanese | Self::BilingualJapanese) {
            FontTarget::Japanese
        } else {
            FontTarget::Game
        }
    }
    pub fn languages(self) -> &'static [FontTarget] {
        match self {
            Self::Chinese => &[FontTarget::Game],
            Self::Japanese => &[FontTarget::Japanese],
            Self::BilingualChinese => &[FontTarget::Japanese, FontTarget::Game],
            Self::BilingualJapanese => &[FontTarget::Game, FontTarget::Japanese],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontColor {
    Text,
    Outline,
    Shadow,
}
impl FontColor {
    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "文字颜色",
            Self::Outline => "描边颜色",
            Self::Shadow => "阴影颜色",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct FontPreferences {
    pub game: String,
    pub ui: String,
    pub game_bold: bool,
    pub ui_bold: bool,
    pub game_outline: bool,
    pub ui_outline: bool,
    pub japanese: String,
    pub japanese_bold: bool,
    pub japanese_outline: bool,
    pub game_shadow: bool,
    pub japanese_shadow: bool,
    pub ui_shadow: bool,
    pub game_color: Option<[u8; 3]>,
    pub japanese_color: Option<[u8; 3]>,
    pub ui_color: Option<[u8; 3]>,
    pub game_outline_color: Option<[u8; 3]>,
    pub japanese_outline_color: Option<[u8; 3]>,
    pub ui_outline_color: Option<[u8; 3]>,
    pub game_shadow_color: [u8; 3],
    pub japanese_shadow_color: [u8; 3],
    pub ui_shadow_color: [u8; 3],
}
impl Default for FontPreferences {
    fn default() -> Self {
        Self {
            game: DEFAULT_FAMILY.into(),
            ui: DEFAULT_FAMILY.into(),
            game_bold: false,
            ui_bold: false,
            game_outline: false,
            ui_outline: false,
            japanese: DEFAULT_FAMILY.into(),
            japanese_bold: false,
            japanese_outline: false,
            game_shadow: false,
            japanese_shadow: false,
            ui_shadow: false,
            game_color: None,
            japanese_color: None,
            ui_color: None,
            game_outline_color: None,
            japanese_outline_color: None,
            ui_outline_color: None,
            game_shadow_color: [0; 3],
            japanese_shadow_color: [0; 3],
            ui_shadow_color: [0; 3],
        }
    }
}
impl FontPreferences {
    pub fn family(&self, target: FontTarget) -> &str {
        match target {
            FontTarget::Game => &self.game,
            FontTarget::Japanese => &self.japanese,
            FontTarget::Ui => &self.ui,
        }
    }
    pub fn set(&mut self, target: FontTarget, family: String) {
        match target {
            FontTarget::Game => self.game = family,
            FontTarget::Japanese => self.japanese = family,
            FontTarget::Ui => self.ui = family,
        }
    }
    pub fn bold(&self, target: FontTarget) -> bool {
        match target {
            FontTarget::Game => self.game_bold,
            FontTarget::Japanese => self.japanese_bold,
            FontTarget::Ui => self.ui_bold,
        }
    }
    pub fn outline(&self, target: FontTarget) -> bool {
        match target {
            FontTarget::Game => self.game_outline,
            FontTarget::Japanese => self.japanese_outline,
            FontTarget::Ui => self.ui_outline,
        }
    }
    pub fn toggle_style(&mut self, target: FontTarget, outline: bool) {
        let value = match (target, outline) {
            (FontTarget::Game, false) => &mut self.game_bold,
            (FontTarget::Japanese, false) => &mut self.japanese_bold,
            (FontTarget::Ui, false) => &mut self.ui_bold,
            (FontTarget::Game, true) => &mut self.game_outline,
            (FontTarget::Japanese, true) => &mut self.japanese_outline,
            (FontTarget::Ui, true) => &mut self.ui_outline,
        };
        *value = !*value;
    }
    pub fn shadow(&self, target: FontTarget) -> bool {
        match target {
            FontTarget::Game => self.game_shadow,
            FontTarget::Japanese => self.japanese_shadow,
            FontTarget::Ui => self.ui_shadow,
        }
    }
    pub fn toggle_shadow(&mut self, target: FontTarget) {
        let value = match target {
            FontTarget::Game => &mut self.game_shadow,
            FontTarget::Japanese => &mut self.japanese_shadow,
            FontTarget::Ui => &mut self.ui_shadow,
        };
        *value = !*value;
    }
    pub fn text_color(&self, target: FontTarget) -> Option<[u8; 3]> {
        match target {
            FontTarget::Game => self.game_color,
            FontTarget::Japanese => self.japanese_color,
            FontTarget::Ui => self.ui_color,
        }
    }
    pub fn outline_color(&self, target: FontTarget) -> Option<[u8; 3]> {
        match target {
            FontTarget::Game => self.game_outline_color,
            FontTarget::Japanese => self.japanese_outline_color,
            FontTarget::Ui => self.ui_outline_color,
        }
    }
    pub fn color(&self, target: FontTarget, kind: FontColor) -> [u8; 3] {
        match kind {
            FontColor::Text => self
                .text_color(target)
                .unwrap_or(if target == FontTarget::Ui {
                    [35, 51, 57]
                } else {
                    [242, 246, 254]
                }),
            FontColor::Outline => self.outline_color(target).unwrap_or([16, 22, 32]),
            FontColor::Shadow => match target {
                FontTarget::Game => self.game_shadow_color,
                FontTarget::Japanese => self.japanese_shadow_color,
                FontTarget::Ui => self.ui_shadow_color,
            },
        }
    }
    pub fn set_color(&mut self, target: FontTarget, kind: FontColor, color: [u8; 3]) {
        match (target, kind) {
            (FontTarget::Game, FontColor::Text) => self.game_color = Some(color),
            (FontTarget::Japanese, FontColor::Text) => self.japanese_color = Some(color),
            (FontTarget::Ui, FontColor::Text) => self.ui_color = Some(color),
            (FontTarget::Game, FontColor::Outline) => self.game_outline_color = Some(color),
            (FontTarget::Japanese, FontColor::Outline) => self.japanese_outline_color = Some(color),
            (FontTarget::Ui, FontColor::Outline) => self.ui_outline_color = Some(color),
            (FontTarget::Game, FontColor::Shadow) => self.game_shadow_color = color,
            (FontTarget::Japanese, FontColor::Shadow) => self.japanese_shadow_color = color,
            (FontTarget::Ui, FontColor::Shadow) => self.ui_shadow_color = color,
        }
    }
    pub fn load(path: &Path) -> Result<Self> {
        match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).context("字体设置文件损坏"),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error).context("无法读取字体设置"),
        }
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        fs::create_dir_all(path.parent().context("字体设置路径无效")?)?;
        let temporary = path.with_extension("tmp");
        let mut file = fs::File::create(&temporary).context("无法创建字体设置文件")?;
        file.write_all(&serde_json::to_vec_pretty(self)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(temporary, path).context("无法保存字体设置")
    }
}

pub fn font_system() -> FontSystem {
    let mut fonts = FontSystem::new_with_fonts([
        glyphon::fontdb::Source::Binary(Arc::new(
            include_bytes!("../assets/fonts/NotoSansSC-Regular.otf").to_vec(),
        )),
        glyphon::fontdb::Source::Binary(Arc::new(
            include_bytes!("../assets/fonts/NotoSansSC-Bold.otf").to_vec(),
        )),
        glyphon::fontdb::Source::Binary(Arc::new(
            include_bytes!("../assets/fonts/NotoSerifSC.otf").to_vec(),
        )),
        glyphon::fontdb::Source::Binary(Arc::new(
            include_bytes!("../assets/fonts/NotoSerifSC-SemiBold.otf").to_vec(),
        )),
    ]);
    fonts.db_mut().set_sans_serif_family(DEFAULT_FAMILY);
    fonts.db_mut().set_serif_family("Noto Serif CJK SC");
    fonts
}

/// Read the renderer's existing database once; avoid scanning/loading fonts per frame.
pub fn available_families(fonts: &FontSystem) -> Vec<String> {
    let db = fonts.db();
    let mut families = BTreeSet::new();
    for face in db.faces() {
        let Some((family, _)) = face.families.first() else {
            continue;
        };
        if families.contains(family) {
            continue;
        }
        let chinese = db
            .with_face_data(face.id, |data, index| {
                FontRef::from_index(data, index).is_ok_and(|font| {
                    let map = font.charmap();
                    "中文故事".chars().all(|ch| map.map(ch).is_some())
                })
            })
            .unwrap_or(false);
        if chinese {
            families.insert(family.clone());
        }
    }
    families.remove(DEFAULT_FAMILY);
    let mut result = vec![DEFAULT_FAMILY.into()];
    // Keep the previously bundled serif alternative near the default.
    if families.remove("Noto Serif CJK SC") {
        result.push("Noto Serif CJK SC".into());
    }
    result.extend(families);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_survive_replacement_and_missing_fields_use_defaults() {
        let dir = std::env::temp_dir().join(format!("clannad-fonts-{}", std::process::id()));
        let path = dir.join("font-settings.json");
        assert_eq!(
            FontPreferences::load(&path).unwrap(),
            FontPreferences::default()
        );
        let mut prefs = FontPreferences::default();
        prefs.set(FontTarget::Game, "游戏字体".into());
        prefs.save(&path).unwrap();
        prefs.set(FontTarget::Ui, "界面字体".into());
        prefs.toggle_style(FontTarget::Game, false);
        prefs.toggle_style(FontTarget::Ui, true);
        prefs.save(&path).unwrap();
        assert_eq!(FontPreferences::load(&path).unwrap(), prefs);
        fs::write(&path, r#"{"game":"游戏字体"}"#).unwrap();
        let old = FontPreferences::load(&path).unwrap();
        assert_eq!(old.ui, DEFAULT_FAMILY);
        for target in [FontTarget::Game, FontTarget::Ui] {
            assert!(!old.bold(target));
            assert!(!old.outline(target));
        }
        fs::write(&path, "invalid").unwrap();
        assert!(FontPreferences::load(&path).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
