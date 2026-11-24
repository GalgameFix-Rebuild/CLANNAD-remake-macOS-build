//! Resumable state for the additional April 16–18 stage actions.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StageEffects {
    pub composition: Composition,
    pub background_name: Option<String>,
    pub background_filter: String,
    pub background_changed: bool,
    pub background_close_window: bool,
    pub combo: Combo,
    pub flash: Option<Flash>,
    pub additive_white: Option<(u64, u64, bool)>,
    pub fantasy_title: Option<FantasyTitle>,
    pub message_clear: bool,
    pub message_instant: bool,
    pub voice_started_ms: u64,
    pub caption_voice: Option<(String, u64)>,
    pub pending_voice: Option<String>,
    pub message_voice: Option<String>,
    pub message_voice_bound: bool,
    pub ambient: HashMap<usize, super::MusicState>,
    pub pcm_volumes: HashMap<usize, u8>,
    pub botan: Option<Botan>,
    pub horizontal_beam: Option<(u64, u64)>,
    pub skill_master: Option<SkillMaster>,
    pub diagonal_beam: Option<(u64, u64, i32)>,
    pub transfer_student: Option<TransferStudent>,
    pub death_title: Option<u64>,
    pub fuko_teaser: Option<TransferStudent>,
    pub continuous_shake: Option<(u64, u32, u64)>,
    pub continuous_shake_y: i32,
    pub continuous_shake_stop: Option<(u64, u64)>,
    pub preserve_scene_voice: bool,
    pub voice_scene_policy_stack: Vec<bool>,
    pub baseball_credits: Option<u64>,
    pub light_release: Option<u64>,
    pub movie: Option<Movie>,
    pub movie_fade_to_white: Option<(u64, u64)>,
    pub route_credits: Option<u64>,
    pub true_credits: Option<u64>,
    pub true_credits_skip_fade: Option<(u64, u64)>,
    pub real_clocks: HashMap<usize, u64>,
    pub graphic_captions: Vec<GraphicCaption>,
    pub light_gain: Option<u64>,
    #[serde(default)]
    pub light_gain_resource: Option<String>,
    pub cursor_hidden: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Movie {
    pub resource: String,
    pub started_ms: u64,
    pub duration_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransferStudent {
    pub text: String,
    pub japanese: String,
    pub started_ms: u64,
    pub duration_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SkillMaster {
    pub text: String,
    pub japanese: String,
    pub started_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Botan {
    pub resource: String,
    pub gan_set: usize,
    pub looping: bool,
    pub started_ms: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Combo {
    pub visible: bool,
    pub counter_visible: bool,
    pub action: String,
    pub started_ms: u64,
    pub hits: i32,
    pub height: i32,
    pub text: String,
    pub slide: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Flash {
    pub color: [u8; 3],
    pub started_ms: u64,
    pub duration_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FantasyTitle {
    pub number: u32,
    pub started_ms: u64,
    pub white_out: bool,
    #[serde(default)]
    pub background_started_ms: Option<u64>,
    #[serde(default)]
    pub text_started_ms: Option<u64>,
    #[serde(default)]
    pub white_started_ms: Option<u64>,
}

impl Combo {
    pub fn apply(
        &mut self,
        action: &str,
        text: String,
        resource: Option<String>,
        now: u64,
        flags: &mut HashMap<String, i32>,
    ) {
        let hits = "@智代コンボヒット数";
        let height = "@智代コンボ高さ現在";
        let limit = "@智代コンボ高さ限界";
        self.action = action.into();
        self.started_ms = now;
        self.text = text;
        match action {
            "start" | "start_solo" => {
                *self = Self {
                    visible: false,
                    counter_visible: action == "start",
                    action: action.into(),
                    started_ms: now,
                    ..Self::default()
                };
                for (key, value) in [
                    (hits, 0),
                    (height, 0),
                    (limit, -140),
                    ("@智代コンボチェーン数", 0),
                ] {
                    flags.insert(key.into(), value);
                }
            }
            "weak" | "medium" | "special_a" | "special_b" | "special_b_silent" => {
                *flags.entry(hits.into()).or_default() += 1;
                let next = (flags.get(height).copied().unwrap_or(0) - 20)
                    .max(flags.get(limit).copied().unwrap_or(-140));
                flags.insert(height.into(), next);
                self.visible = true;
            }
            "raise_limit" => {
                *flags.entry(limit.into()).or_insert(-140) -= 140;
            }
            "chain" => {
                *flags.entry("@智代コンボチェーン数".into()).or_default() += 1;
            }
            "close_counter" => {
                let count = flags.get(hits).copied().unwrap_or(0);
                let best = flags.entry("@智代コンボ最高ヒット数".into()).or_default();
                *best = (*best).max(count);
                self.counter_visible = false;
            }
            "open_counter" => self.counter_visible = true,
            "end" | "hide" => {
                self.visible = false;
                self.counter_visible = false;
                self.slide = None;
            }
            "slide_start" => self.slide = resource,
            "slide_end" => self.slide = None,
            "vanish" => self.visible = false,
            _ => {}
        }
        self.hits = flags.get(hits).copied().unwrap_or(0);
        self.height = flags.get(height).copied().unwrap_or(0);
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraphicCaption {
    pub index: usize,
    pub resource: String,
    pub x: f32,
    pub y: f32,
    pub started_ms: u64,
    pub duration_ms: u64,
    pub clearing_ms: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Composition {
    pub portraits: Vec<PortraitPlacement>,
    pub background_overlay: Option<BackgroundOverlay>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PortraitPlacement {
    pub resource: String,
    pub x: i32,
    pub alpha: u8,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundOverlay {
    pub resource: String,
    pub alpha: u8,
}
