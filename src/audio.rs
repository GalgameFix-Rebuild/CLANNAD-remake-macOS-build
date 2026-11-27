use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use std::io::Cursor;
mod music;
mod settings;
use music::MusicSource;
use clannad_remake::movies::TV_ENDING;
pub use settings::{
    AudioBus, AudioSettings, VOICE_CHARACTERS, actor_group, voice_actor, voice_preview_id,
};
include!(concat!(env!("OUT_DIR"), "/voice_assets.rs"));

const PAUSE_MENU_MUSIC_GAIN: f32 = 0.60;
const PAUSE_MENU_FADE_MS: f32 = 250.;
const MUSIC_PREVIEW_FADE_MS: f32 = 200.;

// Clamp to the target so interrupted fades reverse from their current level.
fn approach_gain(current: f32, target: f32, step: f32) -> f32 {
    target.clamp(current - step, current + step)
}

struct EffectTrack {
    channel: usize,
    resource: String,
    player: Option<Player>,
}
struct AmbientTrack {
    channel: usize,
    resource: String,
    started_ms: u64,
    gain: f32,
    player: Option<Player>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewMix {
    Music,
    Voice,
    Both,
}

#[derive(Clone, Copy)]
pub enum MusicContext {
    Scene,
    Pause,
    Settings,
}

pub struct Audio {
    effects: Vec<EffectTrack>,
    ambient: Vec<AmbientTrack>,
    device: Option<MixerDeviceSink>,
    music: Option<Player>,
    decoded_music: Option<(&'static str, MusicSource)>,
    voice: Option<Player>,
    nature: Option<Player>,
    nature_enabled: bool,
    theme: &'static str,
    music_gain: f32,
    voice_id: Option<String>,
    voice_offset_ms: u128,
    preview: Option<Player>,
    preview_id: Option<String>,
    preview_music: Option<Player>,
    album: Option<(&'static str, Player)>,
    album_gain: f32,
    preview_mix: Option<PreviewMix>,
    title_select: Option<Player>,
    choice_hover: Option<Player>,
    hover_asset: &'static str,
    settings: AudioSettings,
    focused: bool,
    duck_gain: f32,
    preview_duck_gain: f32,
    menu_music_gain: f32,
    settings_blend: f32,
    music_preview_blend: f32,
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
            effects: Vec::new(),
            ambient: Vec::new(),
            device: None,
            music: None,
            decoded_music: None,
            voice: None,
            nature: None,
            nature_enabled: false,
            theme: "",
            music_gain: 1.,
            voice_id: None,
            voice_offset_ms: 0,
            preview: None,
            preview_id: None,
            preview_music: None,
            album: None,
            album_gain: 0.65,
            preview_mix: None,
            title_select: None,
            choice_hover: None,
            hover_asset: "assets/audio/choice-hover.wav",
            settings: AudioSettings::default(),
            focused: true,
            duck_gain: 1.,
            preview_duck_gain: 1.,
            menu_music_gain: 1.,
            settings_blend: 0.,
            music_preview_blend: 0.,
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
                effect_bytes("SIZEN").expect("canonical nature waveform"),
            )) {
                player.append(audio.repeat_infinite());
                player.set_volume(0.035 * result.settings.bus_gain(AudioBus::Effects, true));
                player.pause();
                result.nature = Some(player);
            }
        }
        result
    }
    pub fn available(&self) -> bool {
        self.device.is_some()
    }
    pub fn play_effect(&mut self, resource: &str, channel: usize) {
        if channel >= 8 {
            return;
        }
        self.effects.retain(|track| {
            if track.channel == channel {
                if let Some(p) = &track.player {
                    p.stop();
                }
                false
            } else {
                true
            }
        });
        let player = self.device.as_ref().and_then(|device| {
            let bytes = effect_bytes(resource)?;
            let decoded = Decoder::try_from(Cursor::new(bytes)).ok()?;
            let player = Player::connect_new(device.mixer());
            player.set_volume(self.settings.bus_gain(AudioBus::Effects, self.focused));
            player.append(decoded);
            Some(player)
        });
        self.effects.push(EffectTrack {
            channel,
            resource: resource.into(),
            player,
        });
    }
    pub fn stop_effects(&mut self) {
        for track in self.effects.drain(..) {
            if let Some(player) = track.player {
                player.stop();
            }
        }
        self.stop_ambient();
    }
    pub fn stop_ambient(&mut self) {
        for track in self.ambient.drain(..) {
            if let Some(player) = track.player {
                player.stop();
            }
        }
    }
    pub fn sync_ambient(
        &mut self,
        states: &std::collections::HashMap<usize, clannad_remake::direction::MusicState>,
        now: u64,
    ) {
        self.ambient.retain(|track| {
            let keep = states.get(&track.channel).is_some_and(|state| {
                state.resource.as_deref() == Some(&track.resource)
                    && state.started_ms == track.started_ms
                    && (state.gain(now) > 0. || state.fade_to > 0.)
            });
            if !keep && let Some(player) = &track.player {
                player.stop();
            }
            keep
        });
        for (&channel, state) in states {
            let Some(resource) = &state.resource else {
                continue;
            };
            let gain = state.gain(now);
            if gain == 0. && state.fade_to == 0. {
                continue;
            }
            if !self.ambient.iter().any(|track| track.channel == channel) {
                let player = self.device.as_ref().and_then(|device| {
                    let source = Decoder::try_from(Cursor::new(effect_bytes(resource)?)).ok()?;
                    let duration_ms = source
                        .total_duration()
                        .map(|d| d.as_millis() as u64)
                        .unwrap_or(0);
                    let elapsed = now.saturating_sub(state.started_ms);
                    let offset = if state.looping && duration_ms > 0 {
                        elapsed % duration_ms
                    } else {
                        elapsed
                    };
                    let player = Player::connect_new(device.mixer());
                    player.set_volume(0.);
                    if state.looping {
                        let mut source = source.repeat_infinite();
                        let _ = source.try_seek(std::time::Duration::from_millis(offset));
                        player.append(source);
                    } else if duration_ms == 0 || offset < duration_ms {
                        let mut source = source;
                        let _ = source.try_seek(std::time::Duration::from_millis(offset));
                        player.append(source);
                    }
                    Some(player)
                });
                self.ambient.push(AmbientTrack {
                    channel,
                    resource: resource.clone(),
                    started_ms: state.started_ms,
                    gain,
                    player,
                });
            }
            let track = self
                .ambient
                .iter_mut()
                .find(|track| track.channel == channel)
                .unwrap();
            track.gain = gain;
            if let Some(player) = &track.player {
                player.set_volume(gain * self.settings.bus_gain(AudioBus::Effects, self.focused));
            }
        }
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
                player.set_volume(self.settings.bus_gain(AudioBus::System, self.focused));
                player.append(source);
                self.title_select = Some(player);
            }
            Err(error) => eprintln!("Title selection sound decode failed: {error}"),
        }
    }
    pub fn play_choice_hover(&mut self) {
        self.play_hover(
            include_bytes!("../assets/audio/choice-hover.wav"),
            "assets/audio/choice-hover.wav",
        );
    }
    pub fn play_menu_hover(&mut self) {
        self.play_hover(
            include_bytes!("../assets/audio/menu-hover.wav"),
            "assets/audio/menu-hover.wav",
        );
    }
    fn play_hover(&mut self, bytes: &'static [u8], asset: &'static str) {
        self.hover_asset = asset;
        if let Some(old) = self.choice_hover.take() {
            old.stop();
        }
        let Some(device) = &self.device else { return };
        match Decoder::try_from(Cursor::new(bytes)) {
            Ok(source) => {
                let player = Player::connect_new(device.mixer());
                player.set_volume(self.choice_hover_gain());
                player.append(source);
                self.choice_hover = Some(player);
            }
            Err(error) => eprintln!("UI hover sound decode failed ({asset}): {error}"),
        }
    }
    pub fn set_theme(&mut self, theme: &'static str) {
        if self.theme != theme {
            self.restore_music(theme, 0, true);
        }
    }
    pub fn restore_music(&mut self, theme: &'static str, elapsed_ms: u64, looping: bool) {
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
        if theme == TV_ENDING {
            // Movie sound is a single seekable stream, including dialogue and music.
            let bytes = music_bytes(theme);
            let source = Decoder::builder().with_data(Cursor::new(bytes))
                .with_byte_len(bytes.len() as u64).with_seekable(true).build();
            match source {
                Ok(source) => {
                    let player = Player::connect_new(device.mixer());
                    player.set_volume(self.music_output_gain());
                    player.append(source);
                    if elapsed_ms > 0
                        && let Err(error) = player.try_seek(std::time::Duration::from_millis(elapsed_ms))
                    {
                        eprintln!("TV ending seek failed: {error}");
                    }
                    self.music = Some(player);
                }
                Err(error) => eprintln!("TV ending soundtrack decode failed: {error}"),
            }
            return;
        }
        let loaded = if let Some((_, source)) = &self.decoded_music {
            Ok(source.clone())
        } else {
            MusicSource::decode(music_bytes(theme), music::specification(theme))
        };
        match loaded {
            Ok(mut source) => {
                source.set_looping(looping);
                self.decoded_music = Some((theme, source.clone()));
                if let Err(error) = source.try_seek(std::time::Duration::from_millis(elapsed_ms)) {
                    eprintln!("Music restore seek failed: {error}");
                }
                let player = Player::connect_new(device.mixer());
                player.set_volume(self.music_output_gain());
                player.append(source);
                self.music = Some(player);
            }
            Err(error) => eprintln!("Music decode failed: {error}"),
        }
    }
    pub fn enter_album(&mut self) {
        self.pause_scene_audio();
        if let Some(player) = &self.music {
            player.pause();
        }
    }
    pub fn leave_album(&mut self) {
        self.album = None;
        if self.theme == "title"
            && let Some(player) = &self.music
        {
            player.play();
        }
    }
    pub fn album_start(&mut self, theme: &'static str, pos: u64) -> anyhow::Result<()> {
        self.album = None;
        let device = self
            .device
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("音频设备不可用"))?;
        let bytes = music_bytes(theme);
        let source = Decoder::builder()
            .with_data(Cursor::new(bytes))
            .with_byte_len(bytes.len() as u64)
            .with_seekable(true)
            .build()?;
        let player = Player::connect_new(device.mixer());
        player.set_volume(self.album_output_gain());
        player.append(source);
        if pos > 0 {
            player.try_seek(std::time::Duration::from_millis(pos))?;
        }
        self.album = Some((theme, player));
        Ok(())
    }
    pub fn album_toggle(&self) {
        if let Some((_, player)) = &self.album {
            if player.is_paused() {
                player.play();
            } else {
                player.pause();
            }
        }
    }
    pub fn album_status(&self) -> Option<(u64, bool, bool)> {
        self.album
            .as_ref()
            .map(|(_, p)| (p.get_pos().as_millis() as u64, !p.is_paused(), p.empty()))
    }
    pub fn album_seek(&self, ms: u64) -> anyhow::Result<()> {
        if let Some((_, player)) = &self.album {
            player.try_seek(std::time::Duration::from_millis(ms))?;
        }
        Ok(())
    }
    pub fn album_volume(&mut self, gain: f32) {
        self.album_gain = gain.clamp(0., 1.);
        if let Some((_, player)) = &self.album {
            player.set_volume(self.album_output_gain());
        }
    }
    fn album_output_gain(&self) -> f32 {
        self.settings.bus_gain(AudioBus::Music, self.focused) * self.album_gain
    }
    pub fn play_voice(&mut self, id: Option<&str>) {
        self.voice_offset_ms=0;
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
                player.set_volume(self.voice_output_gain());
                self.voice = Some(player);
            }
            Err(error) => eprintln!("Voice decode failed: clip={id:?} error={error}"),
        }
    }

    /// Spoken ending captions have their own saved clock, independent of the last dialogue.
    pub fn play_caption_voice_at(&mut self, id: &str, position_ms: u64) {
        self.play_voice(None);
        let Some(bytes)=voice_bytes(id) else { return; };
        self.voice_id=Some(id.to_owned());
        self.voice_offset_ms=position_ms as u128;
        let Some(device)=&self.device else { return; };
        let Ok(mut audio)=Decoder::try_from(Cursor::new(bytes)) else { return; };
        let player=Player::connect_new(device.mixer());
        if audio.total_duration().is_none_or(|duration| position_ms < duration.as_millis() as u64) {
            if let Err(error)=audio.try_seek(std::time::Duration::from_millis(position_ms)) {eprintln!("Caption voice seek failed: clip={id} error={error}");return;}
            player.append(audio);
        }
        player.set_volume(self.voice_output_gain());
        self.voice=Some(player);
    }

    /// Settings samples have their own player, leaving the paused story clip intact.
    pub fn preview_voice(&mut self, group: usize) {
        let Some(id) = voice_preview_id(group) else {
            return;
        };
        self.preview_clip(id);
    }

    pub fn preview_clip(&mut self, id: &str) {
        let Some(bytes) = voice_bytes(id) else { return };
        self.stop_preview();
        self.preview_id = Some(id.into());
        let Some(device) = &self.device else { return };
        match Decoder::try_from(Cursor::new(bytes)) {
            Ok(source) => {
                let player = Player::connect_new(device.mixer());
                player.set_volume(self.preview_output_gain());
                player.append(source);
                self.preview = Some(player);
            }
            Err(error) => eprintln!("Voice preview decode failed: clip={id} error={error}"),
        }
    }

    pub fn previewing_character(&self, group: usize) -> bool {
        voice_preview_id(group).is_some_and(|id| self.previewing_clip(id))
    }

    pub fn previewing_clip(&self, id: &str) -> bool {
        self.preview_id.as_deref() == Some(id)
            && self
                .preview
                .as_ref()
                .is_some_and(|p| !p.empty() && !p.is_paused())
    }
    pub fn active_preview_mix(&self) -> Option<PreviewMix> {
        self.preview_mix.filter(|_| {
            [&self.preview, &self.preview_music]
                .into_iter()
                .flatten()
                .any(|p| !p.empty() && !p.is_paused())
        })
    }
    /// A bounded settings audition never advances or replaces the story players.
    pub fn toggle_preview_mix(&mut self, mode: PreviewMix) {
        let was_playing = self.active_preview_mix() == Some(mode);
        self.stop_preview();
        if was_playing {
            return;
        }
        if matches!(mode, PreviewMix::Voice | PreviewMix::Both) {
            self.preview_voice(0);
        }
        if matches!(mode, PreviewMix::Music | PreviewMix::Both) {
            if let Some(device) = &self.device {
                if let Ok(source) = Decoder::try_from(Cursor::new(music_bytes("nagisa"))) {
                    let player = Player::connect_new(device.mixer());
                    player.set_volume(self.preview_music_gain());
                    player.append(source.take_duration(std::time::Duration::from_secs(20)));
                    self.preview_music = Some(player);
                }
            }
        }
        self.preview_mix = Some(mode);
    }
    pub fn stop_preview(&mut self) {
        if let Some(player) = self.preview_music.take() {
            player.stop();
        }
        if let Some(player) = self.preview.take() {
            player.stop();
        }
        self.preview_id = None;
        self.preview_mix = None;
    }

    pub(crate) fn diagnostics(&self) -> Vec<TrackDiagnostics<'_>> {
        let track =
            |channel, id, asset, player: Option<&Player>, expected_volume| TrackDiagnostics {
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
                position_ms: player.map_or(0, |p| p.get_pos().as_millis()),
                volume: player.map_or(expected_volume, Player::volume),
            };
        let mut result = Vec::new();
        for effect in &self.effects {
            result.push(track(
                [
                    "pcm0", "pcm1", "pcm2", "pcm3", "pcm4", "pcm5", "pcm6", "pcm7",
                ][effect.channel],
                &effect.resource,
                format!("assets/audio/effect-{}.wav", effect.resource),
                effect.player.as_ref(),
                self.settings.bus_gain(AudioBus::Effects, self.focused),
            ));
        }
        for ambient in &self.ambient {
            result.push(track(
                [
                    "ambient0", "ambient1", "ambient2", "ambient3", "ambient4", "ambient5",
                    "ambient6", "ambient7", "ambient8", "ambient9", "ambient10", "ambient11",
                    "ambient12", "ambient13", "ambient14", "ambient15",
                ][ambient.channel],
                &ambient.resource,
                format!("assets/audio/effect-{}.wav", ambient.resource),
                ambient.player.as_ref(),
                ambient.gain * self.settings.bus_gain(AudioBus::Effects, self.focused),
            ));
        }
        if self.theme == TV_ENDING {
            result.push(track("bgm", TV_ENDING, "assets/cinematics/tv-ending/soundtrack.ogg".into(),
                self.music.as_ref(), self.music_output_gain()));
        } else if !self.theme.is_empty() {
            let spec = music::specification(self.theme);
            result.push(track(
                "bgm",
                spec.resource.as_str(),
                spec.asset.clone(),
                self.music.as_ref(),
                self.music_output_gain(),
            ));
        }
        if let Some((theme, player)) = &self.album {
            let spec = music::specification(theme);
            result.push(track(
                "album",
                spec.resource.as_str(),
                spec.asset.clone(),
                Some(player),
                self.album_output_gain(),
            ));
        }
        if let Some(id) = self.voice_id.as_deref() {
            result.push(track(
                "voice",
                id,
                format!("assets/audio/voice-{id}.ogg"),
                self.voice.as_ref(),
                self.voice_output_gain(),
            ));
            result.last_mut().unwrap().position_ms += self.voice_offset_ms;
        }
        if self.preview_music.is_some() {
            result.push(track(
                "preview_music",
                "BGM02A",
                "assets/audio/nagisa.ogg".into(),
                self.preview_music.as_ref(),
                self.preview_music_gain(),
            ));
        }
        if let Some(id) = self.preview_id.as_deref() {
            result.push(track(
                "preview",
                id,
                format!("assets/audio/voice-{id}.ogg"),
                self.preview.as_ref(),
                self.preview_output_gain(),
            ));
        }
        result.push(track(
            "ambience",
            "SIZEN",
            "assets/audio/nature.wav".into(),
            self.nature.as_ref(),
            0.035 * self.settings.bus_gain(AudioBus::Effects, self.focused),
        ));
        if self.title_select.is_some() {
            result.push(track(
                "sfx",
                "TRET",
                "assets/audio/title-select.wav".into(),
                self.title_select.as_ref(),
                self.settings.bus_gain(AudioBus::System, self.focused),
            ));
        }
        if self.choice_hover.is_some() {
            result.push(track(
                "sfx",
                if self.hover_asset == "assets/audio/menu-hover.wav" {
                    "MENU_HOVER"
                } else {
                    "S00"
                },
                self.hover_asset.into(),
                self.choice_hover.as_ref(),
                self.choice_hover_gain(),
            ));
        }
        result
    }
    pub fn speaking(&self) -> bool {
        self.voice_output_gain() > 0. && self.voice.as_ref().is_some_and(|v| !v.empty())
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
            player.set_volume(self.music_output_gain());
        }
    }
    pub fn pause_scene_audio(&mut self) {
        // Movie audio follows the frozen picture; ordinary BGM keeps playing in menus.
        if matches!(self.theme, "OP00" | TV_ENDING)
            && let Some(player) = &self.music
        {
            player.pause();
        }
        for track in &self.ambient {
            if let Some(player) = &track.player {
                player.pause();
            }
        }
        for effect in &self.effects {
            if let Some(p) = &effect.player {
                p.pause();
            }
        }
        // Hover ticks are transient feedback, never queued across a menu visit.
        if let Some(player) = &self.choice_hover {
            player.stop();
        }
        self.stop_preview();
        for player in [&self.voice, &self.nature, &self.title_select]
            .into_iter()
            .flatten()
        {
            player.pause();
        }
    }
    pub fn resume_scene_audio(&mut self) {
        if matches!(self.theme, "OP00" | TV_ENDING)
            && let Some(player) = &self.music
        {
            player.play();
        }
        for track in &self.ambient {
            if let Some(player) = &track.player {
                player.play();
            }
        }
        for effect in &self.effects {
            if let Some(p) = &effect.player {
                p.play();
            }
        }
        self.stop_preview();
        for player in [&self.voice, &self.title_select].into_iter().flatten() {
            player.play();
        }
        if self.nature_enabled && !matches!(self.theme, "fantasy" | "title" | "") {
            if let Some(nature) = &self.nature {
                nature.play();
            }
        }
    }
    pub fn apply_settings(&mut self, settings: &AudioSettings) {
        self.settings = settings.clone();
        self.settings.normalize();
        if !self.settings.bgm_ducking {
            self.duck_gain = 1.;
            self.preview_duck_gain = 1.;
        }
        self.refresh_mix();
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        self.refresh_mix();
    }

    /// Recompute as clips finish; fades are deterministic and do not alter playback time.
    pub fn update_mix(&mut self, delta_ms: u64, context: MusicContext) {
        let duck_target = if self.settings.bgm_ducking {
            self.settings.bgm_duck_volume
        } else {
            1.
        };
        let duck_step = delta_ms as f32 / 180.;
        // Freeze the dialogue mix with the paused line, including a half-finished fade.
        if !self.voice.as_ref().is_some_and(Player::is_paused) {
            let target = if self.speaking() { duck_target } else { 1. };
            self.duck_gain = approach_gain(self.duck_gain, target, duck_step);
        }
        let preview_speaking = self.preview_output_gain() > 0.
            && self
                .preview
                .as_ref()
                .is_some_and(|p| !p.empty() && !p.is_paused());
        self.preview_duck_gain = approach_gain(
            self.preview_duck_gain,
            if preview_speaking { duck_target } else { 1. },
            duck_step,
        );
        let (menu_gain, settings_blend) = match context {
            MusicContext::Scene => (1., 0.),
            MusicContext::Pause => (PAUSE_MENU_MUSIC_GAIN, 0.),
            MusicContext::Settings => (1., 1.),
        };
        let menu_step = delta_ms as f32 / PAUSE_MENU_FADE_MS;
        self.menu_music_gain = approach_gain(
            self.menu_music_gain,
            menu_gain,
            (1. - PAUSE_MENU_MUSIC_GAIN) * menu_step,
        );
        self.settings_blend = approach_gain(self.settings_blend, settings_blend, menu_step);
        let preview_music_playing = self
            .preview_music
            .as_ref()
            .is_some_and(|p| !p.empty() && !p.is_paused());
        self.music_preview_blend = approach_gain(
            self.music_preview_blend,
            if preview_music_playing { 1. } else { 0. },
            delta_ms as f32 / MUSIC_PREVIEW_FADE_MS,
        );
        self.refresh_mix();
    }

    pub fn stop_voice_for_advance(&mut self) {
        if !self.settings.continue_voice {
            self.play_voice(None);
        }
    }

    fn music_output_gain(&self) -> f32 {
        // The score schedules the OP on the music player to keep it in sync on restore.
        if matches!(self.theme, "OP00" | TV_ENDING) {
            return self.settings.bus_gain(AudioBus::Movie, self.focused) * self.music_gain;
        }
        // In settings a paused line should not lower the level used to adjust the sliders.
        let dialogue_gain = self.duck_gain + (1. - self.duck_gain) * self.settings_blend;
        self.settings.bus_gain(AudioBus::Music, self.focused)
            * self.music_gain
            * dialogue_gain.min(self.preview_duck_gain)
            * self.menu_music_gain
            * (1. - self.music_preview_blend)
    }

    fn preview_music_gain(&self) -> f32 {
        self.settings.bus_gain(AudioBus::Music, self.focused)
            * self.preview_duck_gain
            * self.music_preview_blend
    }

    fn voice_output_gain(&self) -> f32 {
        self.settings.voice_gain(
            self.voice_id.as_deref().map(voice_actor).unwrap_or(18),
            self.focused,
        )
    }

    fn preview_output_gain(&self) -> f32 {
        self.settings.voice_gain(
            self.preview_id.as_deref().map(voice_actor).unwrap_or(18),
            self.focused,
        )
    }

    fn choice_hover_gain(&self) -> f32 {
        0.45 * self.settings.bus_gain(AudioBus::System, self.focused)
    }

    fn refresh_mix(&self) {
        if let Some((_, player)) = &self.album {
            player.set_volume(self.album_output_gain());
        }
        for track in &self.ambient {
            if let Some(player) = &track.player {
                player.set_volume(
                    track.gain * self.settings.bus_gain(AudioBus::Effects, self.focused),
                );
            }
        }
        for effect in &self.effects {
            if let Some(p) = &effect.player {
                p.set_volume(self.settings.bus_gain(AudioBus::Effects, self.focused));
            }
        }
        if let Some(player) = &self.music {
            player.set_volume(self.music_output_gain());
        }
        if let Some(player) = &self.voice {
            player.set_volume(self.voice_output_gain());
        }
        if let Some(player) = &self.preview_music {
            player.set_volume(self.preview_music_gain());
        }
        if let Some(player) = &self.preview {
            player.set_volume(self.preview_output_gain());
        }
        if let Some(player) = &self.nature {
            player.set_volume(0.035 * self.settings.bus_gain(AudioBus::Effects, self.focused));
        }
        if let Some(player) = &self.title_select {
            player.set_volume(self.settings.bus_gain(AudioBus::System, self.focused));
        }
        if let Some(player) = &self.choice_hover {
            player.set_volume(self.choice_hover_gain());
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
        "BGM05A" => include_bytes!("../assets/audio/BGM05A.ogg"),
        "BGM06" => include_bytes!("../assets/audio/BGM06.ogg"),
        "BGM08B" => include_bytes!("../assets/audio/BGM08B.ogg"),
        "BGM09A" => include_bytes!("../assets/audio/BGM09A.ogg"),
        "BGM09B" => include_bytes!("../assets/audio/BGM09B.ogg"),
        "BGM11" => include_bytes!("../assets/audio/BGM11.ogg"),
        "BGM15" => include_bytes!("../assets/audio/BGM15.ogg"),
        _ => clannad_remake::assets::music_bytes(theme).expect("unbound music theme"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hover_clip_is_short_and_obeys_system_master_and_focus_mutes() {
        let source = Decoder::try_from(Cursor::new(
            include_bytes!("../assets/audio/choice-hover.wav").as_slice(),
        ))
        .unwrap();
        let duration = source.total_duration().unwrap().as_millis();
        assert!((80..=110).contains(&duration));
        assert!(source.into_iter().any(|sample| sample.abs() > 0.01));
        let menu = Decoder::try_from(Cursor::new(
            include_bytes!("../assets/audio/menu-hover.wav").as_slice(),
        ))
        .unwrap();
        assert_eq!(menu.total_duration().unwrap().as_millis(), 160);
        assert!(menu.into_iter().any(|sample| sample.abs() > 0.01));
        let mut audio = Audio::inactive();
        let mut settings = AudioSettings::default();
        settings.volumes[0] = 0.5;
        settings.volumes[AudioBus::System.index()] = 0.8;
        settings.enabled[AudioBus::Effects.index()] = false;
        settings.mute_unfocused = true;
        audio.apply_settings(&settings);
        assert!((audio.choice_hover_gain() - 0.18).abs() < 0.0001);
        audio.set_focused(false);
        assert_eq!(audio.choice_hover_gain(), 0.);
        audio.set_focused(true);
        settings.enabled[AudioBus::System.index()] = false;
        audio.apply_settings(&settings);
        assert_eq!(audio.choice_hover_gain(), 0.);
        settings.enabled[AudioBus::System.index()] = true;
        settings.enabled[AudioBus::Master.index()] = false;
        audio.apply_settings(&settings);
        assert_eq!(audio.choice_hover_gain(), 0.);
    }

    #[test]
    fn settings_preview_preserves_story_identity_and_uses_its_own_actor_gain() {
        let mut audio = Audio::inactive();
        audio.play_voice(Some("000"));
        audio.pause_scene_audio();
        let story_id = audio.voice_id.clone();
        audio.preview_voice(6);
        assert_eq!(audio.voice_id, story_id);
        assert_eq!(audio.preview_id.as_deref().map(voice_actor), Some(6));
        let mut settings = AudioSettings::default();
        settings.character_enabled[6] = false;
        audio.apply_settings(&settings);
        assert_eq!(audio.preview_output_gain(), 0.);
        assert_eq!(audio.voice_output_gain(), 0.9);
        audio.preview_voice(17); // April 19 adds Botan's original voice.
        assert_eq!(audio.preview_id.as_deref().map(voice_actor), Some(17));
        assert_eq!(audio.voice_id, story_id);
        assert_eq!(audio.preview_output_gain(), 0.9);
        settings.character_enabled[17] = false;
        audio.apply_settings(&settings);
        assert_eq!(audio.preview_output_gain(), 0.);
        let previous_preview = audio.preview_id.clone();
        audio.preview_voice(usize::MAX);
        assert_eq!(audio.preview_id, previous_preview);
        audio.stop_preview();
        assert_eq!(audio.preview_id, None);
        assert_eq!(audio.voice_id, story_id);
    }

    #[test]
    fn scene_pause_freezes_movies_and_keeps_other_music_audible() {
        for theme in music::specifications()
            .iter()
            .map(|track| track.theme.as_str())
            .chain(std::iter::once(TV_ENDING))
        {
            let mut audio = Audio::inactive();
            audio.restore_music(theme, 0, !matches!(theme, "OP00" | TV_ENDING));
            let (player, _output) = Player::new();
            player.append(
                rodio::source::SineWave::new(440.)
                    .take_duration(std::time::Duration::from_secs(1)),
            );
            audio.music = Some(player);

            audio.pause_scene_audio();
            audio.update_mix(250, MusicContext::Pause);
            let player = audio.music.as_ref().unwrap();
            assert!(!player.empty(), "{theme}");
            assert_eq!(player.is_paused(), matches!(theme, "OP00" | TV_ENDING), "{theme}");
            assert!(player.volume() > 0., "{theme}");

            audio.resume_scene_audio();
            assert!(!audio.music.as_ref().unwrap().is_paused(), "{theme}");
        }
    }

    #[test]
    fn opening_movie_and_story_music_follow_independent_volume_controls() {
        let mut audio = Audio::inactive();
        let mut settings = AudioSettings::default();
        settings.volumes[AudioBus::Master.index()] = 0.5;
        settings.volumes[AudioBus::Music.index()] = 0.;
        settings.volumes[AudioBus::Movie.index()] = 0.75;
        settings.mute_unfocused = true;
        audio.restore_music("OP00", 8000, false);
        let (player, _output) = Player::new();
        audio.music = Some(player);
        audio.apply_settings(&settings);
        assert_eq!(audio.music.as_ref().unwrap().volume(), 0.375);
        audio.set_focused(false);
        assert_eq!(audio.music.as_ref().unwrap().volume(), 0.);
        audio.set_focused(true);
        settings.enabled[AudioBus::Movie.index()] = false;
        settings.volumes[AudioBus::Music.index()] = 0.5;
        audio.apply_settings(&settings);
        assert_eq!(audio.music.as_ref().unwrap().volume(), 0.);
        audio.set_theme("town");
        assert_eq!(audio.music_output_gain(), 0.25);
    }

    #[test]
    fn live_settings_share_bus_levels_and_focus_mute() {
        let mut audio = Audio::inactive();
        let mut settings = AudioSettings::default();
        settings.volumes[0] = 0.5;
        settings.volumes[1] = 0.4;
        settings.mute_unfocused = true;
        audio.apply_settings(&settings);
        assert_eq!(audio.settings.volumes[1], 0.4);
        assert_eq!(audio.music_output_gain(), 0.2);
        audio.set_focused(false);
        assert_eq!(audio.music_output_gain(), 0.);
        audio.set_focused(true);
        settings.volumes[1] = 0.2;
        settings.volumes[2] = 0.6;
        audio.apply_settings(&settings);
        assert_eq!(audio.settings.volumes[1], 0.2);
        assert_eq!(audio.settings.volumes[2], 0.6);
        assert_eq!(audio.music_output_gain(), 0.1);
        audio.duck_gain = 0.5;
        audio.update_mix(90, MusicContext::Scene);
        assert_eq!(audio.duck_gain, 1.);
        assert_eq!(audio.music_output_gain(), 0.1);
    }
    #[test]
    fn april27_added_voice_clips_decode_to_audio_samples() {
        let score: serde_json::Value =
            serde_json::from_str(include_str!("../assets/direction/opening.json")).unwrap();
        let clips: std::collections::HashSet<_> = score["steps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| {
                let file = s["source"]["file"].as_str().unwrap();
                s["kind"] == "voice"
                    && (["seen1427.ss", "seen4427.ss", "seen6427.ss", "seen6727.ss"]
                        .contains(&file)
                        || (file == "seen7400.ss"
                            && (5488..=8116).contains(&s["source"]["line"].as_u64().unwrap())))
            })
            .map(|s| s["clip_id"].as_str().unwrap())
            .collect();
        assert_eq!(clips.len(), 1135);
        for id in clips {
            let bytes = voice_bytes(id).expect("required April 27 original voice");
            let mut decoder = Decoder::try_from(Cursor::new(bytes)).unwrap();
            assert!(decoder.next().is_some(), "empty voice {id}");
        }
    }

    #[test]
    fn every_retained_voice_clip_decodes_to_audio_samples() {
        let story =
            clannad_remake::story::Engine::parse(include_str!("../assets/story/opening.json"))
                .unwrap();
        let score: serde_json::Value =
            serde_json::from_str(include_str!("../assets/direction/opening.json")).unwrap();
        // A message can have different voices in conditional branches. Its
        // static text entry retains only one; execution uses the score's clip.
        let mut clips: std::collections::HashSet<&str> = story
            .story
            .nodes
            .iter()
            .filter_map(|n| n.voice.as_deref())
            .collect();
        clips.extend(
            score["steps"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|s| s["kind"] == "voice")
                .map(|s| s["clip_id"].as_str().unwrap()),
        );
        assert_eq!(clips.len(), VOICE_ASSETS.len());
        for id in clips {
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
        assert!(!music::specifications().is_empty());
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
