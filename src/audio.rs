use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use std::io::Cursor;
mod music;
use music::MusicSource;
include!(concat!(env!("OUT_DIR"), "/voice_assets.rs"));

pub struct Audio {
    device: Option<MixerDeviceSink>,
    music: Option<Player>,
    decoded_music: Option<(&'static str, MusicSource)>,
    voice: Option<Player>,
    nature: Option<Player>,
    nature_enabled: bool,
    theme: &'static str,
    pub music_volume: f32,
    pub voice_volume: f32,
    music_gain: f32,
    voice_id: Option<String>,
    title_select: Option<Player>,
}

pub(crate) struct TrackDiagnostics<'a> {
    pub channel: &'static str,
    pub id: &'a str,
    pub asset: String,
    pub state: &'static str,
    pub position_ms: u128,
    pub volume: f32,
}
impl Audio {
    pub fn inactive() -> Self {
        Self {
            device: None,
            music: None,
            decoded_music: None,
            voice: None,
            nature: None,
            nature_enabled: false,
            theme: "",
            music_volume: 0.28,
            voice_volume: 0.9,
            music_gain: 1.,
            voice_id: None,
            title_select: None,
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
    pub fn play_title_select(&mut self) {
        if let Some(old) = self.title_select.take() {
            old.stop();
        }
        let Some(device) = &self.device else { return };
        match Decoder::try_from(Cursor::new(
            include_bytes!("../assets/audio/title-select.wav").as_slice(),
        )) {
            Ok(source) => {
                let player = Player::connect_new(device.mixer());
                player.set_volume(self.music_volume);
                player.append(source);
                self.title_select = Some(player);
            }
            Err(error) => eprintln!("Title selection sound decode failed: {error}"),
        }
    }
    pub fn set_theme(&mut self, theme: &'static str) {
        if self.theme != theme {
            self.restore_music(theme, 0);
        }
    }
    pub fn restore_music(&mut self, theme: &'static str, elapsed_ms: u64) {
        self.theme = theme;
        if let Some(nature) = &self.nature {
            if !self.nature_enabled || matches!(theme, "fantasy" | "title") {
                nature.pause();
            } else {
                nature.play();
            }
        }
        if let Some(old) = self.music.take() {
            old.stop();
        }
        let Some(device) = &self.device else { return };
        if self
            .decoded_music
            .as_ref()
            .is_some_and(|(cached, _)| *cached != theme)
        {
            self.decoded_music = None;
        }
        let loaded = if let Some((_, source)) = &self.decoded_music {
            Ok(source.clone())
        } else {
            MusicSource::decode(music_bytes(theme), music::specification(theme))
        };
        match loaded {
            Ok(mut source) => {
                self.decoded_music = Some((theme, source.clone()));
                if let Err(error) = source.try_seek(std::time::Duration::from_millis(elapsed_ms)) {
                    eprintln!("Music restore seek failed: {error}");
                }
                let player = Player::connect_new(device.mixer());
                player.append(source);
                player.set_volume(self.music_volume * self.music_gain);
                self.music = Some(player);
            }
            Err(error) => eprintln!("Music decode failed: {error}"),
        }
    }
    pub fn play_voice(&mut self, id: Option<&str>) {
        self.voice_id = None;
        if let Some(old) = self.voice.take() {
            old.stop()
        }
        let Some(bytes) = id.and_then(voice_bytes) else {
            return;
        };
        self.voice_id = id.map(str::to_owned);
        let Some(device) = &self.device else { return };
        match Decoder::try_from(Cursor::new(bytes)) {
            Ok(audio) => {
                let player = Player::connect_new(device.mixer());
                player.append(audio);
                player.set_volume(self.voice_volume);
                self.voice = Some(player);
            }
            Err(error) => eprintln!("Voice decode failed: clip={id:?} error={error}"),
        }
    }

    pub(crate) fn diagnostics(&self) -> Vec<TrackDiagnostics<'_>> {
        let track =
            |channel, id, asset, player: &Option<Player>, expected_volume| TrackDiagnostics {
                channel,
                id,
                asset,
                state: if !self.available() {
                    "unavailable"
                } else if let Some(player) = player {
                    if player.empty() {
                        "finished"
                    } else if player.is_paused() {
                        "paused"
                    } else {
                        "playing"
                    }
                } else {
                    "not_loaded"
                },
                position_ms: player.as_ref().map_or(0, |p| p.get_pos().as_millis()),
                volume: player.as_ref().map_or(expected_volume, Player::volume),
            };
        let mut result = Vec::new();
        if !self.theme.is_empty() {
            let spec = music::specification(self.theme);
            result.push(track(
                "bgm",
                spec.resource.as_str(),
                spec.asset.clone(),
                &self.music,
                self.music_volume * self.music_gain,
            ));
        }
        if let Some(id) = self.voice_id.as_deref() {
            result.push(track(
                "voice",
                id,
                format!("assets/audio/voice-{id}.ogg"),
                &self.voice,
                self.voice_volume,
            ));
        }
        result.push(track(
            "ambience",
            "SIZEN",
            "assets/audio/nature.wav".into(),
            &self.nature,
            0.035,
        ));
        if self.title_select.is_some() {
            result.push(track(
                "sfx",
                "TRET",
                "assets/audio/title-select.wav".into(),
                &self.title_select,
                self.music_volume,
            ));
        }
        result
    }
    pub fn speaking(&self) -> bool {
        self.voice.as_ref().is_some_and(|v| !v.empty())
    }
    pub fn set_outdoor_ambience(&mut self, enabled: bool) {
        self.nature_enabled = enabled;
        if let Some(nature) = &self.nature {
            if enabled && !matches!(self.theme, "fantasy" | "title" | "") {
                nature.play();
            } else {
                nature.pause();
            }
        }
    }
    pub fn stop_music(&mut self) {
        if let Some(player) = self.music.take() {
            player.stop();
        }
        self.theme = "";
        if let Some(nature) = &self.nature {
            nature.pause();
        }
    }
    pub fn set_music_gain(&mut self, gain: f32) {
        self.music_gain = gain.clamp(0., 1.);
        if let Some(player) = &self.music {
            player.set_volume(self.music_volume * self.music_gain);
        }
    }
    pub fn pause(&self) {
        for player in [&self.music, &self.voice, &self.nature, &self.title_select]
            .into_iter()
            .flatten()
        {
            player.pause();
        }
    }
    pub fn resume(&self) {
        for player in [&self.music, &self.voice, &self.title_select]
            .into_iter()
            .flatten()
        {
            player.play();
        }
        if self.nature_enabled && !matches!(self.theme, "fantasy" | "title" | "") {
            if let Some(nature) = &self.nature {
                nature.play();
            }
        }
    }
    pub fn set_volumes(&mut self, music: f32, voice: f32) {
        self.music_volume = music;
        self.voice_volume = voice;
        if let Some(player) = &self.music {
            player.set_volume(music * self.music_gain)
        }
        if let Some(player) = &self.voice {
            player.set_volume(voice)
        }
        if let Some(player) = &self.title_select {
            player.set_volume(music);
        }
    }
}

fn music_bytes(theme: &str) -> &'static [u8] {
    match theme {
        "fantasy" => include_bytes!("../assets/audio/fantasy.ogg"),
        "town" => include_bytes!("../assets/audio/town.ogg"),
        "title" => include_bytes!("../assets/audio/title.ogg"),
        "nagisa" => include_bytes!("../assets/audio/nagisa.ogg"),
        "BGM08A" => include_bytes!("../assets/audio/BGM08A.ogg"),
        "BGM08C" => include_bytes!("../assets/audio/BGM08C.ogg"),
        "BGM10" => include_bytes!("../assets/audio/BGM10.ogg"),
        "BGM10B" => include_bytes!("../assets/audio/BGM10B.ogg"),
        "BGM14" => include_bytes!("../assets/audio/BGM14.ogg"),
        _ => unreachable!("unbound music theme"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_retained_voice_clip_decodes_to_audio_samples() {
        let story =
            clannad_remake::story::Engine::parse(include_str!("../assets/story/opening.json"))
                .unwrap();
        for id in story.story.nodes.iter().filter_map(|n| n.voice.as_ref()) {
            let data = voice_bytes(id).expect("required original voice asset");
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

    #[test]
    fn every_retained_music_track_keeps_the_original_pcm_timebase_and_loop_point() {
        assert_eq!(music::specifications().len(), 9);
        for spec in music::specifications() {
            // This fully decodes each OGG and rejects changed frame counts,
            // channels or sample rates before using the original NWA ranges.
            let mut source = MusicSource::decode(music_bytes(&spec.theme), spec).unwrap();
            assert!(spec.asset.starts_with("assets/audio/"));
            let channels = usize::from(spec.channels);
            // Seek to the first exact whole millisecond after the initial end,
            // then verify the frame mapping against a fresh linear decoder.
            let elapsed_ms =
                (spec.end_frame - spec.start_frame) as u64 * 1000 / u64::from(spec.sample_rate) + 1;
            let elapsed_frame =
                (u128::from(elapsed_ms) * u128::from(spec.sample_rate) / 1000) as usize;
            let extra = elapsed_frame - (spec.end_frame - spec.start_frame);
            let expected = Decoder::try_from(Cursor::new(music_bytes(&spec.theme)))
                .unwrap()
                .skip((spec.loop_frame + extra) * channels)
                .take(128)
                .collect::<Vec<_>>();
            source
                .try_seek(std::time::Duration::from_millis(elapsed_ms))
                .unwrap();
            assert_eq!(
                source.by_ref().take(128).collect::<Vec<_>>(),
                expected,
                "{}",
                spec.resource
            );
            // Returning to time zero restores the intro as well.
            source.try_seek(std::time::Duration::ZERO).unwrap();
            let expected_intro = Decoder::try_from(Cursor::new(music_bytes(&spec.theme)))
                .unwrap()
                .take(128)
                .collect::<Vec<_>>();
            assert_eq!(source.take(128).collect::<Vec<_>>(), expected_intro);
        }
    }
}
