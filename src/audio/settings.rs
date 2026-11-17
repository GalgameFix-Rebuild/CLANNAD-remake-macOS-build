//! Original six sound buses and character groups, independent of an audio device.
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioBus {
    Master,
    Music,
    Voice,
    Effects,
    System,
    Movie,
}
impl AudioBus {
    pub const ALL: [Self; 6] = [
        Self::Master,
        Self::Music,
        Self::Voice,
        Self::Effects,
        Self::System,
        Self::Movie,
    ];
    pub const fn index(self) -> usize {
        match self {
            Self::Master => 0,
            Self::Music => 1,
            Self::Voice => 2,
            Self::Effects => 3,
            Self::System => 4,
            Self::Movie => 5,
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Self::Master => "总音量",
            Self::Music => "背景音乐",
            Self::Voice => "角色配音",
            Self::Effects => "音效 / 环境声",
            Self::System => "系统音效",
            Self::Movie => "影片声音",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct VoiceCharacter {
    /// Original CHRKOE setting slot, distinct from a voice resource number.
    pub code: u8,
    pub name: &'static str,
}

pub const VOICE_CHARACTERS: [VoiceCharacter; 20] = [
    VoiceCharacter {
        code: 0,
        name: "古河渚",
    },
    VoiceCharacter {
        code: 1,
        name: "藤林杏",
    },
    VoiceCharacter {
        code: 2,
        name: "一之濑琴美",
    },
    VoiceCharacter {
        code: 3,
        name: "坂上智代",
    },
    VoiceCharacter {
        code: 4,
        name: "伊吹风子",
    },
    VoiceCharacter {
        code: 5,
        name: "宫泽有纪宁",
    },
    VoiceCharacter {
        code: 6,
        name: "藤林椋",
    },
    VoiceCharacter {
        code: 7,
        name: "春原阳平",
    },
    VoiceCharacter {
        code: 8,
        name: "相乐美佐枝",
    },
    VoiceCharacter {
        code: 9,
        name: "古河秋生",
    },
    VoiceCharacter {
        code: 10,
        name: "古河早苗",
    },
    VoiceCharacter {
        code: 11,
        name: "伊吹公子",
    },
    VoiceCharacter {
        code: 12,
        name: "春原芽衣",
    },
    VoiceCharacter {
        code: 13,
        name: "幸村俊夫",
    },
    VoiceCharacter {
        code: 14,
        name: "芳野祐介",
    },
    VoiceCharacter {
        code: 15,
        name: "柊胜平",
    },
    VoiceCharacter {
        code: 16,
        name: "冈崎直幸",
    },
    VoiceCharacter {
        code: 17,
        name: "牡丹",
    },
    VoiceCharacter {
        code: 18,
        name: "其他角色",
    },
    VoiceCharacter {
        code: 19,
        name: "冈崎汐",
    },
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AudioSettings {
    pub volumes: [f32; 6],
    pub enabled: [bool; 6],
    pub bgm_ducking: bool,
    pub bgm_duck_volume: f32,
    pub mute_unfocused: bool,
    pub continue_voice: bool,
    pub keep_device_alive: bool,
    pub character_volumes: [f32; 20],
    pub character_enabled: [bool; 20],
}
impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            // Retain the remake's current listening levels while exposing every bus.
            volumes: [1., 0.28, 0.9, 1., 0.28, 0.5],
            enabled: [true; 6],
            bgm_ducking: true,
            bgm_duck_volume: 192. / 255.,
            mute_unfocused: false,
            continue_voice: false,
            keep_device_alive: false,
            character_volumes: [1.; 20],
            character_enabled: [true; 20],
        }
    }
}
impl AudioSettings {
    pub fn normalize(&mut self) {
        let defaults = Self::default();
        for (value, default) in self.volumes.iter_mut().zip(defaults.volumes) {
            *value = finite_unit(*value, default);
        }
        for value in &mut self.character_volumes {
            *value = crate::settings::finite_clamp(*value, 0., 2., 1.);
        }
        self.bgm_duck_volume = finite_unit(self.bgm_duck_volume, defaults.bgm_duck_volume);
    }

    /// Master mute is applied once, including when querying the master bus itself.
    pub fn bus_gain(&self, bus: AudioBus, focused: bool) -> f32 {
        if !self.enabled[0] || (self.mute_unfocused && !focused) {
            return 0.;
        }
        let master = finite_unit(self.volumes[0], 1.);
        if bus == AudioBus::Master {
            return master;
        }
        if self.enabled[bus.index()] {
            master * finite_unit(self.volumes[bus.index()], 0.)
        } else {
            0.
        }
    }

    pub fn voice_gain(&self, actor: u8, focused: bool) -> f32 {
        let group = actor_group(actor);
        if self.character_enabled[group] {
            self.bus_gain(AudioBus::Voice, focused)
                * crate::settings::finite_clamp(self.character_volumes[group], 0., 2., 1.)
        } else {
            0.
        }
    }
}

fn finite_unit(value: f32, default: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0., 1.)
    } else {
        default
    }
}

/// Gameexe.ini CHRKOE.018 owns actors 018/020/022/023/025.
pub fn actor_group(actor: u8) -> usize {
    match actor {
        0..=17 | 19 => actor as usize,
        _ => 18,
    }
}

struct VoiceMetadata {
    actors: HashMap<String, u8>,
    samples: [Option<String>; 20],
}

fn voice_metadata() -> &'static VoiceMetadata {
    static METADATA: OnceLock<VoiceMetadata> = OnceLock::new();
    METADATA.get_or_init(|| {
        #[derive(Deserialize)]
        struct Score {
            steps: Vec<Event>,
        }
        #[derive(Deserialize)]
        struct Event {
            clip_id: Option<String>,
            actor_code: Option<u8>,
        }
        let events =
            serde_json::from_str::<Score>(include_str!("../../assets/direction/opening.json"))
                .expect("validated embedded voice metadata")
                .steps;
        let mut metadata = VoiceMetadata {
            actors: HashMap::new(),
            samples: std::array::from_fn(|_| None),
        };
        for event in events {
            let (Some(clip), Some(actor)) = (event.clip_id, event.actor_code) else {
                continue;
            };
            let group = actor_group(actor);
            if metadata.samples[group].is_none() && super::voice_bytes(&clip).is_some() {
                metadata.samples[group] = Some(clip.clone());
            }
            metadata.actors.insert(clip, actor);
        }
        metadata
    })
}

pub fn voice_actor(id: &str) -> u8 {
    voice_metadata().actors.get(id).copied().unwrap_or(18)
}

/// First retained sample for a group; never substitute a different character's clip.
pub fn voice_preview_id(group: usize) -> Option<&'static str> {
    voice_metadata().samples.get(group)?.as_deref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buses_multiply_master_and_channel_and_mutes_are_independent() {
        let mut settings = AudioSettings::default();
        settings.volumes[0] = 0.5;
        settings.volumes[AudioBus::Music.index()] = 0.4;
        settings.volumes[AudioBus::Voice.index()] = 0.8;
        assert!((settings.bus_gain(AudioBus::Music, true) - 0.2).abs() < 1e-6);
        assert!((settings.bus_gain(AudioBus::Voice, true) - 0.4).abs() < 1e-6);
        assert_eq!(settings.bus_gain(AudioBus::Master, true), 0.5);
        settings.enabled[AudioBus::Music.index()] = false;
        assert_eq!(settings.bus_gain(AudioBus::Music, true), 0.);
        assert_eq!(settings.bus_gain(AudioBus::Voice, true), 0.4);
        settings.mute_unfocused = true;
        assert_eq!(settings.bus_gain(AudioBus::Voice, false), 0.);
        settings.enabled[0] = false;
        for bus in AudioBus::ALL {
            assert_eq!(settings.bus_gain(bus, true), 0.);
        }
    }

    #[test]
    fn voice_uses_actor_metadata_and_other_group_instead_of_resource_number() {
        assert_eq!(voice_actor("000"), 0);
        assert_eq!(voice_actor("341500800"), 6);
        assert_eq!(voice_actor("341500820"), 25);
        assert_eq!(actor_group(25), 18);
        assert_eq!(actor_group(19), 19);
        let mut settings = AudioSettings::default();
        settings.character_enabled[18] = false;
        assert_eq!(settings.voice_gain(25, true), 0.);
        assert_eq!(settings.voice_gain(6, true), 0.9);
        settings.character_volumes[6] = 0.5;
        assert_eq!(settings.voice_gain(6, true), 0.45);
        assert!(voice_preview_id(6).is_some());
        assert!(voice_preview_id(1).is_some());
        assert_eq!(voice_preview_id(17).map(voice_actor), Some(17));
        assert!(voice_preview_id(usize::MAX).is_none());
    }

    #[test]
    fn old_settings_default_missing_fields_and_invalid_gains_are_bounded() {
        let mut settings: AudioSettings = serde_json::from_str("{}").unwrap();
        settings.volumes[0] = 2.;
        settings.volumes[1] = f32::NAN;
        settings.character_volumes[0] = -1.;
        settings.normalize();
        assert_eq!(settings.volumes[0], 1.);
        assert_eq!(settings.volumes[1], 0.28);
        assert_eq!(settings.character_volumes[0], 0.);
    }
}
