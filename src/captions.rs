//! Localized text formerly baked into the original ending caption bitmaps.
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct Caption {
    pub chinese: String,
    pub japanese: String,
    #[serde(default)]
    pub color: [u8; 3],
    #[serde(default)]
    pub preserve_on_scene: bool,
}

pub fn get(resource: &str) -> Option<&'static Caption> {
    static CAPTIONS: LazyLock<HashMap<String, Caption>> = LazyLock::new(|| {
        serde_json::from_str(include_str!("../assets/story/native-captions.json"))
            .expect("localized ending captions")
    });
    CAPTIONS.get(resource)
}

/// Six authored album titles share one photograph and jewel-case texture.
#[derive(Deserialize)]
pub struct AlbumCover {
    pub chinese: String,
    pub japanese: String,
    #[serde(default)]
    pub red_prefix_chinese: String,
    #[serde(default)]
    pub red_prefix_japanese: String,
    #[serde(default)]
    pub blue_backdrop: bool,
    #[serde(default)]
    pub pale_backdrop: bool,
    #[serde(default)]
    pub baked_text: bool,
}

pub fn album_cover(resource: &str) -> Option<&'static AlbumCover> {
    if !resource.get(..4).is_some_and(|s| s.eq_ignore_ascii_case("FGCD")) {
        return None;
    }
    static COVERS: LazyLock<HashMap<String, AlbumCover>> = LazyLock::new(|| {
        serde_json::from_str(include_str!("../assets/story/album-covers.json"))
            .expect("localized album titles")
    });
    COVERS.get(&resource.to_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    #[test]
    fn after36_delivered_album_uses_approved_cover_with_printed_english_title() {
        let art = crate::assets::art("FGCD07").unwrap();
        let shared = crate::assets::art("FGCD01_ZH").unwrap();
        assert_eq!(art.path, "assets/art/after36/FGCD07.png");
        assert_ne!((art.path, art.texture), (shared.path, shared.texture));
        let caption = super::album_cover("fgcd07").unwrap();
        assert_eq!(caption.chinese, "Love & Spanner");
        assert_eq!(caption.japanese, caption.chinese);
        assert!(caption.pale_backdrop);
        assert!(caption.baked_text);
        assert!(!caption.blue_backdrop);
        assert!(caption.red_prefix_chinese.is_empty());
    }
    #[test]
    fn after34_album_aliases_keep_six_titles_in_one_image_and_texture() {
        let first = crate::assets::art("FGCD01_ZH").unwrap();
        let mut chinese = std::collections::HashSet::new();
        let mut japanese = std::collections::HashSet::new();
        for number in 1..=6 {
            let id = format!("FGCD{number:02}_ZH");
            let art = crate::assets::art(&id).unwrap();
            assert_eq!(art.path, first.path);
            assert_eq!(art.texture, first.texture);
            assert!(std::ptr::eq(art.bytes.as_ptr(), first.bytes.as_ptr()));
            let caption = super::album_cover(&id).unwrap();
            assert!(!caption.baked_text);
            assert!(chinese.insert(caption.chinese.as_str()));
            assert!(japanese.insert(caption.japanese.as_str()));
            assert!(caption.chinese.starts_with(&caption.red_prefix_chinese));
            assert!(caption.japanese.starts_with(&caption.red_prefix_japanese));
            assert_eq!(caption.blue_backdrop, number == 6);
        }
        assert!(super::album_cover("BG048").is_none());
        assert!(super::album_cover("FGCD07_ZH").is_none());
    }
}
