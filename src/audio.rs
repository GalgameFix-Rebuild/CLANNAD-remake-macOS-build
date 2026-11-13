use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use std::io::Cursor;
include!(concat!(env!("OUT_DIR"), "/voice_assets.rs"));

pub struct Audio {
    device: Option<MixerDeviceSink>,
    music: Option<Player>,
    voice: Option<Player>,
    nature: Option<Player>,
    effect: Option<Player>,
    theme: &'static str,
    pub music_volume: f32,
    pub voice_volume: f32,
}
impl Audio {
    pub fn inactive() -> Self {
        Self {
            device: None,
            music: None,
            voice: None,
            nature: None,
            effect: None,
            theme: "",
            music_volume: 0.28,
            voice_volume: 0.9,
        }
    }
    pub fn new() -> Self {
        let mut result = Self::inactive();
        result.device = match DeviceSinkBuilder::open_default_sink() {
            Ok(mut device) => {
                device.log_on_drop(false);
                Some(device)
            }
            Err(error) => {
                eprintln!("Audio device unavailable: {error}");
                None
            }
        };
        if let Some(device) = &result.device {
            let player = Player::connect_new(device.mixer());
            if let Ok(audio) = Decoder::try_from(Cursor::new(
                include_bytes!("../assets/audio/nature.wav").as_slice(),
            )) {
                player.append(audio.repeat_infinite());
                player.set_volume(0.035);
                player.pause();
                result.nature = Some(player);
            }
        }
        result
    }
    pub fn available(&self) -> bool {
        self.device.is_some()
    }
    pub fn set_theme(&mut self, theme: &'static str) {
        if self.theme == theme {
            return;
        }
        self.theme = theme;
        if let Some(nature) = &self.nature {
            if theme == "fantasy" {
                nature.pause();
            } else {
                nature.play();
            }
        }
        if let Some(old) = self.music.take() {
            old.stop()
        }
        let Some(device) = &self.device else { return };
        let bytes: &'static [u8] = match theme {
            "fantasy" => include_bytes!("../assets/audio/fantasy.ogg"),
            "town" => include_bytes!("../assets/audio/town.ogg"),
            _ => include_bytes!("../assets/audio/nagisa.ogg"),
        };
        if let Ok(audio) = Decoder::try_from(Cursor::new(bytes)) {
            let player = Player::connect_new(device.mixer());
            player.append(audio.repeat_infinite());
            player.set_volume(self.music_volume);
            self.music = Some(player);
        }
    }
    pub fn play_voice(&mut self, id: Option<&str>) {
        if let Some(old) = self.voice.take() {
            old.stop()
        }
        let Some(bytes) = id.and_then(voice_bytes) else {
            return;
        };
        let Some(device) = &self.device else { return };
        if let Ok(audio) = Decoder::try_from(Cursor::new(bytes)) {
            let player = Player::connect_new(device.mixer());
            player.append(audio);
            player.set_volume(self.voice_volume);
            self.voice = Some(player);
        }
    }
    pub fn speaking(&self) -> bool {
        self.voice.as_ref().is_some_and(|v| !v.empty())
    }
    pub fn footstep(&mut self) {
        let Some(device) = &self.device else { return };
        if let Ok(audio) = Decoder::try_from(Cursor::new(
            include_bytes!("../assets/audio/footstep.wav").as_slice(),
        )) {
            let player = Player::connect_new(device.mixer());
            player.append(audio);
            player.set_volume(0.16);
            self.effect = Some(player);
        }
    }
    pub fn set_volumes(&mut self, music: f32, voice: f32) {
        self.music_volume = music;
        self.voice_volume = voice;
        if let Some(player) = &self.music {
            player.set_volume(music)
        }
        if let Some(player) = &self.voice {
            player.set_volume(voice)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_retained_voice_clip_decodes_to_audio_samples() {
        for number in (0..=240).step_by(20) {
            let id = format!("{number:03}");
            let data = voice_bytes(&id).expect("required original voice asset");
            let mut decoder = Decoder::try_from(Cursor::new(data)).unwrap();
            assert!(decoder.next().is_some(), "empty voice {id}");
        }
    }

    #[test]
    fn every_opening_music_track_decodes_to_audio_samples() {
        for data in [
            include_bytes!("../assets/audio/fantasy.ogg").as_slice(),
            include_bytes!("../assets/audio/town.ogg").as_slice(),
            include_bytes!("../assets/audio/nagisa.ogg").as_slice(),
        ] {
            assert!(
                Decoder::try_from(Cursor::new(data))
                    .unwrap()
                    .next()
                    .is_some()
            );
        }
    }
}
