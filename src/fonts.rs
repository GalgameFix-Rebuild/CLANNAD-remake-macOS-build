use anyhow::{Context, Result};
use glyphon::{
    FontSystem,
    cosmic_text::skrifa::{FontRef, MetadataProvider},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    io::Write,
    path::Path,
    sync::Arc,
};

pub const DEFAULT_FAMILY: &str = "Noto Sans CJK SC";
pub const TITLE_MENU_FACE: &str = "EB Garamond SC 12";
pub const MIN_FONT_SIZE: u8 = 18;
pub const MAX_FONT_SIZE: u8 = 42;
fn default_game_size() -> u8 { 27 }
fn default_ui_size() -> u8 { 20 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FontTarget {
    Game,
    Japanese,
    #[default]
    Ui,
}
impl FontTarget {
    pub fn default_size(self) -> f32 {
        match self { Self::Ui => 20., _ => 27. }
    }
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
    #[serde(default = "default_game_size")]
    pub game_size: u8,
    #[serde(default = "default_game_size")]
    pub japanese_size: u8,
    #[serde(default = "default_ui_size")]
    pub ui_size: u8,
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
            game_size: default_game_size(),
            japanese_size: default_game_size(),
            ui_size: default_ui_size(),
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
    pub fn size(&self, target: FontTarget) -> f32 {
        f32::from(match target {
            FontTarget::Game => self.game_size,
            FontTarget::Japanese => self.japanese_size,
            FontTarget::Ui => self.ui_size,
        }.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE))
    }
    pub fn size_scale(&self, target: FontTarget) -> f32 {
        self.size(target) / target.default_size()
    }
    pub fn set_size(&mut self, target: FontTarget, value: f32) {
        let value = if value.is_finite() { value } else { target.default_size() };
        let value = value.round().clamp(f32::from(MIN_FONT_SIZE), f32::from(MAX_FONT_SIZE)) as u8;
        match target {
            FontTarget::Game => self.game_size = value,
            FontTarget::Japanese => self.japanese_size = value,
            FontTarget::Ui => self.ui_size = value,
        }
    }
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
            include_bytes!("../assets/fonts/EBGaramond12-Regular.ttf").as_slice(),
        )),
        glyphon::fontdb::Source::Binary(Arc::new(
            include_bytes!("../assets/fonts/EBGaramond12-Italic.ttf").as_slice(),
        )),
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
    let db = fonts.db_mut();
    load_title_face(db);
    db.set_sans_serif_family(DEFAULT_FAMILY);
    db.set_serif_family("Noto Serif CJK SC");
    fonts
}

pub fn load_title_face(db: &mut glyphon::fontdb::Database) {
    // The 08 and 12 optical sizes share a family name. Give the preview's bundled
    // face its own lookup name so an installed 08 face cannot win the match.
    let title_id = db.load_font_source(glyphon::fontdb::Source::Binary(Arc::new(
        include_bytes!("../assets/fonts/EBGaramondSC12-Regular.otf").as_slice(),
    )))[0];
    let mut title_face = db.face(title_id).unwrap().clone();
    title_face
        .families
        .push((TITLE_MENU_FACE.into(), title_face.families[0].1));
    db.remove_face(title_id);
    db.push_face_info(title_face);
}

/// cosmic-text can skip a named family entirely when the requested weight is unavailable.
/// Cache the family's static weights and variable ranges for the lifetime of the font database.
#[derive(Default)]
pub struct FamilyWeights {
    ranges: HashMap<String, Vec<(u16, u16)>>,
}

impl FamilyWeights {
    pub fn resolve(
        &mut self,
        fonts: &FontSystem,
        family: &str,
        requested: glyphon::Weight,
    ) -> glyphon::Weight {
        if !self.ranges.contains_key(family) {
            let db = fonts.db();
            let mut ranges = Vec::new();
            for face in db
                .faces()
                .filter(|face| face.families.iter().any(|(name, _)| name == family))
            {
                let range = db
                    .with_face_data(face.id, |data, index| {
                        let font = FontRef::from_index(data, index).ok()?;
                        let axis = font
                            .axes()
                            .get_by_tag(glyphon::cosmic_text::skrifa::Tag::new(b"wght"))?;
                        Some((
                            axis.min_value().ceil() as u16,
                            axis.max_value().floor() as u16,
                        ))
                    })
                    .flatten()
                    .filter(|(lo, hi)| lo <= hi)
                    .unwrap_or((face.weight.0, face.weight.0));
                if !ranges.contains(&range) {
                    ranges.push(range);
                }
            }
            self.ranges.insert(family.to_owned(), ranges);
        }
        let weight = self.ranges[family]
            .iter()
            .map(|&(lo, hi)| requested.0.clamp(lo, hi))
            .min_by_key(|&w| {
                (
                    w.abs_diff(requested.0),
                    if requested.0 > 500 {
                        w < requested.0
                    } else {
                        w > requested.0
                    },
                )
            });
        weight.map(glyphon::Weight).unwrap_or(requested)
    }
}

pub const PICKER_SAMPLES: [&str; 3] = [
    "「你喜欢这所学校吗？」",
    "「この学校は、好きですか」",
    "存档　读档　返回",
];

#[derive(Clone, Debug)]
pub struct FontFamily {
    pub name: String,
    pub label: String,
    pub search: String,
    pub missing: [String; 3],
}

pub fn search_key(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '-' | '_'))
        .collect()
}

impl From<&str> for FontFamily {
    fn from(name: &str) -> Self {
        let label = match name {
            DEFAULT_FAMILY => "思源黑体",
            "Noto Serif CJK SC" => "思源宋体",
            "Noto Sans CJK JP" => "思源黑体（日文）",
            "Noto Serif CJK JP" => "思源宋体（日文）",
            _ => name.trim_end_matches(" (Authorization Required)"),
        };
        Self {
            name: name.into(),
            label: label.into(),
            search: search_key(&format!("{label} {name}")),
            missing: Default::default(),
        }
    }
}

/// Inspect the regular face used for the specimen once, including families that need fallback.
pub fn available_families(fonts: &FontSystem) -> Vec<FontFamily> {
    use glyphon::fontdb::{Family, Query};
    let db = fonts.db();
    let names: BTreeSet<_> = db
        .faces()
        .filter_map(|face| face.families.first().map(|(name, _)| name))
        .collect();
    let mut families = Vec::new();
    for name in names {
        let Some(id) = db.query(&Query {
            families: &[Family::Name(name)],
            ..Default::default()
        }) else {
            continue;
        };
        let Some(missing) = db
            .with_face_data(id, |data, index| {
                let font = FontRef::from_index(data, index).ok()?;
                let map = font.charmap();
                Some(PICKER_SAMPLES.map(|sample| {
                    let mut missing = String::new();
                    for c in sample.chars().filter(|c| !c.is_whitespace()) {
                        if map.map(c).is_none() && !missing.contains(c) {
                            missing.push(c);
                        }
                    }
                    missing
                }))
            })
            .flatten()
        else {
            continue;
        };
        let mut family = FontFamily::from(name.as_str());
        family.missing = missing;
        if let Some(face) = db.face(id) {
            for (alias, _) in &face.families {
                family.search.push(' ');
                family.search.push_str(&search_key(alias));
            }
            if family.label == *name
                || family.label == name.trim_end_matches(" (Authorization Required)")
            {
                if let Some((alias, _)) = face
                    .families
                    .iter()
                    .find(|(alias, _)| alias.chars().any(|c| ('一'..='鿿').contains(&c)))
                {
                    family.label = alias
                        .trim_end_matches(" (Authorization Required)")
                        .trim_end_matches("（须授权）")
                        .to_owned();
                }
            }
        }
        families.push(family);
    }
    families.sort_by_key(|f| match f.name.as_str() {
        DEFAULT_FAMILY => 0,
        "Noto Serif CJK SC" => 1,
        _ => 2,
    });
    families
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_sizes_keep_old_preferences_defaults_and_clamp_each_role() {
        let mut prefs: FontPreferences = serde_json::from_str(r#"{"game":"Example","ui_bold":true}"#).unwrap();
        assert_eq!((prefs.game_size, prefs.japanese_size, prefs.ui_size), (27, 27, 20));
        prefs.set_size(FontTarget::Game, 41.6);
        prefs.set_size(FontTarget::Japanese, 10.);
        prefs.set_size(FontTarget::Ui, f32::NAN);
        assert_eq!((prefs.game_size, prefs.japanese_size, prefs.ui_size), (42, 18, 20));
        let restored: FontPreferences = serde_json::from_str(&serde_json::to_string(&prefs).unwrap()).unwrap();
        assert_eq!(prefs, restored);
        assert_eq!(restored.game, "Example");
        assert!(restored.ui_bold);
    }

    #[test]
    fn shaping_keeps_the_selected_family_when_a_weight_is_missing() {
        use glyphon::{Attrs, Buffer, Family, Metrics, Shaping, Weight, fontdb};
        let mut db = fontdb::Database::new();
        db.load_font_data(include_bytes!("../assets/fonts/NotoSerifSC.otf").to_vec());
        db.load_font_data(include_bytes!("../assets/fonts/NotoSansSC-Bold.otf").to_vec());
        let mut fonts = FontSystem::new_with_locale_and_db("zh-CN".into(), db);
        let mut weights = FamilyWeights::default();
        for (name, requested, expected) in [
            ("Noto Serif CJK SC", Weight::BOLD, Weight::NORMAL),
            ("Noto Serif CJK SC", Weight::MEDIUM, Weight::NORMAL),
            (DEFAULT_FAMILY, Weight::BOLD, Weight::BOLD),
        ] {
            let weight = weights.resolve(&fonts, name, requested);
            assert_eq!(weight, expected);
            let mut buffer = Buffer::new(&mut fonts, Metrics::new(24., 36.));
            buffer.set_text(
                "这所学校",
                &Attrs::new().family(Family::Name(name)).weight(weight),
                Shaping::Advanced,
                None,
            );
            buffer.shape_until_scroll(&mut fonts, false);
            let glyphs: Vec<_> = buffer.layout_runs().flat_map(|run| run.glyphs).collect();
            assert_eq!(glyphs.len(), 4);
            for glyph in glyphs {
                assert_eq!(fonts.db().face(glyph.font_id).unwrap().families[0].0, name);
            }
        }
    }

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
