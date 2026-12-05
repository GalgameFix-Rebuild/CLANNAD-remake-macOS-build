use crate::audio::AudioSettings;
use crate::fonts::TextMode;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, path::Path};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub text_speed: f32,
    pub instant_text: bool,
    pub text_mode: TextMode,
    /// Original presets: 140/600 ms, 70/300 ms, 0/100 ms.
    pub auto_speed: usize,
    /// Original scene/window animation timing: normal, half, disabled.
    pub transition_speed: usize,
    pub no_transition_animation: bool,
    pub no_window_animation: bool,
    pub window_opacity: f32,
    pub show_date: bool,
    pub skip_unread: bool,
    pub wheel_advance: bool,
    pub bindings: crate::bindings::Bindings,
    pub click_skip_transitions: bool,
    pub reduce_cpu: bool,
    pub hd_art: bool,
    pub original_art: bool,
    pub original_art_directory: Option<std::path::PathBuf>,
    pub fullscreen: bool,
    pub window_size: usize,
    pub audio: AudioSettings,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            text_speed: 27.,
            instant_text: false,
            text_mode: TextMode::Chinese,
            auto_speed: 1,
            transition_speed: 0,
            no_transition_animation: false,
            no_window_animation: false,
            window_opacity: 0.86,
            show_date: true,
            skip_unread: false,
            wheel_advance: true,
            bindings: Default::default(),
            click_skip_transitions: false,
            reduce_cpu: false,
            hd_art: true,
            original_art: false,
            original_art_directory: None,
            fullscreen: false,
            window_size: 1,
            audio: AudioSettings::default(),
        }
    }
}
pub const WINDOW_SIZES: [(u32, u32); 4] = [(960, 540), (1280, 720), (1600, 900), (1920, 1080)];

impl Settings {
    pub fn normalize(&mut self) {
        self.text_speed = finite_clamp(self.text_speed, 10., 120., 27.);
        self.window_opacity = finite_clamp(self.window_opacity, 0., 1., 0.86);
        self.auto_speed = self.auto_speed.min(2);
        self.transition_speed = self.transition_speed.min(2);
        // Old preset 2 disabled both kinds of animation. Preserve that result
        // while migrating to independently editable scene/window switches.
        if self.transition_speed == 2 {
            self.transition_speed = 0;
            self.no_transition_animation = true;
            self.no_window_animation = true;
        }
        self.window_size = self.window_size.min(WINDOW_SIZES.len() - 1);
        self.audio.normalize();
        self.bindings.normalize();
    }
    pub fn auto_wait_ms(&self, characters: usize) -> u64 {
        let (per_char, minimum) = [(140, 600), (70, 300), (0, 100)][self.auto_speed.min(2)];
        (characters as u64).saturating_mul(per_char).max(minimum)
    }
    pub fn load(path: &Path) -> Result<Self> {
        let mut settings: Self = read_json(path)?.unwrap_or_default();
        settings.normalize();
        Ok(settings)
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        write_json(path, self)
    }
}

pub fn finite_clamp(value: f32, min: f32, max: f32, default: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        default
    }
}
pub fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .context("设置文件损坏"),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).context("无法读取设置"),
    }
}
pub fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(value)?;
    clannad_remake::persistence::write_atomic(path, &bytes).context("无法保存设置")
}

/// Separate from saves so loading/rolling back a game cannot erase the read log.
#[derive(Default, Serialize, Deserialize)]
pub struct ReadProgress {
    #[serde(default)]
    pub nodes: BTreeSet<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_instant_animation_preset_migrates_without_changing_appearance() {
        let mut settings: Settings = serde_json::from_str(r#"{"transition_speed":2}"#).unwrap();
        settings.normalize();
        assert_eq!(settings.transition_speed, 0);
        assert!(settings.no_transition_animation && settings.no_window_animation);
        settings.no_window_animation = false;
        settings.normalize();
        assert!(!settings.no_window_animation);
        assert!(settings.no_transition_animation);
    }

    #[test]
    fn automatic_presets_use_the_original_maximum_wait_rule() {
        let mut settings = Settings::default();
        assert_eq!(settings.auto_wait_ms(1), 300);
        assert_eq!(settings.auto_wait_ms(20), 1400);
        settings.auto_speed = 0;
        assert_eq!(settings.auto_wait_ms(20), 2800);
        settings.auto_speed = 2;
        assert_eq!(settings.auto_wait_ms(20), 100);
    }
    #[test]
    fn generic_settings_json_keeps_previous_value_on_serialization_failure() {
        struct FailingValue;
        impl Serialize for FailingValue {
            fn serialize<S: serde::Serializer>(&self, _: S) -> std::result::Result<S::Ok, S::Error> {
                Err(serde::ser::Error::custom("synthetic serialization failure"))
            }
        }
        let directory = std::env::temp_dir().join(format!(
            "generic-settings-write-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::create_dir(&directory).unwrap();
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let directory = Cleanup(directory);
        let path = directory.0.join("settings.json");
        let expected = serde_json::json!({"fixture": [1, 2, 3]});
        write_json(&path, &expected).unwrap();
        assert!(write_json(&path, &FailingValue).is_err());
        assert_eq!(read_json::<serde_json::Value>(&path).unwrap(), Some(expected.clone()));
        assert_eq!(fs::read(&path).unwrap(), serde_json::to_vec_pretty(&expected).unwrap());
        assert_eq!(fs::read_dir(&directory.0).unwrap().count(), 1);
    }

    #[test]
    fn settings_normalize_and_round_trip_without_affecting_fonts_or_progress() {
        let path = std::env::temp_dir().join(format!(
            "clannad-settings-{}/settings.json",
            std::process::id()
        ));
        let mut settings = Settings::default();
        settings.text_speed = 900.;
        settings.window_opacity = -1.;
        settings.auto_speed = 99;
        settings.normalize();
        assert_eq!(settings.text_speed, 120.);
        assert_eq!(settings.window_opacity, 0.);
        assert_eq!(settings.auto_speed, 2);
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), settings);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
