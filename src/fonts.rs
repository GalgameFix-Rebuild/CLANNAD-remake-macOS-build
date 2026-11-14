use anyhow::{Context, Result};
use glyphon::{
    FontSystem,
    cosmic_text::skrifa::{FontRef, MetadataProvider},
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, io::Write, path::Path, sync::Arc};

pub const DEFAULT_FAMILY: &str = "Noto Serif CJK SC";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FontTarget {
    Game,
    #[default]
    Ui,
}
impl FontTarget {
    pub fn index(self) -> usize {
        match self {
            Self::Game => 0,
            Self::Ui => 1,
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
        }
    }
}
impl FontPreferences {
    pub fn family(&self, target: FontTarget) -> &str {
        match target {
            FontTarget::Game => &self.game,
            FontTarget::Ui => &self.ui,
        }
    }
    pub fn set(&mut self, target: FontTarget, family: String) {
        match target {
            FontTarget::Game => self.game = family,
            FontTarget::Ui => self.ui = family,
        }
    }
    pub fn bold(&self, target: FontTarget) -> bool {
        match target {
            FontTarget::Game => self.game_bold,
            FontTarget::Ui => self.ui_bold,
        }
    }
    pub fn outline(&self, target: FontTarget) -> bool {
        match target {
            FontTarget::Game => self.game_outline,
            FontTarget::Ui => self.ui_outline,
        }
    }
    pub fn toggle_style(&mut self, target: FontTarget, outline: bool) {
        let value = match (target, outline) {
            (FontTarget::Game, false) => &mut self.game_bold,
            (FontTarget::Ui, false) => &mut self.ui_bold,
            (FontTarget::Game, true) => &mut self.game_outline,
            (FontTarget::Ui, true) => &mut self.ui_outline,
        };
        *value = !*value;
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
            include_bytes!("../assets/fonts/NotoSerifSC.otf").to_vec(),
        )),
        glyphon::fontdb::Source::Binary(Arc::new(
            include_bytes!("../assets/fonts/NotoSerifSC-SemiBold.otf").to_vec(),
        )),
    ]);
    fonts.db_mut().set_serif_family(DEFAULT_FAMILY);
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
    // Keep the common sans-serif alternative near the bundled default.
    if families.remove("Noto Sans CJK SC") {
        result.push("Noto Sans CJK SC".into());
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
