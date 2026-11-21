//! Localized text formerly baked into the original ending caption bitmaps.
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct Caption {
    pub chinese: String,
    pub japanese: String,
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
