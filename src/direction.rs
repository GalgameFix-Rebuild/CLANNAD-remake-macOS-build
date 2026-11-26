//! Deterministic execution of the bounded, source-derived chapter score.
//! Rendering and audio consume this clock; waits never sleep the UI thread.
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
};
fn default_true() -> bool {
    true
}
mod effects;
pub use effects::{Botan, Combo, FantasyTitle, Flash, Movie, StageEffects, Composition, PortraitPlacement, BackgroundOverlay};

const SCENE_RESOURCES: &[&str] = &[
    "SIRO", "KURO", "AKA", "BG300", "BG031", "BG033", "FGNG01A", "FGNG01B", "FGNG01C", "FGNG01D",
    "FGNG01E", "BG011",
];
const CHAPTER_NUMERALS: [&str; 35] = [
    "一",
    "二",
    "三",
    "四",
    "五",
    "六",
    "七",
    "八",
    "九",
    "十",
    "十一",
    "十二",
    "十三",
    "十四",
    "十五",
    "十六",
    "十七",
    "十八",
    "十九",
    "二十",
    "二十一",
    "二十二",
    "二十三",
    "二十四",
    "二十五",
    "二十六",
    "二十七",
    "二十八",
    "二十九",
    "三十",
    "三十一",
    "三十二",
    "三十三",
    "三十四",
    "三十五",
];

fn calendar_day(id: &str) -> Option<usize> {
    if id.len() != 4 || !id.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let day = match &id[..2] {
        "04" => id[2..]
            .parse::<usize>()
            .ok()
            .filter(|day| (14..=30).contains(day))?,
        "05" => {
            30 + id[2..]
                .parse::<usize>()
                .ok()
                .filter(|day| (1..=31).contains(day))?
        }
        _ => return None,
    };
    (14..14 + CHAPTER_NUMERALS.len())
        .contains(&day)
        .then_some(day)
}

fn after_calendar_date(id: &str) -> Option<(u32, u32)> {
    let date = id.strip_prefix('B')?;
    if date.len() != 4 || !date.bytes().all(|c| c.is_ascii_digit()) { return None; }
    let month = date[..2].parse().ok()?;
    let day = date[2..].parse().ok()?;
    chrono::NaiveDate::from_ymd_opt(2004, month, day)?;
    Some((month, day))
}

fn valid_calendar_id(id: &str) -> bool {
    calendar_day(id).is_some() || after_calendar_date(id).is_some()
}

/// Stable review-day ordinals retain existing April save keys across months.
pub fn date_label(day: i32) -> String {
    if day > 30 {
        format!("5月{}日", day - 30)
    } else {
        format!("4月{day}日")
    }
}

fn valid_resource(resource: &str) -> bool {
    resource == "CURRENT"
        || SCENE_RESOURCES.contains(&resource.to_ascii_uppercase().as_str())
        || crate::assets::art(resource).is_some()
}
fn valid_composition(c: &Composition) -> bool {
    c.portraits.len() <= 4 && c.portraits.iter().all(|p| valid_portrait(&p.resource) && p.x.unsigned_abs() <= 2560)
        && c.background_overlay.as_ref().is_none_or(|p| valid_resource(&p.resource))
}

// The two authored BC00 bust-up cues have no image resource; they clear the actor.
fn valid_scheduled_portrait(resource: &str) -> bool {
    resource == "BC00" || valid_portrait(resource)
}

fn valid_filter(mode: &str) -> bool {
    ["", "none", "sepia", "negative"].contains(&mode)
        || mode.strip_prefix("dark:").and_then(|s|s.parse::<u8>().ok()).is_some()
}

fn valid_portrait(resource: &str) -> bool {
    crate::assets::art(resource).is_some() || crate::captions::get(resource).is_some() || ["KURO", "SIRO", "AKA", "FGMS23", "FGMS32", "FGMS33", "FGMS34"].contains(&resource)
}

#[derive(Clone, Debug, Deserialize)]
pub struct Value {
    variable: Option<String>,
    literal: Option<i32>,
    #[serde(default)]
    sum: Vec<Value>,
    #[serde(default)]
    offset: i32,
}
impl Value {
    fn get(&self, flags: &HashMap<String, i32>) -> i32 {
        if !self.sum.is_empty() {
            return self
                .sum
                .iter()
                .fold(0_i32, |total, v| total.saturating_add(v.get(flags)));
        }
        self.variable
            .as_ref()
            .map_or(self.literal.unwrap_or(0), |v| *flags.get(v).unwrap_or(&0))
            .saturating_add(self.offset)
    }
}
#[derive(Clone, Debug, Deserialize)]
pub struct ChoiceOption {
    pub text: String,
    #[serde(default)]
    pub text_id: Option<u64>,
    #[serde(default)]
    pub level_variable: Option<String>,
}
impl ChoiceOption {
    pub fn level_suffix(&self, flags: &HashMap<String, i32>) -> &'static str {
        match self
            .level_variable
            .as_ref()
            .map(|v| *flags.get(v).unwrap_or(&0))
        {
            None => "",
            Some(0) => " Lv1",
            Some(1) => " Lv2",
            Some(_) => " Master",
        }
    }
}
#[derive(Clone, Debug, Deserialize)]
struct ReviewRoute {
    #[serde(default)]
    start_cursor: usize,
    initial_flags: HashMap<String, i32>,
    choices: Vec<usize>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Step {
    Message {
        node_id: String,
        #[serde(default = "default_true")]
        wait_for_input: bool,
    },
    MessageGate,
    ClockStart { index: usize },
    ClockWait { index: usize, target_ms: u64 },
    ClockBranch { index: usize, before_ms: u64, target: usize },
    ClockReset { index: usize },
    MovieFadeToWhite { duration_ms: u64 },
    GraphicCaption { index: usize, resource: String, x: f32, y: f32, duration_ms: u64, replace: bool },
    CaptionClear { duration_ms: u64, #[serde(default)] index: Option<usize> },
    MusicVolume { volume: u8, duration_ms: u64 },
    AmbientVolume { channel: usize, volume: u8 },
    ClearMessage,
    Movie {
        show: bool,
        resource: String,
        duration_ms: u64,
    },
    Cursor {
        visible: bool,
    },
    TrueCredits { show: bool },
    TrueCreditsSkipFade { duration_ms: u64 },
    RouteCredits {
        show: bool,
    },
    LightGain {
        show: bool,
        #[serde(default)]
        resource: Option<String>,
    },
    BaseballCredits {
        show: bool,
    },
    LightRelease {
        show: bool,
    },
    ScreenNegative,
    HorizontalBeam {
        duration_ms: u64,
    },
    DiagonalBeam {
        direction: i32,
        duration_ms: u64,
    },
    FukoTeaser {
        show: bool,
        text: String,
        japanese: String,
        duration_ms: u64,
    },
    DeathTitle {
        show: bool,
    },
    TransferStudent {
        show: bool,
        text: String,
        japanese: String,
        duration_ms: u64,
    },
    ViolinOneShot {
        amplitude: u32,
        vertical_amplitude: i32,
        period_ms: u64,
        duration_ms: u64,
        decay_ms: u64,
    },
    ContinuousShake {
        amplitude: u32,
        period_ms: u64,
        #[serde(default)]
        vertical_amplitude: i32,
        #[serde(default)]
        stop_duration_ms: u64,
    },
    VoiceScenePolicy {
        action: String,
    },
    SkillMaster {
        text: String,
        text_id: u64,
        japanese: String,
    },
    SkillMasterEnd,
    Sound {
        resource: String,
        channel: usize,
        #[serde(default)]
        resumable: bool,
    },
    Ambient {
        resource: String,
        channel: usize,
        fade_ms: u64,
        #[serde(default = "default_true")]
        looping: bool,
    },
    AmbientFade {
        channel: usize,
        duration_ms: u64,
    },
    Botan {
        resource: String,
        gan_set: usize,
        looping: bool,
    },
    BotanStop,
    Combo {
        action: String,
        text: String,
        resource: Option<String>,
    },
    Flash {
        color: [u8; 3],
        duration_ms: u64,
    },
    AdditiveWhite {
        duration_ms: u64,
        reverse: bool,
        show: bool,
    },
    FantasyPhase {
        phase: String,
    },
    FantasyTitle {
        number: u32,
        white_out: bool,
    },
    VoiceWait {
        duration_ms: u64,
        #[serde(default = "default_true")]
        interruptible: bool,
    },
    PrepareScene {
        resource: String,
        filter_mode: String,
    },
    SceneWindow {
        close_window: bool,
    },
    Scene {
        #[serde(default)]
        composition: Composition,
        #[serde(default)]
        wipe_animation: Option<bool>,
        resource: String,
        #[serde(default)]
        inherit_filter: bool,
        #[serde(default)]
        update_background: bool,
        #[serde(default)]
        portraits: Vec<String>,
        duration_ms: u64,
        #[serde(default)]
        interruptible: bool,
        #[serde(default)]
        close_window: bool,
        #[serde(default)]
        filter_mode: String,
    },
    BackgroundOverlay {
        resource: String,
        alpha: u8,
    },
    Music {
        resource: String,
        #[serde(default)]
        fade_ms: u64,
        #[serde(default = "default_true")]
        looping: bool,
    },
    MusicFade {
        duration_ms: u64,
    },
    Voice {
        clip_id: String,
        #[serde(default)]
        source: Option<VoiceSource>,
        #[serde(default)]
        effect_only: bool,
        #[serde(default)]
        caption_voice: bool,
    },
    Wait {
        duration_ms: u64,
        #[serde(default)]
        interruptible: bool,
    },
    Window {
        show: Option<bool>,
        style: Option<String>,
        animation_mode: Option<i32>,
        animation_ms: Option<u64>,
        #[serde(default)]
        reset_mode: bool,
        #[serde(default)]
        reset_time: bool,
    },
    PscStart {
        index: usize,
    },
    PscEnd,
    Call {
        #[serde(default)]
        target: Option<usize>,
    },
    Return {},
    PortraitSchedule {
        resource: String,
        delay_ms: u64,
        duration_ms: u64,
    },
    PortraitMotion {
        motion: String,
        duration_ms: u64,
    },
    Branch {
        left: Value,
        op: String,
        right: Value,
        false_target: usize,
    },
    Goto {
        target: usize,
    },
    Assign {
        variable: String,
        value: Value,
    },
    Choice {
        variable: String,
        options: Vec<ChoiceOption>,
    },
    Chapter {
        date: String,
    },
    Shake {
        pattern: u32,
    },
    CalendarStart {
        id: String,
        label: String,
        illustration: String,
        date_resource: String,
    },
    CalendarPhase {
        phase: String,
    },
    Unsupported {
        classification: String,
        #[serde(default)]
        command: Option<String>,
    },
}

#[derive(Clone, Debug, Deserialize)]
pub struct VoiceSource {
    pub file: String,
}

#[derive(Debug, Deserialize)]
struct Score {
    #[serde(default)]
    entry_points: HashMap<String, EntryPoint>,
    #[serde(default)]
    persistent_flags: Vec<String>,
    steps: Vec<Step>,
    #[serde(default)]
    psc_definitions: Vec<PscDefinition>,
    #[serde(default)]
    review_routes: HashMap<String, ReviewRoute>,
    #[serde(default)]
    dated_review_routes: HashMap<String, ReviewRoute>,
    #[serde(default)]
    compatible_revisions: Vec<CompatibleRevision>,
    #[serde(default)]
    terminal_messages: Vec<String>,
}
#[derive(Clone, Debug, Deserialize)]
struct EntryPoint {
    cursor: usize,
    first_message: String,
    title: String,
}

#[derive(Debug, Deserialize)]
struct CompatibleRevision {
    fingerprint: String,
    #[serde(default)]
    cursors: Vec<usize>,
    #[serde(default)]
    identity_through: Option<usize>,
    #[serde(default)]
    finished_cursor: Option<usize>,
    #[serde(default)]
    finished_cursors: HashMap<String, usize>,
    #[serde(default)]
    conditional_finished_cursors: HashMap<String, ConditionalFinished>,
    #[serde(default)]
    message_restarts: HashMap<String, (String, usize)>,
    #[serde(default)]
    tail_cursors: Vec<usize>,
}

#[derive(Debug, Deserialize)]
struct ConditionalFinished { cursor: usize, variable: String, equals: i32 }

impl CompatibleRevision {
    fn map_cursor(&self, cursor: usize) -> Option<usize> {
        if self.identity_through.is_some_and(|end| cursor <= end) {
            Some(cursor)
        } else {
            self.cursors.get(cursor).copied().or_else(|| {
                self.identity_through
                    .and_then(|end| cursor.checked_sub(end + 1))
                    .and_then(|i| self.tail_cursors.get(i).copied())
            })
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Calendar {
    pub id: String,
    pub label: String,
    pub illustration: String,
    pub date_resource: String,
    pub started_ms: u64,
    pub background_started_ms: Option<u64>,
    pub parts_started_ms: Option<u64>,
}
impl Calendar {
    pub fn background_opacity(&self, now: u64) -> f32 {
        self.background_started_ms
            .map_or(0., |start| calendar_tr(now.saturating_sub(start)))
    }
    pub fn illustration_opacity(&self, now: u64) -> f32 {
        // Ordinary TR=-250 is clamped to 0 by the original property setter.
        self.parts_started_ms
            .map_or(0., |start| calendar_tr(now.saturating_sub(start)))
    }
    pub fn date_offset(&self, now: u64) -> f32 {
        let t = self.parts_started_ms.map_or(0., |start| {
            (now.saturating_sub(start) as f64 / 1000.).clamp(0., 1.)
        });
        // Original interpolation 2: quadratic ease-out, truncation toward zero.
        (-50. + 50. * (1. - (1. - t).powi(2))) as i32 as f32
    }
}
fn calendar_tr(elapsed: u64) -> f32 {
    (255. * (elapsed as f64 / 1000.).min(1.)) as u32 as f32 / 255.
}

#[derive(Debug, Deserialize)]
pub struct PscDefinition {
    pub index: usize,
    pub layers: Vec<LayerDefinition>,
    pub credit: Option<CreditDefinition>,
}
#[derive(Debug, Deserialize)]
pub struct CreditDefinition {
    pub heading: String,
    pub names: String,
}
#[derive(Debug, Deserialize)]
pub struct LayerDefinition {
    pub object_offset: usize,
    pub resource: String,
    pub animation: String,
    pub position: [i32; 2],
    pub start_set: usize,
    #[serde(default)]
    pub blend_id: i32,
    pub visible: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transition {
    #[serde(default)]
    pub from_composition: Composition,
    #[serde(default)]
    pub to_composition: Composition,
    pub from: String,
    pub to: String,
    pub started_ms: u64,
    pub duration_ms: u64,
    #[serde(default)]
    pub from_portraits: Vec<String>,
    #[serde(default)]
    pub to_portraits: Vec<String>,
    #[serde(default)]
    pub from_calendar: Option<Calendar>,
    #[serde(default)]
    pub from_filter: String,
    #[serde(default)]
    pub to_filter: String,
    #[serde(default)]
    pub from_tone: i32,
    #[serde(default)]
    pub to_tone: i32,
    #[serde(default)]
    pub from_motion: Option<PortraitMotion>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PortraitChange {
    pub resource: String,
    pub started_ms: u64,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PortraitMotion {
    pub motion: String,
    pub started_ms: u64,
    pub duration_ms: u64,
}

impl PortraitMotion {
    pub fn gan_sample(&self, elapsed: u64) -> (usize, u64) {
        match self.motion.as_str() {
            "drag" => (1, elapsed),
            "dropkick" => (7, elapsed),
            "tremble0" => (0, elapsed % 96),
            "tremble1" => (3, elapsed % 512),
            "tremble2" => (4, elapsed % 384),
            "facial_ready" => (6, 0),
            "facial2" => (4, elapsed % 384),
            _ => (0, elapsed),
        }
    }

    /// Preserve the original facial GAN's four discrete expressions. The
    /// remake uses complete redrawn variants instead of the engine's face tile.
    pub fn facial_resource(&self, bank: &AnimationBank, elapsed: u64) -> Option<&'static str> {
        let pattern = match self.motion.as_str() {
            "facial_ready" => 0,
            "facial2" => bank.sample("sshren10", 4, elapsed % 384)?.pattern,
            _ => return None,
        };
        ["CGSH23", "CGSH23F1", "CGSH23F2", "CGSH23F3"]
            .get(pattern as usize)
            .copied()
    }
}

impl Transition {
    pub fn progress(&self, now: u64) -> f32 {
        if now < self.started_ms {
            0.
        } else {
            fraction(now - self.started_ms, self.duration_ms)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Window {
    pub shown: bool,
    pub was_shown: bool,
    pub from_opacity: f32,
    pub changed_ms: u64,
    pub duration_ms: u64,
    pub animation_ms: u64,
    pub animation_mode: i32,
    pub style: String,
}
impl Default for Window {
    fn default() -> Self {
        Self {
            shown: false,
            was_shown: false,
            from_opacity: 0.,
            changed_ms: 0,
            duration_ms: 0,
            animation_ms: 300,
            animation_mode: 1,
            style: "normal".into(),
        }
    }
}
impl Window {
    pub fn opacity(&self, now: u64) -> f32 {
        let from = self.from_opacity;
        let to = if self.shown { 1. } else { 0. };
        from + (to - from) * fraction(now.saturating_sub(self.changed_ms), self.duration_ms)
    }
    fn show(&mut self, shown: bool, now: u64, duration_ms: u64) {
        if self.shown != shown {
            self.from_opacity = self.opacity(now);
            self.was_shown = self.shown;
            self.shown = shown;
            self.changed_ms = now;
            self.duration_ms = duration_ms;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActivePsc {
    pub index: usize,
    pub started_ms: u64,
}

/// Source channel volume is independent of play/stop fades and the playhead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VolumeState {
    pub started_ms: u64,
    pub duration_ms: u64,
    pub from: f32,
    pub to: f32,
}
impl Default for VolumeState {
    fn default() -> Self { Self { started_ms: 0, duration_ms: 0, from: 1., to: 1. } }
}
impl VolumeState {
    pub fn gain(&self, now: u64) -> f32 {
        self.from + (self.to - self.from) * fraction(now.saturating_sub(self.started_ms), self.duration_ms)
    }
    fn valid(&self, now: u64) -> bool {
        self.started_ms <= now && self.duration_ms <= 60000 && self.from.is_finite() && self.to.is_finite()
            && (0. ..=1.).contains(&self.from) && (0. ..=1.).contains(&self.to)
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MusicState {
    #[serde(default)]
    pub volume: VolumeState,
    pub resource: Option<String>,
    #[serde(default = "default_true")]
    pub looping: bool,
    pub started_ms: u64,
    pub fade_started_ms: u64,
    pub fade_duration_ms: u64,
    pub fade_from: f32,
    pub fade_to: f32,
}
impl Default for MusicState {
    fn default() -> Self {
        Self {
            volume: VolumeState::default(),
            resource: None,
            looping: true,
            started_ms: 0,
            fade_started_ms: 0,
            fade_duration_ms: 0,
            fade_from: 0.,
            fade_to: 0.,
        }
    }
}
impl MusicState {
    pub fn gain(&self, now: u64) -> f32 { self.fade_gain(now) * self.volume.gain(now) }
    fn fade_gain(&self, now: u64) -> f32 {
        self.fade_from
            + (self.fade_to - self.fade_from)
                * fraction(
                    now.saturating_sub(self.fade_started_ms),
                    self.fade_duration_ms,
                )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub effects: StageEffects,
    pub resource: String,
    #[serde(default)]
    pub portraits: Vec<String>,
    #[serde(default)]
    pub flags: HashMap<String, i32>,
    #[serde(default)]
    pub return_stack: Vec<usize>,
    #[serde(default)]
    pub filter_mode: String,
    #[serde(default)]
    pub portrait_change: Option<PortraitChange>,
    #[serde(default)]
    pub portrait_motion: Option<PortraitMotion>,
    #[serde(default = "initial_date")]
    pub date: String,
    #[serde(default)]
    pub shake: Option<Shake>,
    #[serde(default)]
    pub calendar: Option<Calendar>,
    pub transition: Option<Transition>,
    pub window: Window,
    pub psc: Vec<ActivePsc>,
    pub music: MusicState,
    pub message: Option<String>,
    pub message_started_ms: u64,
}
impl Default for State {
    fn default() -> Self {
        Self {
            effects: StageEffects::default(),
            resource: "KURO".into(),
            portraits: Vec::new(),
            flags: HashMap::new(),
            return_stack: Vec::new(),
            filter_mode: String::new(),
            portrait_change: None,
            portrait_motion: None,
            date: initial_date(),
            shake: None,
            calendar: None,
            transition: None,
            window: Window::default(),
            psc: Vec::new(),
            music: MusicState::default(),
            message: None,
            message_started_ms: 0,
        }
    }
}
impl State {
    /// Map the original date flag to the remake's reading footer. Plain black
    /// and white shots, event CGs and full-screen calendars carry no badge.
    pub fn date_visible(&self) -> bool {
        self.flags.get("@日付表示").copied().unwrap_or(0) != 0
            && self.calendar.is_none()
            && !matches!(self.resource.as_str(), "KURO" | "SIRO")
            && !self.resource.starts_with("FG")
    }
}
fn initial_date() -> String {
    "4月14日 · 第一章".into()
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shake {
    pub pattern: u32,
    pub started_ms: u64,
}
impl Shake {
    pub fn offset(&self, now: u64) -> [f32; 2] {
        let t = now.saturating_sub(self.started_ms);
        // Gameexe.ini SHAKE.003/.006/.007/.008, held frame durations in ms.
        let frames: &[(f32, f32, u64)] = match self.pattern {
            3 => &[
                (0., 10., 32),
                (0., -10., 32),
                (0., 10., 32),
                (0., -10., 24),
                (0., 10., 16),
            ],
            6 => &[(0., -10., 80), (0., 10., 80)],
            // Gameexe.ini SHAKE.005, first used by the April-22 teacher.
            5 => &[
                (0., 10., 32),
                (0., -10., 32),
                (0., 10., 32),
                (0., -10., 32),
                (0., 10., 24),
                (0., -10., 16),
            ],
            7 => &[
                (0., 160., 80),
                (0., -80., 80),
                (0., 40., 80),
                (0., -20., 80),
                (0., 10., 80),
                (0., -5., 80),
                (0., 2., 80),
                (0., -1., 80),
                (0., 1., 80),
            ],
            8 => &[(0., 5., 64), (0., 0., 16)],
            // Gameexe.ini SHAKE.009: the April-24 cupboard crash.
            9 => &[
                (120., 160., 80),
                (-80., -120., 80),
                (-100., 80., 80),
                (80., -60., 80),
                (-60., 40., 80),
                (40., -30., 80),
                (20., 20., 80),
                (-15., -15., 80),
                (-5., 10., 80),
                (10., -7., 80),
                (-2., 5., 80),
                (7., -3., 80),
                (2., 2., 80),
                (-2., -1., 80),
                (1., 1., 80),
            ],
            _ => &[],
        };
        if !frames.is_empty() {
            let mut elapsed = 0;
            for &(x, y, duration) in frames {
                elapsed += duration;
                if t < elapsed {
                    return [x, y];
                }
            }
            return [0., 0.];
        }
        match self.pattern {
            2 => {
                let x = if t < 32 {
                    10.
                } else if t < 56 {
                    -10.
                } else if t < 72 {
                    10.
                } else {
                    0.
                };
                [x, 0.]
            }
            1 => {
                let y = if t < 32 {
                    10.
                } else if t < 56 {
                    -10.
                } else if t < 72 {
                    10.
                } else {
                    0.
                };
                [0., y * 0.75]
            }
            4 => {
                let x = if t < 32 {
                    10.
                } else if t < 64 {
                    -10.
                } else if t < 96 {
                    10.
                } else if t < 120 {
                    -10.
                } else if t < 136 {
                    10.
                } else {
                    0.
                };
                [x, 0.]
            }
            13 if t >= 400 && t < 400 + 72 * 12 => {
                let sign = if (t - 400) % 72 < 36 { 1. } else { -1. };
                [20. * sign, 3. * sign]
            }
            _ => [0., 0.],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Barrier {
    Wait,
    Transition,
    Window,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Gate {
    Ready,
    Message,
    Choice,
    Time {
        until_ms: u64,
        interruptible: bool,
        barrier: Barrier,
    },
    Finished,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlaybackSnapshot {
    fingerprint: String,
    cursor: usize,
    pub now_ms: u64,
    pub state: State,
    pub gate: Gate,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cue {
    Message(String),
    Music(String),
    StopMusic,
    Voice(String),
    Sound { resource: String, channel: usize },
    Achievement(u8),
    End,
}

#[derive(Clone)]
pub struct Director {
    seek_target: Option<String>,
    message_snapshots: VecDeque<(String, PlaybackSnapshot)>,
    score: Arc<Score>,
    fingerprint: String,
    cursor: usize,
    pub now_ms: u64,
    pub state: State,
    pub gate: Gate,
    visual_speed: usize,
    no_transitions: bool,
    no_windows: bool,
}

impl Director {
    pub fn parse(json: &str) -> Result<Self> {
        let mut score: Score = serde_json::from_str(json).context("演出时间轴格式无效")?;
        ensure!(!score.steps.is_empty(), "演出时间轴为空");
        ensure!(score.review_routes.values().chain(score.dated_review_routes.values()).all(|r|r.start_cursor<score.steps.len()),"篇章检查起点无效");
        ensure!(score.entry_points.values().all(|e|e.cursor<score.steps.len() && score.steps.iter().any(|s|matches!(s,Step::Message{node_id,..} if node_id==&e.first_message))),"篇章入口无效");
        // Published scores retain the paired wipe switches as metadata. Their
        // straight-line sequences can be bound to the affected scenes without
        // changing event cursors or adding transient preferences to old saves.
        let mut scoped_wipe = None;
        for step in &mut score.steps {
            match step {
                Step::Unsupported { classification, command } => {
                    ensure!(classification == "nonvisual_metadata", "仍有未解析的视觉指令：{classification}");
                    match command.as_deref() {
                        Some("@WAIP_ANM_SO_SET(@ON)") => scoped_wipe = Some(true),
                        Some("@WAIP_ANM_SO_SET(@OFF)") => scoped_wipe = Some(false),
                        Some("@WAIP_ANM_SO_RESET") => scoped_wipe = None,
                        _ => {}
                    }
                }
                Step::Scene { wipe_animation, .. } if scoped_wipe.is_some() => {
                    *wipe_animation = scoped_wipe;
                }
                _ => {}
            }
        }
        for step in &score.steps {
            match step {
                Step::Branch {
                    op, false_target, ..
                } => {
                    ensure!(
                        ["==", "!=", ">", "<", ">=", "<="].contains(&op.as_str())
                            && *false_target <= score.steps.len(),
                        "分支指令无效"
                    );
                }
                Step::Goto { target } => ensure!(*target <= score.steps.len(), "跳转超出范围"),
                Step::ClockBranch { index, before_ms, target } => ensure!(*index < 16 && *before_ms <= 300000 && *target < score.steps.len(), "影片跳过条件无效"),
                Step::ClockReset { index } => ensure!(*index < 16, "影片时钟编号无效"),
                Step::TrueCreditsSkipFade { duration_ms } => ensure!(*duration_ms == 2500, "真结局字幕淡出时长无效"),
                Step::MovieFadeToWhite { duration_ms } => ensure!(*duration_ms <= 10000, "影片淡出时长无效"),
                Step::Call { target } => {
                    ensure!(target.is_none_or(|t| t < score.steps.len()), "调用超出范围")
                }
                Step::PortraitMotion {
                    motion,
                    duration_ms,
                } => ensure!(
                    [
                        "reset",
                        "sway",
                        "tremble0",
                "tremble1",
                        "tremble2",
                        "facial_ready",
                        "facial2",
                        "drag",
                        "rotate",
                        "spin",
                        "dropkick",
                        "lower",
                        "giant_swing",
                        "fly",
                        "bounce"
                    ]
                    .contains(&motion.as_str())
                        && *duration_ms <= 3000,
                    "人物移动指令无效"
                ),
                Step::BackgroundOverlay {resource,..} => ensure!(valid_resource(resource), "背景叠加资源无效"),
                Step::Scene { filter_mode, composition, .. } => ensure!(
                    valid_composition(composition) &&
                    valid_filter(filter_mode),
                    "画面滤镜或构图无效：{filter_mode} {composition:?}"
                ),
                Step::DiagonalBeam {
                    direction,
                    duration_ms,
                } => ensure!(
                    (-1..=1).contains(direction) && *duration_ms <= 3000,
                    "光带参数无效"
                ),
                Step::TransferStudent { duration_ms, .. } => {
                    ensure!(*duration_ms <= 10000, "标题时长无效")
                }
                Step::ViolinOneShot {
                    amplitude,
                    vertical_amplitude,
                    period_ms,
                    duration_ms,
                    decay_ms,
                } => ensure!(
                    *amplitude <= 160
                        && (-160..=160).contains(vertical_amplitude)
                        && (1..=10000).contains(period_ms)
                        && *duration_ms <= 5000
                        && *decay_ms > 0
                        && decay_ms < duration_ms,
                    "小提琴单次震动参数无效"
                ),
                Step::ContinuousShake {
                    amplitude,
                    period_ms,
                    vertical_amplitude,
                    stop_duration_ms,
                } => ensure!(
                    *amplitude <= 160
                        && (-160..=160).contains(vertical_amplitude)
                        && *stop_duration_ms <= 1000
                        && (1..=10000).contains(period_ms),
                    "持续震动参数无效"
                ),
                Step::VoiceScenePolicy { action } => ensure!(
                    ["push", "preserve", "pop"].contains(&action.as_str()),
                    "语音策略无效"
                ),
                Step::Choice { options, .. } => {
                    ensure!((2..=6).contains(&options.len()), "选择项数量无效")
                }
                Step::Shake { pattern } => {
                    ensure!(
                        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 13].contains(pattern),
                        "震动模式未绑定"
                    )
                }
                Step::CalendarStart { id, .. } => {
                    ensure!(valid_calendar_id(id), "日期超出当前章节范围")
                }
                Step::CalendarPhase { phase } => ensure!(
                    ["background", "parts"].contains(&phase.as_str()),
                    "日期演出阶段无效"
                ),
                Step::Sound { channel, .. } => ensure!(*channel < 8, "声音通道无效"),
                Step::Ambient { channel, resource, .. } => {
                    ensure!(*channel < 8 || (*channel == 15 && resource == "DANGO"), "环境声音通道无效");
                }
                Step::AmbientFade { channel, .. } | Step::AmbientVolume { channel, .. } => {
                    ensure!(*channel < 8 || *channel == 15, "环境声音通道无效");
                }
                Step::MusicVolume { duration_ms, .. } => ensure!(*duration_ms <= 60000, "音量包络时长无效"),
                Step::CaptionClear { index, .. } => ensure!(index.is_none_or(|i| i < 16), "图形文字索引无效"),
                _ => {}
            }
        }
        let hash = json.bytes().fold(0xcbf29ce484222325_u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x100000001b3)
        });
        Ok(Self {
            seek_target: None,
            message_snapshots: VecDeque::new(),
            score: Arc::new(score),
            fingerprint: format!("{hash:016x}"),
            cursor: 0,
            now_ms: 0,
            state: State::default(),
            gate: Gate::Ready,
            visual_speed: 0,
            no_transitions: false,
            no_windows: false,
        })
    }

    pub fn embedded() -> Result<Self> {
        Self::parse(include_str!("../assets/direction/opening.json"))
    }

    pub fn validate_nodes(&self, nodes: &[String]) -> Result<()> {
        // Called source files can revisit a retained message definition.
        // Validate its first occurrence against story order without requiring
        // duplicate story nodes for every execution position.
        let mut seen = std::collections::HashSet::new();
        let messages: Vec<_> = self
            .score
            .steps
            .iter()
            .filter_map(|s| match s {
                Step::Message { node_id, .. } if seen.insert(node_id) => Some(node_id),
                _ => None,
            })
            .collect();
        ensure!(
            messages.len() == nodes.len() && messages.iter().zip(nodes).all(|(a, b)| *a == b),
            "演出时间轴与剧情节点顺序不一致"
        );
        for step in &self.score.steps {
            match step {
                Step::Movie {
                    resource,
                    duration_ms,
                    ..
                } => ensure!(
                    crate::movies::duration_ms(resource) == Some(*duration_ms)
                        && !crate::movies::frames(resource).is_empty(),
                    "未绑定的影片"
                ),
                Step::TrueCredits { .. } => ensure!(
                    !crate::movies::TV_FILM.pictures.is_empty()
                        && crate::assets::music_bytes(crate::movies::TV_ENDING).is_some(),
                    "未绑定的真结局片尾资源"
                ),
                Step::RouteCredits { .. } => ensure!(
                    crate::credits::SCHOOL_ROLLS.iter().flat_map(|roll| roll.sheets).all(|id| crate::assets::art(id).is_some())
                        && crate::assets::art("BG043B").is_some() && crate::captions::get("FGMS15").is_some(),
                    "未绑定的片尾名单"
                ),
                Step::LightGain { resource, .. } => {
                    ensure!(crate::assets::art(resource.as_deref().unwrap_or("SHGET00")).is_some(), "未绑定的光玉演出")
                }
                Step::Music { resource, .. } => {
                    ensure!(
                        crate::assets::music_bytes(resource).is_some(),
                        "未绑定的配乐"
                    )
                }
                Step::Scene {
                    resource,
                    portraits,
                    ..
                } => {
                    ensure!(valid_resource(resource), "未绑定的场景：{resource}");
                    ensure!(
                        portraits.iter().all(|r| valid_portrait(r)),
                        "未绑定的角色或文字画面"
                    );
                }
                Step::PscStart { index } => {
                    ensure!(self.psc_definition(*index).is_some(), "缺少并行动画定义")
                }
                Step::CalendarStart {
                    id, illustration, ..
                } => {
                    ensure!(
                        valid_calendar_id(id) && crate::assets::art(illustration).is_some(),
                        "日期图片未绑定"
                    );
                }
                Step::PortraitSchedule { resource, .. } => {
                    ensure!(valid_scheduled_portrait(resource), "延时人物资源未绑定")
                }
                Step::Botan {
                    resource, gan_set, ..
                } => {
                    ensure!(
                        valid_portrait(resource) && [0, 1, 2, 6, 7, 8, 9, 10, 11].contains(gan_set),
                        "牡丹动画资源未绑定"
                    )
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub fn reset(&mut self) -> Vec<Cue> { self.reset_with_flags(HashMap::new()) }

    pub fn persistent_flags(&self) -> &[String] { &self.score.persistent_flags }

    pub fn entry_first_message(&self, name: &str) -> Option<&str> {
        self.score.entry_points.get(name).map(|e|e.first_message.as_str())
    }

    pub fn reset_with_flags(&mut self, flags: HashMap<String,i32>) -> Vec<Cue> {
        self.begin_at(0, flags, None)
    }

    pub fn reset_entry(&mut self, name: &str, flags: HashMap<String,i32>) -> Result<Vec<Cue>> {
        let entry=self.score.entry_points.get(name).context("当前尚未制作这一篇章")?.clone();
        Ok(self.begin_at(entry.cursor, flags, Some(entry.title)))
    }

    fn begin_at(&mut self, cursor: usize, flags: HashMap<String,i32>, title: Option<String>) -> Vec<Cue> {
        self.message_snapshots.clear();self.seek_target=None;
        self.cursor=cursor;self.now_ms=0;self.state=State::default();self.state.flags=flags;
        if let Some(title)=title { self.state.date=title; }
        self.gate=Gate::Ready;self.pump()
    }

    /// Global preferences apply when the next transition or window animation
    /// starts. Keep active animations and restored snapshots on their saved
    /// clock, so changing preferences never rewinds an effect or advances audio.
    pub fn set_visual_preferences(&mut self, speed: usize, no_transitions: bool, no_windows: bool) {
        self.visual_speed = speed.min(2);
        self.no_transitions = no_transitions;
        self.no_windows = no_windows;
    }

    fn visual_duration(&self, duration_ms: u64, disabled: bool) -> u64 {
        if disabled || self.visual_speed == 2 {
            0
        } else if self.visual_speed == 1 {
            duration_ms / 2
        } else {
            duration_ms
        }
    }

    fn show_window(&mut self, shown: bool) {
        let duration = self.visual_duration(self.state.window.animation_ms, self.no_windows);
        self.state.window.show(shown, self.now_ms, duration);
    }

    fn pump(&mut self) -> Vec<Cue> {
        let mut cues = Vec::new();
        let mut budget = self.score.steps.len() * 2;
        while self.gate == Gate::Ready && self.cursor < self.score.steps.len() {
            assert!(budget > 0, "direction control-flow cycle");
            budget -= 1;
            let step = self.score.steps[self.cursor].clone();
            self.cursor += 1;
            match step {
                Step::PrepareScene {
                    resource,
                    filter_mode,
                } => {
                    self.state.effects.background_name = Some(resource);
                    self.state.effects.background_filter = filter_mode;
                    self.state.effects.background_changed = true;
                    self.state.effects.background_close_window = true;
                }
                Step::SceneWindow { close_window } => {
                    self.state.effects.background_close_window = close_window
                }
                Step::Message {
                    node_id,
                    wait_for_input,
                } => {
                    self.show_window(true);
                    self.state.effects.message_clear = false;
                    self.state.effects.message_instant = !wait_for_input;
                    self.state.effects.caption_voice = None;
                    self.state.effects.message_voice = self.state.effects.pending_voice.take();
                    self.state.effects.message_voice_bound = true;
                    self.state.message = Some(node_id.clone());
                    self.state.message_started_ms = self.now_ms;
                    if wait_for_input || self.seek_target.as_ref() == Some(&node_id) {
                        self.gate = Gate::Message;
                    }
                    if self.seek_target.is_none() || self.seek_target.as_ref() == Some(&node_id) {
                        let mut bookmark = self.snapshot();
                        bookmark.gate = Gate::Message;
                        self.message_snapshots
                            .push_back((node_id.clone(), bookmark));
                        if self.message_snapshots.len() > 8 {
                            self.message_snapshots.pop_front();
                        }
                    }
                    cues.push(Cue::Message(node_id));
                }
                Step::Scene {
                    composition,
                    wipe_animation,
                    resource,
                    inherit_filter,
                    update_background,
                    portraits,
                    duration_ms,
                    interruptible,
                    close_window,
                    filter_mode,
                } => {
                    self.state.effects.additive_white = None;
                    self.state.effects.graphic_captions.retain(|c| crate::captions::get(&c.resource).is_some_and(|c| c.preserve_on_scene));
                    let pending = resource == "CURRENT" && self.state.effects.background_changed;
                    let resource = if resource == "CURRENT" {
                        self.state
                            .effects
                            .background_name
                            .clone()
                            .unwrap_or_else(|| self.state.resource.clone())
                    } else {
                        resource
                    };
                    let filter_mode = if inherit_filter {
                        if self.state.effects.background_name.is_some() {
                            self.state.effects.background_filter.clone()
                        } else {
                            self.state.filter_mode.clone()
                        }
                    } else {
                        filter_mode
                    };
                    let close_window =
                        close_window || (pending && self.state.effects.background_close_window);
                    if pending {
                        self.state.effects.background_changed = false;
                    }
                    if update_background {
                        self.state.effects.background_name = Some(resource.clone());
                        self.state.effects.background_filter = filter_mode.clone();
                    }

                    self.state.effects.fantasy_title = None;
                    self.state.effects.botan = None;
                    let animate = wipe_animation.unwrap_or(!self.no_transitions);
                    let duration_ms = self.visual_duration(duration_ms, !animate);
                    let close_ms = if close_window && self.state.window.shown {
                        self.show_window(false);
                        self.state.window.duration_ms
                    } else {
                        0
                    };
                    let transition = Transition {
                        from_composition: self.state.effects.composition.clone(),
                        to_composition: composition.clone(),
                        from: self.state.resource.clone(),
                        to: resource.clone(),
                        started_ms: self.now_ms + close_ms,
                        duration_ms,
                        from_portraits: self.state.portraits.clone(),
                        to_portraits: portraits.clone(),
                        from_calendar: self.state.calendar.take(),
                        from_filter: self.state.filter_mode.clone(),
                        to_filter: filter_mode.clone(),
                        from_tone: *self.state.flags.get("@キャラ色").unwrap_or(&0),
                        to_tone: *self.state.flags.get("@キャラ色").unwrap_or(&0),
                        from_motion: self.state.portrait_motion.take(),
                    };
                    self.state.effects.composition = composition;
                    self.state.resource = resource;
                    self.state.portraits = portraits;
                    self.state.filter_mode = filter_mode;
                    self.state.portrait_change = None;
                    self.state.transition = Some(transition);
                    self.wait(duration_ms + close_ms, interruptible, Barrier::Transition);
                }
                Step::BackgroundOverlay { resource, alpha } => {
                    self.state.effects.composition.background_overlay = Some(BackgroundOverlay {resource, alpha});
                }
                Step::Music {
                    resource,
                    fade_ms,
                    looping,
                } => {
                    // Original-engine H probe: playing the same active BGM
                    // leaves get_play_pos unchanged. A stop/fade is separate.
                    if self.state.music.resource.as_ref() == Some(&resource)
                        && self.state.music.fade_to == 1.
                    {
                        continue;
                    }
                    self.state.music = MusicState {
                        volume: self.state.music.volume.clone(),
                        resource: Some(resource.clone()),
                        started_ms: self.now_ms,
                        fade_started_ms: self.now_ms,
                        fade_duration_ms: fade_ms,
                        fade_from: if fade_ms == 0 { 1. } else { 0. },
                        fade_to: 1.,
                        looping,
                    };
                    cues.push(Cue::Music(resource));
                }
                Step::MusicFade { duration_ms } => {
                    let gain = self.state.music.fade_gain(self.now_ms);
                    self.state.music.fade_from = gain;
                    self.state.music.fade_to = 0.;
                    self.state.music.fade_started_ms = self.now_ms;
                    self.state.music.fade_duration_ms = duration_ms;
                    // Asynchronous, matching bgm.stop(time). A following wait owns blocking.
                }
                Step::Ambient {
                    resource,
                    channel,
                    fade_ms,
                    looping,
                } => {
                    self.state.effects.ambient.insert(
                        channel,
                        MusicState {
                            volume: VolumeState { from: self.state.effects.pcm_volumes.get(&channel).copied().unwrap_or(255) as f32 / 255., to: self.state.effects.pcm_volumes.get(&channel).copied().unwrap_or(255) as f32 / 255., ..VolumeState::default() },
                            resource: Some(resource),
                            started_ms: self.now_ms,
                            fade_started_ms: self.now_ms,
                            fade_duration_ms: fade_ms,
                            fade_from: if fade_ms == 0 { 1. } else { 0. },
                            fade_to: 1.,
                            looping,
                        },
                    );
                }
                Step::AmbientFade {
                    channel,
                    duration_ms,
                } => {
                    if let Some(track) = self.state.effects.ambient.get_mut(&channel) {
                        track.fade_from = track.fade_gain(self.now_ms);
                        track.fade_to = 0.;
                        track.fade_started_ms = self.now_ms;
                        track.fade_duration_ms = duration_ms;
                    }
                }
                Step::Botan {
                    resource,
                    gan_set,
                    looping,
                } => {
                    self.state.portraits = vec![resource.clone()];
                    self.state.effects.botan = Some(Botan {
                        resource,
                        gan_set,
                        looping,
                        started_ms: self.now_ms,
                    });
                }
                Step::BotanStop => {
                    if let Some(botan) = &mut self.state.effects.botan {
                        botan.gan_set = 12;
                        botan.looping = false;
                        botan.started_ms = self.now_ms;
                    }
                }
                Step::Voice {
                    clip_id,
                    source,
                    effect_only,
                    caption_voice,
                } => {
                    self.state.effects.caption_voice = caption_voice.then_some((clip_id.clone(),self.now_ms));
                    self.state.effects.voice_started_ms = self.now_ms;
                    // seen9071's hit vocalization is an effect, rather than
                    // the next narrative message's recorded dialogue voice.
                    if effect_only {
                        self.state.effects.pending_voice = None;
                    } else if source.as_ref().is_none_or(|s| s.file != "seen9071.ss") {
                        self.state.effects.pending_voice = Some(clip_id.clone());
                    }
                    cues.push(Cue::Voice(clip_id));
                }
                Step::CalendarStart {
                    id,
                    label,
                    illustration,
                    date_resource,
                } => {
                    // Route-specific files can jump directly to their next
                    // day's calendar without passing a main-script Chapter.
                    self.state.date = if let Some((month, day)) = after_calendar_date(&id) {
                        format!("After Story · {month}月{day}日")
                    } else {
                        let day = calendar_day(&id).expect("validated calendar date");
                        format!("{} · 第{}章", date_label(day as i32), CHAPTER_NUMERALS[day - 14])
                    };
                    self.show_window(false);
                    self.state.window.duration_ms = 0;
                    self.state.transition = None;
                    self.state.calendar = Some(Calendar {
                        id,
                        label,
                        illustration,
                        date_resource,
                        started_ms: self.now_ms,
                        background_started_ms: None,
                        parts_started_ms: None,
                    });
                }
                Step::CalendarPhase { phase } => {
                    let calendar = self
                        .state
                        .calendar
                        .as_mut()
                        .expect("calendar phase without start");
                    if phase == "background" {
                        calendar.background_started_ms = Some(self.now_ms);
                    } else {
                        calendar.parts_started_ms = Some(self.now_ms);
                    }
                }
                Step::ClockStart { index } => { self.state.effects.real_clocks.insert(index,self.now_ms); }
                Step::ClockBranch { index, before_ms, target } => {
                    if self.state.effects.real_clocks.get(&index).is_some_and(|start| self.now_ms.saturating_sub(*start) < before_ms) { self.cursor = target; }
                }
                Step::ClockReset { index } => { self.state.effects.real_clocks.remove(&index); }
                Step::MovieFadeToWhite { duration_ms } => { self.state.effects.movie_fade_to_white = Some((self.now_ms, duration_ms)); }
                Step::ClockWait { index, target_ms } => {
                    let start=*self.state.effects.real_clocks.get(&index).unwrap_or(&self.now_ms);
                    self.wait(start.saturating_add(target_ms).saturating_sub(self.now_ms),false,Barrier::Wait);
                }
                Step::GraphicCaption { index,resource,x,y,duration_ms,replace } => {
                    let captions=&mut self.state.effects.graphic_captions;
                    if replace { captions.clear(); }
                    captions.retain(|c| c.index!=index);
                    captions.push(effects::GraphicCaption {index,resource,x,y,started_ms:self.now_ms,duration_ms,clearing_ms:None});
                }
                Step::CaptionClear { duration_ms, index } => {
                    for c in &mut self.state.effects.graphic_captions {
                        if index.is_none_or(|i| i == c.index) { c.started_ms=self.now_ms;c.clearing_ms=Some(duration_ms); }
                    }
                }
                Step::MusicVolume { volume, duration_ms } => {
                    let gain = self.state.music.volume.gain(self.now_ms);
                    self.state.music.volume = VolumeState { started_ms: self.now_ms, duration_ms, from: gain, to: volume as f32 / 255. };
                }
                Step::AmbientVolume { channel, volume } => {
                    self.state.effects.pcm_volumes.insert(channel, volume);
                    if let Some(track) = self.state.effects.ambient.get_mut(&channel) {
                        track.volume = VolumeState { started_ms: self.now_ms, duration_ms: 0, from: volume as f32 / 255., to: volume as f32 / 255. };
                    }
                }
                Step::Wait {
                    duration_ms,
                    interruptible,
                } => self.wait(duration_ms, interruptible, Barrier::Wait),
                Step::Window {
                    show,
                    style,
                    animation_mode,
                    animation_ms,
                    reset_mode,
                    reset_time,
                } => {
                    let window = &mut self.state.window;
                    if let Some(style) = style {
                        window.style = style;
                    }
                    if let Some(mode) = animation_mode {
                        window.animation_mode = mode;
                    }
                    if let Some(ms) = animation_ms {
                        window.animation_ms = ms;
                    }
                    if reset_mode {
                        window.animation_mode = 1;
                    }
                    if reset_time {
                        window.animation_ms = 300;
                    }
                    if let Some(show) = show {
                        let changed = window.shown != show;
                        self.show_window(show);
                        let duration = if changed {
                            self.state.window.duration_ms
                        } else {
                            0
                        };
                        self.wait(duration, true, Barrier::Window);
                    }
                }
                Step::PscStart { index } => {
                    let group = if index == 7 { 0 } else { index % 2 };
                    self.state
                        .psc
                        .retain(|p| (if p.index == 7 { 0 } else { p.index % 2 }) != group);
                    self.state.psc.push(ActivePsc {
                        index,
                        started_ms: self.now_ms,
                    });
                }
                Step::PscEnd => self.state.psc.clear(),
                Step::Branch {
                    left,
                    op,
                    right,
                    false_target,
                } => {
                    let a = left.get(&self.state.flags);
                    let b = right.get(&self.state.flags);
                    let passes = match op.as_str() {
                        "==" => a == b,
                        "!=" => a != b,
                        ">" => a > b,
                        "<" => a < b,
                        ">=" => a >= b,
                        "<=" => a <= b,
                        _ => unreachable!(),
                    };
                    if !passes {
                        self.cursor = false_target;
                    }
                }
                Step::Goto { target } => self.cursor = target,
                Step::Call {
                    target: Some(target),
                } => {
                    self.state.return_stack.push(self.cursor);
                    self.cursor = target;
                }
                Step::Return {} => {
                    if let Some(target) = self.state.return_stack.pop() {
                        self.cursor = target;
                    }
                }
                Step::PortraitSchedule {
                    resource,
                    delay_ms,
                    duration_ms,
                } => {
                    self.state.portrait_change = Some(PortraitChange {
                        resource,
                        started_ms: self.now_ms + delay_ms,
                        duration_ms,
                    });
                }
                Step::PortraitMotion {
                    motion,
                    duration_ms,
                } => {
                    self.state.portrait_motion = if motion == "reset" {
                        None
                    } else {
                        Some(PortraitMotion {
                            motion,
                            started_ms: self.now_ms,
                            duration_ms,
                        })
                    };
                }
                Step::MessageGate => {
                    if self.state.message.is_some() {
                        self.gate = Gate::Message;
                    }
                }
                Step::ClearMessage => self.state.effects.message_clear = true,
                Step::ScreenNegative => self.state.filter_mode = "negative".into(),
                Step::HorizontalBeam { duration_ms } => {
                    self.state.effects.horizontal_beam = Some((self.now_ms, duration_ms));
                }
                Step::DiagonalBeam {
                    direction,
                    duration_ms,
                } => {
                    self.state.effects.diagonal_beam = Some((self.now_ms, duration_ms, direction));
                }
                Step::FukoTeaser {
                    show,
                    text,
                    japanese,
                    duration_ms,
                } => {
                    self.state.effects.fuko_teaser = show.then_some(effects::TransferStudent {
                        text,
                        japanese,
                        duration_ms,
                        started_ms: self.now_ms,
                    });
                }
                Step::DeathTitle { show } => {
                    self.state.effects.death_title = show.then_some(self.now_ms);
                }
                Step::TransferStudent {
                    show,
                    text,
                    japanese,
                    duration_ms,
                } => {
                    self.state.effects.transfer_student =
                        show.then_some(effects::TransferStudent {
                            text,
                            japanese,
                            started_ms: self.now_ms,
                            duration_ms,
                        });
                }
                Step::ViolinOneShot {
                    amplitude,
                    vertical_amplitude,
                    period_ms,
                    duration_ms,
                    decay_ms,
                } => {
                    // Native interpretation: 22 total 50 ms oscillations,
                    // with the last five oscillations decaying asynchronously.
                    let effects = &mut self.state.effects;
                    effects.continuous_shake = Some((self.now_ms, amplitude, period_ms));
                    effects.continuous_shake_y = vertical_amplitude;
                    effects.continuous_shake_stop =
                        Some((self.now_ms + duration_ms - decay_ms, decay_ms));
                }
                Step::ContinuousShake {
                    amplitude,
                    period_ms,
                    vertical_amplitude,
                    stop_duration_ms,
                } => {
                    let effects = &mut self.state.effects;
                    if amplitude == 0 && stop_duration_ms > 0 {
                        effects.continuous_shake_stop = effects
                            .continuous_shake
                            .map(|_| (self.now_ms, stop_duration_ms));
                    } else {
                        effects.continuous_shake =
                            (amplitude > 0).then_some((self.now_ms, amplitude, period_ms));
                        effects.continuous_shake_y = vertical_amplitude;
                        effects.continuous_shake_stop = None;
                    }
                }
                Step::VoiceScenePolicy { action } => {
                    let effects = &mut self.state.effects;
                    match action.as_str() {
                        "push" => effects
                            .voice_scene_policy_stack
                            .push(effects.preserve_scene_voice),
                        "preserve" => effects.preserve_scene_voice = true,
                        "pop" => {
                            effects.preserve_scene_voice =
                                effects.voice_scene_policy_stack.pop().unwrap_or(false)
                        }
                        _ => unreachable!("validated voice policy"),
                    }
                }
                Step::SkillMaster {
                    text,
                    text_id: _,
                    japanese,
                } => {
                    self.state.effects.skill_master = Some(effects::SkillMaster {
                        text,
                        japanese,
                        started_ms: self.now_ms,
                    });
                }
                Step::SkillMasterEnd => self.state.effects.skill_master = None,
                Step::Sound {
                    resource,
                    channel,
                    resumable,
                } => {
                    // PCM tracks with authored stop/fade use a saved non-looping
                    // clock. New scores opt in per event; TUNAMI keeps its
                    // existing saved envelope.
                    if resource == "TUNAMI" || resumable {
                        self.state.effects.ambient.insert(
                            channel,
                            MusicState {
                                resource: Some(resource),
                                looping: false,
                                started_ms: self.now_ms,
                                fade_started_ms: self.now_ms,
                                fade_from: 1.,
                                fade_to: 1.,
                                ..MusicState::default()
                            },
                        );
                    } else {
                        cues.push(Cue::Sound { resource, channel });
                    }
                }
                Step::Combo {
                    action,
                    text,
                    resource,
                } => self.state.effects.combo.apply(
                    &action,
                    text,
                    resource,
                    self.now_ms,
                    &mut self.state.flags,
                ),
                Step::AdditiveWhite {
                    duration_ms,
                    reverse,
                    show,
                } => {
                    self.state.effects.additive_white =
                        show.then_some((self.now_ms, duration_ms, reverse));
                }
                Step::Flash { color, duration_ms } => {
                    self.state.effects.flash = Some(Flash {
                        color,
                        duration_ms,
                        started_ms: self.now_ms,
                    })
                }
                Step::Movie {
                    show,
                    resource,
                    duration_ms,
                } => {
                    self.state.effects.movie_fade_to_white = None;
                    self.state.effects.movie = show.then_some(Movie {
                        resource,
                        started_ms: self.now_ms,
                        duration_ms,
                    });
                }
                Step::Cursor { visible } => self.state.effects.cursor_hidden = !visible,
                Step::TrueCredits { show } => {
                    self.state.effects.true_credits = show.then_some(self.now_ms);
                    self.state.effects.true_credits_skip_fade = None;
                    if !show && self.state.music.resource.as_deref() == Some(crate::movies::TV_ENDING) {
                        self.state.music = MusicState::default();
                        cues.push(Cue::StopMusic);
                    }
                }
                Step::TrueCreditsSkipFade { duration_ms } => { self.state.effects.true_credits_skip_fade = Some((self.now_ms, duration_ms)); }
                Step::RouteCredits { show } => {
                    self.state.effects.route_credits = show.then_some(self.now_ms)
                }
                Step::LightGain { show, resource } => {
                    self.state.effects.light_gain = show.then_some(self.now_ms);
                    self.state.effects.light_gain_resource = resource
                }
                Step::BaseballCredits { show } => {
                    self.show_window(false);
                    self.state.effects.baseball_credits = show.then_some(self.now_ms);
                }
                Step::LightRelease { show } => {
                    self.state.effects.light_release = show.then_some(self.now_ms);
                }
                Step::FantasyTitle { number, white_out } => {
                    self.show_window(false);
                    self.state.effects.fantasy_title = Some(FantasyTitle {
                        number,
                        white_out,
                        started_ms: self.now_ms,
                        background_started_ms: None,
                        text_started_ms: None,
                        white_started_ms: None,
                    });
                }
                Step::FantasyPhase { phase } => {
                    if let Some(title) = &mut self.state.effects.fantasy_title {
                        match phase.as_str() {
                            "background" => title.background_started_ms = Some(self.now_ms),
                            "text" => title.text_started_ms = Some(self.now_ms),
                            "white" => title.white_started_ms = Some(self.now_ms),
                            _ => {}
                        }
                    }
                }
                Step::VoiceWait { duration_ms, interruptible } => {
                    let end = self
                        .state
                        .effects
                        .voice_started_ms
                        .saturating_add(duration_ms);
                    self.wait(end.saturating_sub(self.now_ms), interruptible, Barrier::Wait);
                }
                Step::Assign { variable, value } => {
                    let v = value.get(&self.state.flags);
                    self.state.flags.insert(variable, v);
                }
                Step::Choice { .. } => self.gate = Gate::Choice,
                Step::Chapter { date } => self.state.date = date,
                Step::Shake { pattern } => {
                    self.state.shake = if pattern == 0 {
                        None
                    } else {
                        Some(Shake {
                            pattern,
                            started_ms: self.now_ms,
                        })
                    }
                }
                Step::Unsupported { command, .. } => {
                    if let Some(id) = command
                        .as_deref()
                        .and_then(|cmd| cmd.strip_prefix("@アチーブメント("))
                        .and_then(|cmd| cmd.strip_suffix(')'))
                        .and_then(|id| id.parse().ok())
                    {
                        cues.push(Cue::Achievement(id));
                    }
                }
                Step::Call { target: None } => {}
            }
        }
        if self.cursor == self.score.steps.len() && self.gate == Gate::Ready {
            self.state.effects.graphic_captions.clear();
            self.gate = Gate::Finished;
            cues.push(Cue::End);
        }
        cues
    }

    fn wait(&mut self, ms: u64, interruptible: bool, barrier: Barrier) {
        if ms > 0 {
            self.gate = Gate::Time {
                until_ms: self.now_ms.saturating_add(ms),
                interruptible,
                barrier,
            };
        }
    }

    pub fn tick(&mut self, delta_ms: u64) -> Vec<Cue> {
        let target = self.now_ms.saturating_add(delta_ms);
        let mut cues = Vec::new();
        if let Some(motion) = &self.state.portrait_motion {
            let period = if motion.motion == "spin" { 540 } else { 800 };
            if ["giant_swing", "spin"].contains(&motion.motion.as_str())
                && target.saturating_sub(motion.started_ms) / period
                    > self.now_ms.saturating_sub(motion.started_ms) / period
            {
                cues.push(Cue::Sound {
                    resource: "SWING".into(),
                    channel: 0,
                });
            }
        }
        loop {
            match self.gate {
                Gate::Ready => cues.extend(self.pump()),
                Gate::Time { until_ms, .. } if until_ms <= target => {
                    self.now_ms = until_ms;
                    self.gate = Gate::Ready;
                    cues.extend(self.pump());
                }
                _ => {
                    self.now_ms = target;
                    break;
                }
            }
        }
        if self
            .state
            .effects
            .continuous_shake_stop
            .is_some_and(|(start, duration)| self.now_ms.saturating_sub(start) >= duration)
        {
            self.state.effects.continuous_shake = None;
            self.state.effects.continuous_shake_y = 0;
            self.state.effects.continuous_shake_stop = None;
        }
        self.settle_portrait(false);
        cues
    }

    fn settle_portrait(&mut self, force: bool) {
        if self
            .state
            .portrait_change
            .as_ref()
            .is_some_and(|c| force || self.now_ms >= c.started_ms + c.duration_ms)
        {
            let change = self.state.portrait_change.take().unwrap();
            self.state.portraits = if change.resource == "BC00" { Vec::new() } else { vec![change.resource] };
        }
    }

    pub fn advance(&mut self) -> Vec<Cue> {
        match self.gate {
            Gate::Message => {
                self.settle_portrait(true);
                self.gate = Gate::Ready;
                self.pump()
            }
            Gate::Time {
                ref barrier,
                interruptible: true,
                ..
            } => {
                // End only this barrier; independent GAN and audio clocks keep actual elapsed time.
                if matches!(barrier, Barrier::Transition) {
                    if let Some(transition) = &mut self.state.transition {
                        transition.duration_ms = 0;
                    }
                    self.state.window.duration_ms = 0;
                } else if matches!(barrier, Barrier::Window) {
                    self.state.window.duration_ms = 0;
                }
                self.gate = Gate::Ready;
                self.pump()
            }
            _ => Vec::new(),
        }
    }

    pub fn is_message(&self) -> bool {
        self.gate == Gate::Message
    }
    pub fn choice_options(&self) -> &[ChoiceOption] {
        if self.gate == Gate::Choice
            && let Some(Step::Choice { options, .. }) =
                self.score.steps.get(self.cursor.saturating_sub(1))
        {
            options
        } else {
            &[]
        }
    }
    pub fn choose(&mut self, index: usize) -> Result<Vec<Cue>> {
        ensure!(self.gate == Gate::Choice, "当前没有待选项");
        let Step::Choice { variable, options } = &self.score.steps[self.cursor - 1] else {
            bail!("选择位置无效")
        };
        ensure!(index < options.len(), "选择项不存在");
        self.state.flags.insert(variable.clone(), index as i32);
        self.gate = Gate::Ready;
        Ok(self.pump())
    }

    /// Completed story endings are distinguished from a bounded chapter or subroutine.
    pub fn is_story_ending(&self) -> bool {
        self.gate == Gate::Finished && self.state.message.as_ref()
            .is_some_and(|id| self.score.terminal_messages.contains(id))
    }

    /// Number of consumed events; identifies the source event owning the gate.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Entry state for a message emitted during the last frame, including
    /// automatic lines that were followed immediately by another action.
    pub fn take_message_snapshot(&mut self, id: &str) -> Option<PlaybackSnapshot> {
        let index = self
            .message_snapshots
            .iter()
            .position(|(node, _)| node == id)?;
        self.message_snapshots
            .remove(index)
            .map(|(_, snapshot)| snapshot)
    }

    /// Rebuild a shot's canonical entry by replaying preceding effects without audio side effects.
    pub fn seek(&mut self, id: &str) -> Result<()> {
        self.seek_entry(id, None, None)
    }

    pub fn seek_on_day(&mut self, id: &str, day: i32) -> Result<()> {
        self.seek_entry(id, None, Some(day))
    }

    pub fn seek_calendar(&mut self, id: &str) -> Result<()> {
        let index = self
            .score
            .steps
            .iter()
            .position(|s| matches!(s,Step::CalendarStart{id:date,..} if date==id))
            .context("缺少日期过场")?;
        let node = self.score.steps[index..]
            .iter()
            .find_map(|s| {
                if let Step::Message { node_id, .. } = s {
                    Some(node_id.clone())
                } else {
                    None
                }
            })
            .context("日期过场之后没有剧情")?;
        self.seek_entry(&node, Some(id), None)
    }

    fn seek_entry(&mut self, id: &str, calendar: Option<&str>, day: Option<i32>) -> Result<()> {
        ensure!(
            self.score
                .steps
                .iter()
                .any(|s| matches!(s, Step::Message { node_id, .. } if node_id == id)),
            "演出时间轴中没有该台词：{id}"
        );
        let route = day
            .and_then(|day| self.score.dated_review_routes.get(&format!("{day}:{id}")))
            .or_else(|| self.score.review_routes.get(id))
            .cloned();
        self.message_snapshots.clear();
        self.seek_target = Some(id.to_string());
        self.cursor = route.as_ref().map_or(0, |r|r.start_cursor);
        self.now_ms = 0;
        self.state = State::default();
        self.gate = Gate::Ready;
        if let Some(route) = &route {
            self.state.flags = route.initial_flags.clone();
        }
        self.pump();
        let mut choices = route.map(|r| r.choices).unwrap_or_default().into_iter();
        for _ in 0..=self.score.steps.len() * 2 {
            if calendar.is_some_and(|id| self.state.calendar.as_ref().is_some_and(|c| c.id == id)) {
                self.seek_target = None;
                return Ok(());
            }
            if calendar.is_none()
                && self.is_message()
                && self.state.message.as_deref() == Some(id)
                && day.is_none_or(|day| self.state.date.starts_with(&date_label(day)))
            {
                self.seek_target = None;
                return Ok(());
            }
            match self.gate {
                Gate::Time { until_ms, .. } => {
                    self.tick(until_ms.saturating_sub(self.now_ms));
                }
                Gate::Message => {
                    self.advance();
                }
                Gate::Choice => {
                    self.choose(choices.next().context("检查入口缺少分支路径")?)?;
                }
                Gate::Ready => {
                    self.pump();
                }
                Gate::Finished => break,
            }
        }
        bail!("无法恢复演出位置：{id}")
    }

    pub fn snapshot(&self) -> PlaybackSnapshot {
        PlaybackSnapshot {
            fingerprint: self.fingerprint.clone(),
            cursor: self.cursor,
            now_ms: self.now_ms,
            state: self.state.clone(),
            gate: self.gate.clone(),
        }
    }

    /// Preserve live flags, clocks, history and gates across reviewed revisions,
    /// remapping cursors through their original source events.
    pub fn upgrade_snapshot(&self, mut saved: PlaybackSnapshot) -> Result<PlaybackSnapshot> {
        if saved.fingerprint != self.fingerprint {
            let revision = self
                .score
                .compatible_revisions
                .iter()
                .find(|r| r.fingerprint == saved.fingerprint)
                .context("存档的演出时间轴版本不同")?;
            let restart = saved
                .state
                .message
                .as_ref()
                .and_then(|id| revision.message_restarts.get(id));
            let conditional_finished=saved.state.message.as_ref().and_then(|id| revision.conditional_finished_cursors.get(id));
            saved.cursor = if let Some((id, cursor)) = restart {
                saved.state.message = Some(id.clone());
                saved.gate = Gate::Ready;
                *cursor
            // A prior chapter endpoint can still be terminal on one source
            // branch. Resume its explicit continuation first so saved flags
            // select that branch; unrelated endings have no continuation map.
            } else if saved.gate == Gate::Finished && let Some(continuation)=conditional_finished {
                if saved.state.flags.get(&continuation.variable).copied().unwrap_or(0)==continuation.equals {continuation.cursor}else{self.score.steps.len()}
            } else if saved.gate == Gate::Finished
                && let Some(cursor) = saved
                    .state
                    .message
                    .as_ref()
                    .and_then(|id| self.score.compatible_revisions.iter().rev()
                        .find_map(|r| r.finished_cursors.get(id)))
            {
                *cursor
            } else if saved.gate == Gate::Finished
                && saved
                    .state
                    .message
                    .as_ref()
                    .is_some_and(|id| self.score.terminal_messages.contains(id))
            {
                self.score.steps.len()
            } else if saved.gate == Gate::Finished && revision.finished_cursor.is_some() {
                revision.finished_cursor.unwrap()
            } else {
                revision
                    .map_cursor(saved.cursor)
                    .context("旧存档演出位置超出范围")?
            };
            for cursor in &mut saved.state.return_stack {
                *cursor = revision
                    .map_cursor(*cursor)
                    .context("旧存档调用位置超出范围")?;
            }
            // A formerly finished April-15 prefix now continues into the day.
            if saved.gate == Gate::Finished && saved.cursor < self.score.steps.len() {
                if let Some(Step::Chapter { date }) =
                    self.score.steps.get(saved.cursor.saturating_sub(1))
                {
                    saved.state.date = date.clone();
                }
                saved.gate = Gate::Ready;
            }
            saved.fingerprint = self.fingerprint.clone();
            if saved.state.effects.true_credits.is_some()
                && saved.state.music.resource.as_deref() == Some("BGM34")
                && self.score.steps.iter().any(|step| matches!(step,
                    Step::Music { resource, .. } if resource == crate::movies::TV_ENDING))
            {
                saved.state.music.resource = Some(crate::movies::TV_ENDING.into());
            }
        }
        Ok(saved)
    }

    fn validate_calendar(&self, calendar: &Calendar, now: u64) -> Result<()> {
        ensure!(self.score.steps.iter().any(|s|matches!(s,Step::CalendarStart{id,label,illustration,date_resource}
            if id==&calendar.id && label==&calendar.label && illustration==&calendar.illustration && date_resource==&calendar.date_resource)),"日期资源或文字无效");
        ensure!(
            calendar.started_ms <= now
                && calendar
                    .background_started_ms
                    .is_none_or(|t| t >= calendar.started_ms && t <= now)
                && calendar.parts_started_ms.is_none_or(|t| t
                    >= calendar.background_started_ms.unwrap_or(u64::MAX)
                    && t <= now),
            "日期过场时钟无效"
        );
        Ok(())
    }

    fn before_first_message(&self, start: usize, target: usize, returns: &[usize]) -> bool {
        let mut pending = vec![(start, Vec::new())];
        let mut visited = std::collections::HashSet::new();
        while let Some((cursor, mut stack)) = pending.pop() {
            if cursor == target && stack == returns { return true; }
            if stack.len() > 32 || !visited.insert((cursor, stack.clone())) { continue; }
            match self.score.steps.get(cursor) {
                None | Some(Step::Message { .. }) => (),
                Some(Step::Goto { target }) => pending.push((*target, stack)),
                Some(Step::Branch { false_target, .. }) | Some(Step::ClockBranch { target: false_target, .. }) => {
                    pending.push((*false_target, stack.clone()));
                    pending.push((cursor + 1, stack));
                }
                Some(Step::Call { target: Some(target) }) => {
                    stack.push(cursor + 1); pending.push((*target, stack));
                }
                Some(Step::Return {}) => {
                    if let Some(next) = stack.pop() { pending.push((next, stack)); }
                }
                Some(_) => pending.push((cursor + 1, stack)),
            }
        }
        false
    }

    pub fn validate_snapshot(&self, saved: &PlaybackSnapshot, node: &str) -> Result<()> {
        if let Some(c) = &saved.state.calendar {
            self.validate_calendar(c, saved.now_ms)?;
        }
        ensure!(
            valid_composition(&saved.state.effects.composition) && valid_resource(&saved.state.resource)
                && saved.state.portraits.iter().all(|r| valid_portrait(r)),
            "存档中的场景资源无效"
        );
        if let Some(t) = &saved.state.transition {
            if let Some(c) = &t.from_calendar {
                self.validate_calendar(c, saved.now_ms)?;
            }
            ensure!(
                valid_composition(&t.from_composition) && valid_composition(&t.to_composition) && valid_resource(&t.from)
                    && valid_resource(&t.to)
                    && t.from_portraits
                        .iter()
                        .chain(&t.to_portraits)
                        .all(|r| valid_portrait(r)),
                "存档中的转场资源无效"
            );
        }
        ensure!(
            saved
                .state
                .music
                .resource
                .as_ref()
                .is_none_or(|r| crate::assets::music_bytes(r).is_some()),
            "存档中的配乐资源无效"
        );
        if let Gate::Time { until_ms, .. } = saved.gate {
            // Long authored sequences (the baseball roll) retain their source
            // wait bound; ordinary transitions keep the existing 10s guard.
            let maximum_wait = match self.score.steps.get(saved.cursor.saturating_sub(1)) {
                Some(Step::Wait { duration_ms, .. }) => (*duration_ms).max(10000),
                Some(Step::ClockWait { target_ms, .. }) => (*target_ms).max(10000),
                _ => 10000,
            };
            ensure!(
                until_ms >= saved.now_ms && until_ms - saved.now_ms <= maximum_wait,
                "等待截止时间无效"
            );
        }
        ensure!(
            saved.fingerprint == self.fingerprint,
            "存档的演出时间轴版本不同"
        );
        ensure!(
            saved.cursor > 0 && saved.cursor <= self.score.steps.len(),
            "演出位置超出范围"
        );
        let initial_node = self.score.steps.iter().find_map(|s| match s {
            Step::Message { node_id, .. } => Some(node_id.as_str()),
            _ => None,
        });
        let pending_entry = saved.state.message.is_none() && self.score.entry_points.values().any(|entry|
            entry.first_message == node && self.before_first_message(entry.cursor, saved.cursor, &saved.state.return_stack));
        ensure!(
            saved.state.message.as_deref() == Some(node)
                || (saved.state.message.is_none() && (pending_entry ||
                    (initial_node == Some(node)
                    && self.score.steps[..saved.cursor]
                        .iter()
                        .all(|s| !matches!(s, Step::Message { .. }))))),
            "演出位置和剧情位置不一致"
        );
        if saved.gate == Gate::Message {
            ensure!(
                matches!(&self.score.steps[saved.cursor-1], Step::Message { node_id, .. } if node_id == node)
                    || matches!(&self.score.steps[saved.cursor - 1], Step::MessageGate),
                "演出阻塞位置无效"
            );
        }
        if saved.gate == Gate::Choice {
            ensure!(
                matches!(&self.score.steps[saved.cursor - 1], Step::Choice { .. }),
                "选择阻塞位置无效"
            );
        }
        ensure!(
            saved.state.flags.len() <= 256
                && saved
                    .state
                    .flags
                    .iter()
                    .all(|(k, v)| k.len() <= 256 && v.unsigned_abs() <= 1000000),
            "剧情变量无效"
        );
        ensure!(
            saved.state.return_stack.len() <= 8
                && saved.state.return_stack.iter().all(|&pc| pc > 0
                    && matches!(
                        self.score.steps.get(pc - 1),
                        Some(Step::Call { target: Some(_) })
                    )),
            "存档调用栈无效"
        );
        ensure!(
            valid_filter(&saved.state.filter_mode),
            "存档滤镜无效"
        );
        ensure!(
            saved
                .state
                .portrait_change
                .as_ref()
                .is_none_or(|c| valid_scheduled_portrait(&c.resource)
                    && c.duration_ms <= 2000
                    && c.started_ms <= saved.now_ms + 10000),
            "延时表情状态无效"
        );
        ensure!(
            saved.state.portrait_motion.as_ref().is_none_or(|m| [
                "sway",
                "tremble0",
                "tremble1",
                "tremble2",
                "facial_ready",
                "facial2",
                "drag",
                "rotate",
                "spin",
                "dropkick",
                "lower",
                "giant_swing",
                "fly",
                "bounce"
            ]
            .contains(&m.motion.as_str())
                && m.started_ms <= saved.now_ms
                && m.duration_ms <= 3000),
            "人物移动状态无效"
        );
        ensure!(
            saved
                .state
                .shake
                .as_ref()
                .is_none_or(|s| [1, 2, 3, 4, 5, 6, 7, 8, 9, 13].contains(&s.pattern)
                    && s.started_ms <= saved.now_ms),
            "震动状态无效"
        );
        ensure!(
            saved
                .state
                .psc
                .iter()
                .all(|p| p.index <= 7 && p.started_ms <= saved.now_ms),
            "动画起点无效"
        );
        ensure!(
            saved.state.music.volume.valid(saved.now_ms)
                && saved.state.music.fade_from.is_finite()
                && (0. ..=1.).contains(&saved.state.music.fade_from),
            "音乐包络无效"
        );
        ensure!(
            saved
                .state
                .effects
                .additive_white
                .is_none_or(|(start, duration, _)| start <= saved.now_ms && duration <= 60000),
            "加算白幕时钟无效"
        );
        ensure!(
            saved.state.effects.pcm_volumes.len() <= 16
                && saved.state.effects.pcm_volumes.keys().all(|channel| *channel < 16)
                && saved.state.effects.ambient.len() <= 9
                && saved
                    .state
                    .effects
                    .ambient
                    .iter()
                    .all(|(channel, track)| (*channel < 8 || (*channel == 15 && track.resource.as_deref() == Some("DANGO")))
                        && matches!(
                            track.resource.as_deref(),
                            Some(
                                "AME"
                                    | "NAMI"
                                    | "TUNAMI"
                                    | "SENRITU"
                                    | "KYOFU"
                                    | "UOO"
                                    | "KNOCK"
                                    | "RING"
                                    | "MUSHI"
                                    | "HOWACHA"
                                    | "ENGINE"
                                    | "HIGURASHI"
                                    | "ABURA"
                                    | "RAIN_IN"
                                    | "RAIN_OUT"
                                    | "KUMA"
                                    | "DANGO"
                                    | "SIZEN"
                            )
                        )
                        && (track.looping
                            == matches!(
                                track.resource.as_deref(),
                                Some("AME" | "NAMI" | "RING" | "MUSHI" | "RAIN_IN" | "RAIN_OUT" | "HIGURASHI" | "ABURA" | "DANGO" | "SIZEN")
                            ))
                        && track.volume.valid(saved.now_ms)
                        && track.started_ms <= saved.now_ms
                        && track.fade_started_ms <= saved.now_ms
                        && track.fade_duration_ms <= 60000
                        && track.fade_from.is_finite()
                        && (0. ..=1.).contains(&track.fade_from)
                        && track.fade_to.is_finite()
                        && (0. ..=1.).contains(&track.fade_to)),
            "环境声音状态无效"
        );
        ensure!(
            saved
                .state
                .effects
                .diagonal_beam
                .is_none_or(|(start, duration, direction)| start <= saved.now_ms
                    && duration <= 3000
                    && (-1..=1).contains(&direction))
                && saved
                    .state
                    .effects
                    .continuous_shake
                    .is_none_or(|(start, amplitude, period)| start <= saved.now_ms
                        && amplitude <= 160
                        && (1..=10000).contains(&period))
                && (-160..=160).contains(&saved.state.effects.continuous_shake_y)
                && saved
                    .state
                    .effects
                    .continuous_shake_stop
                    .is_none_or(
                        |(start, duration)| start <= saved.now_ms.saturating_add(5000)
                            && duration <= 1000
                            && saved.state.effects.continuous_shake.is_some()
                    )
                && saved
                    .state
                    .effects
                    .transfer_student
                    .as_ref()
                    .is_none_or(|title| title.started_ms <= saved.now_ms
                        && title.duration_ms <= 10000
                        && title.text.len() <= 512
                        && title.japanese.len() <= 512)
                && saved
                    .state
                    .effects
                    .death_title
                    .is_none_or(|start| start <= saved.now_ms)
                && saved
                    .state
                    .effects
                    .fuko_teaser
                    .as_ref()
                    .is_none_or(|title| title.started_ms <= saved.now_ms
                        && title.duration_ms <= 10000
                        && title.text.len() <= 512
                        && title.japanese.len() <= 512)
                && saved.state.effects.voice_scene_policy_stack.len() <= 8,
            "章节演出状态无效"
        );
        ensure!(
            saved
                .state
                .effects
                .botan
                .as_ref()
                .is_none_or(|b| valid_portrait(&b.resource)
                    && [0, 1, 2, 6, 7, 8, 9, 10, 11, 12].contains(&b.gan_set)
                    && b.started_ms <= saved.now_ms),
            "牡丹动画状态无效"
        );
        ensure!(
            saved
                .state
                .effects
                .movie
                .as_ref()
                .is_none_or(|movie| crate::movies::duration_ms(&movie.resource) == Some(movie.duration_ms)
                    && movie.started_ms <= saved.now_ms)
                && saved.state.effects.movie_fade_to_white.is_none_or(|(start, duration)| saved.state.effects.movie.is_some() && start <= saved.now_ms && duration <= 10000)
                && saved
                    .state
                    .effects
                    .route_credits
                    .is_none_or(|start| start <= saved.now_ms)
                && saved
                    .state
                    .effects
                    .light_gain
                    .is_none_or(|start| start <= saved.now_ms),
            "影片或结局演出时钟无效"
        );
        ensure!(saved.state.effects.true_credits.is_none_or(|start| start <= saved.now_ms) && saved.state.effects.true_credits_skip_fade.is_none_or(|(start,duration)| saved.state.effects.true_credits.is_some() && start <= saved.now_ms && duration == 2500), "真结局字幕时钟无效");
        ensure!(saved.state.effects.caption_voice.as_ref().is_none_or(|(id,start)| *start<=saved.now_ms && self.score.steps.iter().any(|s|matches!(s,Step::Voice{clip_id,caption_voice:true,..}if clip_id==id))), "字幕配音状态无效");
        ensure!(saved.state.effects.real_clocks.len()<=16 && saved.state.effects.real_clocks.iter().all(|(i,t)| *i<16 && *t<=saved.now_ms), "演出绝对时钟无效");
        ensure!(saved.state.effects.graphic_captions.len()<=16 && saved.state.effects.graphic_captions.iter().all(|c| c.index<16 && c.started_ms<=saved.now_ms && c.duration_ms<=10000 && c.clearing_ms.is_none_or(|t|t<=10000) && c.x.is_finite() && c.y.is_finite() && c.x>=0. && c.x<=1600. && c.y>=0. && c.y<=1200. && (c.resource=="KOTOMI_CARD" || crate::captions::get(&c.resource).is_some() || (crate::assets::art(&format!("{}_ZH",c.resource)).is_some() && crate::assets::art(&c.resource).is_some()))), "图形文字状态无效");
        ensure!(saved.state.effects.light_gain_resource.as_deref().is_none_or(|r|["SHGET00","SHGET01","SHGET02"].contains(&r) && crate::assets::art(r).is_some()), "光玉手部资源无效");
        Ok(())
    }

    pub fn restore(&mut self, saved: PlaybackSnapshot, node: &str) -> Result<()> {
        let saved = self.upgrade_snapshot(saved)?;
        self.validate_snapshot(&saved, node)?;
        self.message_snapshots.clear();
        self.seek_target = None;
        self.cursor = saved.cursor;
        self.now_ms = saved.now_ms;
        self.state = saved.state;
        self.gate = saved.gate;
        Ok(())
    }

    pub fn psc_definition(&self, index: usize) -> Option<&PscDefinition> {
        self.score.psc_definitions.iter().find(|d| d.index == index)
    }
}

fn fraction(elapsed: u64, duration: u64) -> f32 {
    if duration == 0 {
        1.
    } else {
        (elapsed as f64 / duration as f64).clamp(0., 1.) as f32
    }
}

#[derive(Debug, Deserialize)]
pub struct AnimationBank {
    pub animations: HashMap<String, Animation>,
}
#[derive(Debug, Deserialize)]
pub struct Animation {
    pub sets: Vec<AnimationSet>,
}
#[derive(Debug, Deserialize)]
pub struct AnimationSet {
    pub duration_ms: u64,
    pub frames: Vec<AnimationFrame>,
}
#[derive(Debug, Deserialize)]
pub struct AnimationFrame {
    pub pattern: i32,
    pub x: i32,
    pub y: i32,
    pub tr_byte: u8,
    pub z: i32,
    pub cumulative_start: u64,
    pub cumulative_end: u64,
}
impl AnimationBank {
    pub fn embedded() -> Result<Self> {
        Ok(serde_json::from_str(include_str!(
            "../assets/direction/animations.json"
        ))?)
    }
    pub fn sample(&self, name: &str, set: usize, elapsed: u64) -> Option<&AnimationFrame> {
        let animation = self.animations.get(&name.to_ascii_lowercase())?;
        let set = animation.sets.get(set)?;
        let index = set.frames.partition_point(|f| f.cumulative_end <= elapsed);
        // One-shot GAN holds the final attributes; fade-out frames decide visibility.
        set.frames
            .get(index.min(set.frames.len().saturating_sub(1)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Director {
        Director::parse(
            r#"{"steps":[
          {"kind":"music","resource":"BGM01"},
          {"kind":"message","node_id":"a"},
          {"kind":"music_fade","duration_ms":2500},
          {"kind":"wait","duration_ms":2500,"interruptible":false},
          {"kind":"wait","duration_ms":6250,"interruptible":true},
          {"kind":"music","resource":"BGM02A"},
          {"kind":"message","node_id":"b"}]}"#,
        )
        .unwrap()
    }

    fn visual_sample() -> Director {
        Director::parse(
            r#"{"steps":[
              {"kind":"message","node_id":"a"},
              {"kind":"scene","resource":"BG300","duration_ms":1000,"close_window":true},
              {"kind":"message","node_id":"b"},
              {"kind":"scene","resource":"BG031","duration_ms":800,"close_window":true},
              {"kind":"message","node_id":"c"}]}"#,
        )
        .unwrap()
    }

    #[test]
    fn visual_speed_changes_only_scene_and_window_durations() {
        for (speed, transition_ms, window_ms) in [(0, 1000, 300), (1, 500, 150), (2, 0, 0)] {
            let mut d = visual_sample();
            d.set_visual_preferences(speed, false, false);
            d.reset();
            assert_eq!(d.state.window.duration_ms, window_ms);
            d.tick(300);
            d.advance();
            assert_eq!(d.now_ms, 300);
            let transition = d.state.transition.as_ref().unwrap();
            assert_eq!(transition.duration_ms, transition_ms);
            assert_eq!(transition.started_ms, 300 + window_ms);
            if speed < 2 {
                assert_eq!(
                    d.gate,
                    Gate::Time {
                        until_ms: 300 + window_ms + transition_ms,
                        interruptible: false,
                        barrier: Barrier::Transition,
                    }
                );
                d.tick(window_ms + transition_ms);
            }
            assert_eq!(d.state.message.as_deref(), Some("b"));
            assert_eq!(d.state.window.duration_ms, window_ms);
        }
    }

    #[test]
    fn scoped_wipe_animation_survives_restore_and_returns_to_player_preference() {
        let score = r#"{"steps":[
            {"kind":"message","node_id":"a"},
            {"kind":"unsupported","classification":"nonvisual_metadata","command":"@WAIP_ANM_SO_SET(@ON)"},
            {"kind":"scene","resource":"SIRO","duration_ms":1000},
            {"kind":"scene","resource":"KURO","duration_ms":2000},
            {"kind":"unsupported","classification":"nonvisual_metadata","command":"@WAIP_ANM_SO_RESET"},
            {"kind":"scene","resource":"SIRO","duration_ms":3000},
            {"kind":"message","node_id":"b"}]}"#;
        let mut director = Director::parse(score).unwrap();
        director.set_visual_preferences(0, true, true);
        director.reset();
        director.advance();
        assert_eq!(director.state.transition.as_ref().unwrap().duration_ms, 1000);
        director.tick(400);
        let saved = director.snapshot();
        let mut resumed = Director::parse(score).unwrap();
        resumed.set_visual_preferences(0, true, true);
        resumed.restore(saved, "a").unwrap();
        resumed.tick(600);
        assert_eq!(resumed.state.transition.as_ref().unwrap().duration_ms, 2000);
        resumed.tick(2000);
        assert_eq!(resumed.state.message.as_deref(), Some("b"));
        assert_eq!(resumed.state.transition.as_ref().unwrap().duration_ms, 0);
    }

    #[test]
    fn disabling_transitions_and_windows_are_independent() {
        let mut d = visual_sample();
        d.set_visual_preferences(0, true, false);
        d.reset();
        d.tick(300);
        d.advance();
        assert_eq!(d.state.window.duration_ms, 300);
        let transition = d.state.transition.as_ref().unwrap();
        assert_eq!(transition.duration_ms, 0);
        assert_eq!(transition.progress(d.now_ms), 0.); // Hold the old picture while closing.
        d.tick(300);
        assert_eq!(d.state.message.as_deref(), Some("b"));
        assert_eq!(d.state.transition.as_ref().unwrap().progress(d.now_ms), 1.);

        d.set_visual_preferences(0, false, true);
        d.reset();
        assert_eq!(d.state.window.opacity(d.now_ms), 1.);
        d.advance();
        assert_eq!(d.state.window.duration_ms, 0);
        assert_eq!(d.state.transition.as_ref().unwrap().duration_ms, 1000);
        assert_eq!(
            d.gate,
            Gate::Time {
                until_ms: 1000,
                interruptible: false,
                barrier: Barrier::Transition,
            }
        );

        let mut explicit = Director::parse(
            r#"{"steps":[
              {"kind":"window","show":true,"animation_ms":750},
              {"kind":"message","node_id":"a"},
              {"kind":"window","show":false,"animation_ms":400},
              {"kind":"message","node_id":"b"}]}"#,
        )
        .unwrap();
        explicit.set_visual_preferences(0, false, true);
        explicit.reset();
        assert_eq!(explicit.state.message.as_deref(), Some("a"));
        assert_eq!(explicit.now_ms, 0);
        explicit.advance();
        assert_eq!(explicit.state.message.as_deref(), Some("b"));
        assert_eq!(explicit.now_ms, 0);
        assert_eq!(explicit.state.window.duration_ms, 0);
        assert_eq!(explicit.state.window.animation_ms, 400); // Keep authored timing for later changes.
    }

    #[test]
    fn visual_preferences_do_not_accelerate_waits_audio_or_parallel_animation_clocks() {
        let mut d = Director::parse(
            r#"{"steps":[
              {"kind":"music","resource":"BGM01"},
              {"kind":"psc_start","index":0},
              {"kind":"message","node_id":"a"},
              {"kind":"music_fade","duration_ms":2000},
              {"kind":"wait","duration_ms":2000},
              {"kind":"voice","clip_id":"000"},
              {"kind":"message","node_id":"b"}]}"#,
        )
        .unwrap();
        d.set_visual_preferences(2, true, true);
        d.reset();
        d.advance();
        assert_eq!(
            d.gate,
            Gate::Time {
                until_ms: 2000,
                interruptible: false,
                barrier: Barrier::Wait,
            }
        );
        assert!(d.advance().is_empty());
        assert!(d.tick(1000).is_empty());
        assert_eq!(d.now_ms, 1000);
        assert_eq!(d.state.psc[0].started_ms, 0);
        assert_eq!(d.state.music.fade_duration_ms, 2000);
        assert_eq!(d.state.music.gain(d.now_ms), 0.5);
        assert_eq!(
            d.tick(1000),
            vec![Cue::Voice("000".into()), Cue::Message("b".into())]
        );
        assert_eq!(d.now_ms, 2000);
        assert_eq!(d.state.music.gain(d.now_ms), 0.);
    }

    #[test]
    fn visual_preferences_preserve_active_effects_and_saved_progress_across_setting_changes() {
        let mut d = visual_sample();
        d.set_visual_preferences(1, false, false);
        d.reset();
        d.tick(300);
        d.advance();
        d.tick(250);
        let saved = d.snapshot();
        assert_eq!(saved.state.transition.as_ref().unwrap().duration_ms, 500);
        d.set_visual_preferences(2, true, true);
        assert_eq!(d.snapshot(), saved); // Changing the setting does not rewrite active effects.
        let encoded = serde_json::to_string(&saved).unwrap();
        assert!(!encoded.contains("visual_speed") && !encoded.contains("no_windows"));
        d.seek("c").unwrap();
        assert_eq!(d.now_ms, 0); // seek retains the current instant preferences.
        d.restore(serde_json::from_str(&encoded).unwrap(), "a")
            .unwrap();
        assert_eq!(d.snapshot(), saved); // Restore old actual timing with different global settings.
        if let Gate::Time { until_ms, .. } = d.gate {
            d.tick(until_ms - d.now_ms);
        }
        assert_eq!(d.state.message.as_deref(), Some("b"));
        assert_eq!(d.state.window.duration_ms, 0);
        d.advance();
        assert_eq!(d.state.message.as_deref(), Some("c"));
        assert_eq!(d.state.transition.as_ref().unwrap().duration_ms, 0);
        d.reset();
        assert_eq!(d.state.window.duration_ms, 0);

        // Saves authored before visual preferences still validate and restore.
        let mut original = visual_sample();
        original.reset();
        original.advance();
        original.tick(100);
        d.restore(original.snapshot(), "a").unwrap();
        assert_eq!(d.snapshot(), original.snapshot());
    }
    #[test]
    fn fade_and_wait_share_one_clock_and_only_key_wait_can_be_skipped() {
        let mut d = sample();
        d.reset();
        d.advance();
        assert!(d.advance().is_empty());
        d.tick(1250);
        assert!((d.state.music.gain(d.now_ms) - 0.5).abs() < 0.001);
        d.tick(1250);
        assert_eq!(d.now_ms, 2500);
        assert_eq!(d.state.music.gain(d.now_ms), 0.);
        assert!(!d.is_message());
        d.advance();
        assert_eq!(d.now_ms, 2500);
        assert_eq!(d.state.message.as_deref(), Some("b"));
    }

    #[test]
    fn repeated_active_bgm_keeps_progress_and_does_not_emit_restart() {
        let mut d = Director::parse(
            r#"{"steps":[
            {"kind":"music","resource":"BGM10B"},
            {"kind":"message","node_id":"a"},
            {"kind":"music","resource":"BGM10B"},
            {"kind":"message","node_id":"b"},
            {"kind":"music_fade","duration_ms":1000},
            {"kind":"wait","duration_ms":1500},
            {"kind":"music","resource":"BGM10B"},
            {"kind":"message","node_id":"c"}]}"#,
        )
        .unwrap();
        d.reset();
        d.tick(2000);
        let music = d.state.music.clone();
        let cues = d.advance();
        assert!(!cues.iter().any(|c| matches!(c, Cue::Music(_))));
        assert_eq!(d.state.music, music);
        d.advance();
        let cues = d.tick(1500);
        assert!(cues.iter().any(|c| matches!(c, Cue::Music(_))));
        assert_eq!(d.state.music.started_ms, 3500);
        assert_eq!(d.state.music.gain(d.now_ms), 1.);
    }
    #[test]
    fn save_mid_wait_round_trips_exact_time_and_rejects_corruption_atomically() {
        let mut d = sample();
        d.reset();
        d.advance();
        d.tick(901);
        let saved = d.snapshot();
        d.seek("b").unwrap();
        d.restore(saved.clone(), "a").unwrap();
        assert_eq!(saved, d.snapshot());
        d.tick(1599);
        assert_eq!(d.now_ms, 2500);
        assert!(!d.is_message());
        let before = d.snapshot();
        let mut invalid = saved;
        invalid.cursor = usize::MAX;
        assert!(d.restore(invalid, "a").is_err());
        assert_eq!(before, d.snapshot());
    }
    #[test]
    fn imported_gan_keeps_discrete_timing_opacity_and_last_frame() {
        let bank = AnimationBank::embedded().unwrap();
        let blank = bank.sample("SPSCNM00", 0, 2799).unwrap();
        assert_eq!(blank.pattern, -1);
        assert_eq!(bank.sample("spscnm00", 0, 2800).unwrap().tr_byte, 0);
        let end = bank.sample("spsckey00", 0, 999999).unwrap();
        assert_eq!((end.y, end.tr_byte), (480, 255));
        assert_eq!(end.z, 0);
        assert_eq!(bank.animations["spsckey00"].sets[0].duration_ms, 7680);
    }

    #[test]
    fn original_score_runs_all_messages_once_with_real_barriers_and_parallel_layers() {
        let story =
            crate::story::Engine::parse(include_str!("../assets/story/prologue.json")).unwrap();
        let ids: Vec<_> = story.story.nodes.iter().map(|n| n.id.clone()).collect();
        let mut d = Director::parse(include_str!("../assets/direction/prologue.json")).unwrap();
        d.validate_nodes(&ids).unwrap();
        d.reset();
        assert!(!d.is_message());
        d.tick(1999);
        assert!(!d.is_message());
        d.tick(1);
        assert_eq!(d.state.resource, "SIRO");
        let mut visited = Vec::new();
        let mut voices = 0;
        for _ in 0..1000 {
            let cues = match d.gate {
                Gate::Message => {
                    visited.push(d.state.message.clone().unwrap());
                    d.advance()
                }
                Gate::Time { until_ms, .. } => d.tick(until_ms - d.now_ms),
                Gate::Finished => break,
                Gate::Ready => d.tick(0),
                Gate::Choice => panic!("No choices in reviewed prologue fixture"),
            };
            voices += cues.iter().filter(|c| matches!(c, Cue::Voice(_))).count();
        }
        assert_eq!(visited, ids);
        assert_eq!(voices, 13);
        assert_eq!(d.gate, Gate::Finished);
        d.seek("hill.sigh").unwrap();
        assert!(d.state.psc.iter().any(|p| p.index == 6));
        let before = d.snapshot();
        d.tick(128);
        assert_ne!(before, d.snapshot());
        d.restore(before.clone(), "hill.sigh").unwrap();
        assert_eq!(before, d.snapshot());
    }

    struct ReviewWalk {
        covered: std::collections::HashSet<String>,
        restored: usize,
        dated: usize,
    }

    fn current_review_walk() -> &'static ReviewWalk {
        use std::collections::{BTreeMap, BTreeSet, HashSet};
        static RESULT: std::sync::OnceLock<ReviewWalk> = std::sync::OnceLock::new();
        RESULT.get_or_init(|| {
            let base = Director::embedded().unwrap();
            let mut paths = BTreeMap::new();
            for (id, route) in &base.score.review_routes {
                let flags: BTreeMap<_,_> = route.initial_flags.iter().map(|(k,v)|(k.clone(),*v)).collect();
                paths.entry((route.start_cursor,flags,route.choices.clone())).or_insert_with(BTreeSet::new)
                    .insert((id.clone(), None));
            }
            for (key, route) in &base.score.dated_review_routes {
                let (day,id) = key.split_once(':').unwrap();
                let flags: BTreeMap<_,_> = route.initial_flags.iter().map(|(k,v)|(k.clone(),*v)).collect();
                paths.entry((route.start_cursor,flags,route.choices.clone())).or_insert_with(BTreeSet::new)
                    .insert((id.to_owned(), Some(day.parse::<i32>().unwrap())));
            }
            let mut covered = HashSet::new();
            let mut restored = 0;
            let mut dated = 0;
            let mut restore = base.clone();
            for ((start_cursor,flags, inputs), mut needed) in paths {
                let mut director = base.clone();
                director.state.flags = flags.into_iter().collect();
                director.cursor = start_cursor;
                let mut choices = inputs.into_iter();
                let mut cues = director.pump();
                for _ in 0..90000 {
                    for cue in cues {
                        if let Cue::Message(id) = cue {
                            needed.remove(&(id.clone(),None));
                            if let Some(snapshot) = director.take_message_snapshot(&id) {
                                let matching = needed.iter().find(|(node,day)| node==&id && day.is_some_and(|day|snapshot.state.date.starts_with(&date_label(day)))).cloned();
                                if let Some(key) = matching {needed.remove(&key);dated += 1;}
                                if covered.insert(id.clone()) {
                                    restore.restore(snapshot.clone(),&id).unwrap();
                                    assert_eq!(restore.snapshot(),snapshot,"{id}");
                                    restored += 1;
                                }
                            }
                        }
                    }
                    cues = match director.gate {
                        Gate::Finished => break,
                        Gate::Message => director.advance(),
                        Gate::Time {until_ms,..} => director.tick(until_ms.saturating_sub(director.now_ms)),
                        Gate::Ready => director.pump(),
                        Gate::Choice => {
                            let selected = choices.next();
                            if selected.is_none() && needed.is_empty() {break;}
                            let options = director.choice_options();
                            let fallback = options.iter().position(|o|o.text_id==Some(4013310))
                                .or_else(||options.iter().position(|o|o.level_variable.as_ref().is_some_and(|v|director.state.flags.get(v).copied().unwrap_or(0)<2)))
                                .unwrap_or_else(||usize::from(options[0].text=="重来"));
                            director.choose(selected.unwrap_or(fallback)).unwrap()
                        }
                    };
                }
                assert!(needed.is_empty(),"Unreached review entries {needed:?}");
            }
            for terminal in &base.score.terminal_messages {
                let mut director = base.clone();
                director.seek(terminal).unwrap();
                for _ in 0..4000 {
                    match director.gate {
                        Gate::Finished => break,
                        Gate::Message => {director.advance();}
                        Gate::Time {until_ms,..} => {director.tick(until_ms.saturating_sub(director.now_ms));}
                        Gate::Ready => {director.pump();}
                        Gate::Choice => panic!("Ending unexpectedly requires choices: {terminal}"),
                    }
                }
                assert_eq!(director.gate,Gate::Finished,"{terminal}");
                assert_eq!(director.state.message.as_deref(),Some(terminal.as_str()));
            }
            ReviewWalk {covered,restored,dated}
        })
    }

    #[test]
    fn chapter_control_flow_covers_all_exported_paths() {
        let story = crate::story::Engine::parse(include_str!("../assets/story/opening.json")).unwrap();
        let ids = story.story.nodes.iter().map(|n|n.id.clone()).collect();
        assert_eq!(current_review_walk().covered,ids);
    }

    #[test]
    fn shared_library_event_returns_to_each_caller_after_save_restore() {
        for (entry, destination) in [
            ("chapter2.04830", "chapter2.04890"),
            ("chapter2.06340", "chapter2.06400"),
        ] {
            for meal in [0, 1] {
                let mut d = Director::embedded().unwrap();
                d.seek(entry).unwrap();
                d.advance();
                d.choose(0).unwrap();
                let mut restored = false;
                for _ in 0..1500 {
                    if d.state.message.as_deref() == Some(destination) {
                        break;
                    }
                    match d.gate {
                        Gate::Message => {
                            if d.state
                                .message
                                .as_deref()
                                .is_some_and(|id| id.starts_with("chapter2.kotomi"))
                                && !restored
                            {
                                assert_eq!(d.state.return_stack.len(), 1);
                                let saved = d.snapshot();
                                let node = d.state.message.clone().unwrap();
                                let mut other = Director::embedded().unwrap();
                                other.restore(saved.clone(), &node).unwrap();
                                assert_eq!(saved, other.snapshot());
                                d = other;
                                restored = true;
                            }
                            d.advance();
                        }
                        Gate::Choice => {
                            d.choose(meal).unwrap();
                        }
                        Gate::Time { until_ms, .. } => {
                            d.tick(until_ms - d.now_ms);
                        }
                        Gate::Ready => {
                            d.pump();
                        }
                        Gate::Finished => panic!("Library event failed to return"),
                    }
                }
                assert!(restored);
                assert_eq!(d.state.message.as_deref(), Some(destination));
                assert!(d.state.return_stack.is_empty());
                assert_eq!(
                    d.state.flags.get("@１５日または１６日ことみに会った"),
                    Some(&1)
                );
                assert_eq!(
                    d.state
                        .flags
                        .get("@ことみ感情度フラグ")
                        .copied()
                        .unwrap_or(0),
                    i32::from(meal == 0)
                );
            }
        }
    }

    #[test]
    fn delayed_portrait_survives_restore_and_click_completes_it() {
        let mut d = Director::embedded().unwrap();
        d.seek("chapter2.04410").unwrap();
        let change = d.state.portrait_change.clone().unwrap();
        assert_eq!(change.started_ms - d.now_ms, 1028);
        let before = d.state.portraits.clone();
        d.tick(1100);
        let saved = d.snapshot();
        let mut other = Director::embedded().unwrap();
        other.restore(saved.clone(), "chapter2.04410").unwrap();
        assert_eq!(saved, other.snapshot());
        assert_eq!(other.state.portraits, before);
        other.tick(228);
        assert_eq!(other.state.portraits, ["CGSH23"]);
        d.advance();
        assert!(d.state.portrait_change.is_none());
        assert_eq!(d.state.portraits, ["CGSH23"]);
    }

    #[test]
    fn old_finished_prefix_continues_into_april15_without_losing_flags() {
        let mut old = Director::parse(&test_fixture("opening-april15-prefix-v5.json")).unwrap();
        let last = old
            .score
            .steps
            .iter()
            .rev()
            .find_map(|s| {
                if let Step::Message { node_id, .. } = s {
                    Some(node_id.clone())
                } else {
                    None
                }
            })
            .unwrap();
        old.seek(&last).unwrap();
        old.advance();
        assert_eq!(old.gate, Gate::Finished);
        let flags = old.state.flags.clone();
        let mut new = Director::embedded().unwrap();
        new.restore(old.snapshot(), &last).unwrap();
        assert_eq!(new.state.flags, flags);
        assert_eq!(new.gate, Gate::Ready);
        for _ in 0..10 {
            if new.is_message() {
                break;
            }
            new.tick(3000);
        }
        assert_eq!(new.state.message.as_deref(), Some("chapter2.03640"));
    }

    #[test]
    fn every_review_route_reconstructs_and_snapshot_restores_complete_stage() {
        let base = Director::embedded().unwrap();
        let mut d = base.clone();
        let ids: Vec<_> = d.score.review_routes.keys().cloned().collect();
        let unique: std::collections::HashSet<_> = base.score.steps.iter().filter_map(|step|match step {
            Step::Message {node_id,..} => Some(node_id), _ => None
        }).collect();
        assert_eq!(ids.len(),unique.len());
        assert_eq!(current_review_walk().restored,ids.len());
        assert_eq!(current_review_walk().dated,base.score.dated_review_routes.len());
        d.seek("chapter1.02520").unwrap();
        d.advance();
        assert_eq!(d.gate, Gate::Choice);
        let choice = d.snapshot();
        d.choose(1).unwrap();
        assert_eq!(d.state.message.as_deref(), Some("chapter1.02610"));
        assert_eq!(d.state.flags["@ラップ回数（ローカル）"], 1);
        d.restore(choice, "chapter1.02520").unwrap();
        d.choose(0).unwrap();
        assert_eq!(d.state.message.as_deref(), Some("chapter1.02900"));
    }

    #[test]
    fn calendars_run_original_phases_and_survive_save_restore_and_exit_wipes() {
        for (id, node, tail) in [
            ("0414", "chapter1.00700", 4000),
            ("0415", "chapter2.03030", 2000),
        ] {
            let mut d = Director::embedded().unwrap();
            d.seek_calendar(id).unwrap();
            let start = d.now_ms;
            assert_eq!(
                d.state
                    .calendar
                    .as_ref()
                    .unwrap()
                    .background_opacity(d.now_ms),
                0.
            );
            d.tick(1000);
            assert_eq!(d.state.calendar.as_ref().unwrap().parts_started_ms, None);
            d.tick(500);
            assert!(
                (d.state
                    .calendar
                    .as_ref()
                    .unwrap()
                    .background_opacity(d.now_ms)
                    - 127. / 255.)
                    .abs()
                    < 0.001
            );
            d.tick(500);
            let c = d.state.calendar.as_ref().unwrap();
            assert_eq!(c.date_offset(d.now_ms), -50.);
            assert_eq!(c.illustration_opacity(d.now_ms), 0.);
            d.tick(500);
            let saved = d.snapshot();
            let previous = d.state.message.clone().unwrap();
            assert_eq!(
                d.state.calendar.as_ref().unwrap().date_offset(d.now_ms),
                -12.
            );
            d.tick(500);
            assert_eq!(
                d.state
                    .calendar
                    .as_ref()
                    .unwrap()
                    .illustration_opacity(d.now_ms),
                1.
            );
            d.restore(saved.clone(), &previous).unwrap();
            assert_eq!(d.snapshot(), saved);
            d.tick(2300);
            assert_eq!(d.now_ms - start, 4800);
            assert!(d.state.calendar.is_none());
            assert_eq!(
                d.state
                    .transition
                    .as_ref()
                    .unwrap()
                    .from_calendar
                    .as_ref()
                    .unwrap()
                    .id,
                id
            );
            let exiting = d.snapshot();
            d.tick(tail);
            assert_eq!(d.state.message.as_deref(), Some(node));
            d.restore(exiting, &previous).unwrap();
            d.tick(tail);
            assert_eq!(d.state.message.as_deref(), Some(node));
        }
    }

    #[test]
    fn pre_calendar_revision_saves_preserve_all_positions_flags_and_live_choices() {
        let mut old = Director::parse(&test_fixture("opening-v5.json")).unwrap();
        let mut new = Director::embedded().unwrap();
        let ids: Vec<_> = old.score.review_routes.keys().cloned().collect();
        for id in ids {
            old.seek(&id).unwrap();
            let before = old.snapshot();
            new.restore(before.clone(), &id).unwrap();
            assert_eq!(new.state, before.state);
            assert_eq!(new.gate, before.gate);
            assert_eq!(new.now_ms, before.now_ms);
            assert_ne!(new.fingerprint, before.fingerprint);
        }
        old.seek("chapter1.02520").unwrap();
        old.advance();
        new.restore(old.snapshot(), "chapter1.02520").unwrap();
        new.choose(1).unwrap();
        assert_eq!(new.state.message.as_deref(), Some("chapter1.02610"));
    }

    #[test]
    fn date_badge_follows_original_flag_and_background_across_save_restore() {
        let mut d = Director::embedded().unwrap();
        for (node, visible) in [
            ("prologue.1000160", false),
            ("hill.girl", false),
            ("chapter1.00700", true),
            ("chapter1.00990", false), // Original black background.
            ("chapter1.01080", true),
            ("chapter1.01830", true),
            ("chapter1.02210", false), // Date flag turned off after midnight.
            ("chapter2.03030", true),
        ] {
            d.seek(node).unwrap();
            assert_eq!(d.state.date_visible(), visible, "{node}");
            let saved = d.snapshot();
            d.seek("chapter1.00700").unwrap();
            d.restore(saved, node).unwrap();
            assert_eq!(d.state.date_visible(), visible, "restored {node}");
        }
    }

    #[test]
    fn calendar_revision_saves_preserve_positions_and_date_flag() {
        let mut old = Director::parse(&test_fixture("opening-calendar-v5.json")).unwrap();
        let mut new = Director::embedded().unwrap();
        for id in old.score.review_routes.keys().cloned().collect::<Vec<_>>() {
            old.seek(&id).unwrap();
            let before = old.snapshot();
            new.restore(before.clone(), &id).unwrap();
            assert_eq!(new.state, before.state);
            assert_eq!(new.gate, before.gate);
        }
    }
}

#[cfg(test)]
mod tests_april;
#[cfg(test)]
mod tests_may;
#[cfg(test)]
mod tests_may03;

#[cfg(test)]
mod tests_may04_06;
#[cfg(test)]
mod tests_may07;
#[cfg(test)]
mod tests_may08;
#[cfg(test)]
mod tests_may09;

#[cfg(test)]
fn test_fixture(name: &str) -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets/direction")
            .join(name),
    )
    .expect("historical direction fixture")
}

#[cfg(test)]
mod tests_may10;

#[cfg(test)]
mod tests_may11;

#[cfg(test)]
mod tests_may12;

#[cfg(test)]
mod tests_may13;

#[cfg(test)]
mod tests_may14;

#[cfg(test)]
mod tests_may15;

#[cfg(test)]
mod tests_may16;

#[cfg(test)]
mod tests_may17;

#[cfg(test)]
mod tests_may18;

#[cfg(test)]
mod tests_school_routes;

#[cfg(test)]
fn test_story_fixture(name: &str) -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets/story").join(name),
    ).expect("historical story fixture")
}

#[cfg(test)]
mod tests_after01;

#[cfg(test)]
mod tests_after02;

#[cfg(test)]
mod tests_after03;

#[cfg(test)]
mod tests_after04;

#[cfg(test)]
mod tests_after05;

#[cfg(test)]
mod tests_after06;

#[cfg(test)]
mod tests_after07;

#[cfg(test)]
mod tests_after08;

#[cfg(test)]
mod tests_after09;

#[cfg(test)]
mod tests_after10;

#[cfg(test)]
mod tests_after11;

#[cfg(test)]
mod tests_after12;

#[cfg(test)]
mod tests_after13;

#[cfg(test)]
mod tests_after14;

#[cfg(test)]
mod tests_after15;

#[cfg(test)]
mod tests_after16;

#[cfg(test)]
mod tests_after17;

#[cfg(test)]
mod tests_after18;

#[cfg(test)]
mod tests_after19;

#[cfg(test)]
mod tests_after20;

#[cfg(test)]
mod tests_after21;

#[cfg(test)]
mod tests_after22;

#[cfg(test)]
mod tests_after23;

#[cfg(test)]
mod tests_after24;

#[cfg(test)]
mod tests_after25;

#[cfg(test)]
mod tests_after26;

#[cfg(test)]
mod tests_after27;

#[cfg(test)]
mod tests_after28;

#[cfg(test)]
mod tests_after29;

#[cfg(test)]
mod tests_after30;

#[cfg(test)]
mod tests_after31;

#[cfg(test)]
mod tests_after32;

#[cfg(test)]
mod tests_after33;

#[cfg(test)]
mod tests_after34;

#[cfg(test)]
mod tests_after35;

#[cfg(test)]
mod tests_after36;

#[cfg(test)]
mod tests_after37;

#[cfg(test)]
mod tests_after38;

#[cfg(test)]
mod tests_after39;

#[cfg(test)]
mod tests_after40;

#[cfg(test)]
mod tests_after41;

#[cfg(test)]
mod tests_after42;

#[cfg(test)]
mod tests_after43;

#[cfg(test)]
mod tests_after44;

#[cfg(test)]
mod tests_after45;

#[cfg(test)]
mod tests_after46;

#[cfg(test)]
mod tests_after47;

#[cfg(test)]
mod tests_after48;

#[cfg(test)]
mod tests_after49;

#[cfg(test)]
mod tests_after50;

#[cfg(test)]
mod tests_after51;

#[cfg(test)]
mod tests_after52;

#[cfg(test)]
mod tests_after53;

#[cfg(test)]
mod tests_after54;

#[cfg(test)]
mod tests_after55;

#[cfg(test)]
mod tests_after56;

#[cfg(test)]
mod tests_after57;

#[cfg(test)]
mod tests_after58;

#[cfg(test)]
mod tests_after59;

#[cfg(test)]
mod tests_after60;

#[cfg(test)]
mod tests_after61;

#[cfg(test)]
mod tests_after62;

#[cfg(test)]
mod tests_after63;

#[cfg(test)]
mod tests_after64;

#[cfg(test)]
mod tests_after65;

#[cfg(test)]
mod tests_after66;

#[cfg(test)]
mod tests_after67;

#[cfg(test)]
mod tests_after68;

#[cfg(test)]
mod tests_after69;

#[cfg(test)]
mod tests_after70;

#[cfg(test)]
mod tests_after71;

#[cfg(test)]
mod tests_after72;

#[cfg(test)]
mod tests_after73;

#[cfg(test)]
mod tests_after74;

#[cfg(test)]
mod tests_after75;

#[cfg(test)]
mod tests_after76;

#[cfg(test)]
mod tests_after77;

#[cfg(test)]
mod tests_after78;

#[cfg(test)]
mod tests_after79;

#[cfg(test)]
mod tests_after80;

#[cfg(test)]
mod tests_after81;

#[cfg(test)]
mod tests_after82;

#[cfg(test)]
mod tests_after83;

#[cfg(test)]
mod tests_after84;

#[cfg(test)]
mod tests_after85;

#[cfg(test)]
mod tests_after86;

#[cfg(test)]
mod tests_after87;

#[cfg(test)]
mod tests_after88;

#[cfg(test)]
mod tests_after89;

#[cfg(test)]
mod tests_after90;

#[cfg(test)]
mod tests_school_ending_completion;
