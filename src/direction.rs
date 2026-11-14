//! Deterministic execution of the bounded, source-derived chapter score.
//! Rendering and audio consume this clock; waits never sleep the UI thread.
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc};

const SCENE_RESOURCES: &[&str] = &[
    "SIRO", "KURO", "BG300", "BG031", "BG033", "FGNG01A", "FGNG01B", "FGNG01C", "FGNG01D",
    "FGNG01E", "BG011",
];
const MUSIC_RESOURCES: &[&str] = &[
    "BGM26A", "BGM01", "BGM02A", "BGM08A", "BGM08C", "BGM10", "BGM10B", "BGM14",
];
fn valid_resource(resource: &str) -> bool {
    SCENE_RESOURCES.contains(&resource.to_ascii_uppercase().as_str())
        || crate::assets::art(resource).is_some()
}
fn valid_portrait(resource: &str) -> bool {
    crate::assets::art(resource).is_some() || ["FGMS32", "FGMS33", "FGMS34"].contains(&resource)
}

#[derive(Clone, Debug, Deserialize)]
pub struct Value {
    variable: Option<String>,
    literal: Option<i32>,
}
impl Value {
    fn get(&self, flags: &HashMap<String, i32>) -> i32 {
        self.variable
            .as_ref()
            .map_or(self.literal.unwrap_or(0), |v| *flags.get(v).unwrap_or(&0))
    }
}
#[derive(Clone, Debug, Deserialize)]
pub struct ChoiceOption {
    pub text: String,
}
#[derive(Clone, Debug, Deserialize)]
struct ReviewRoute {
    initial_flags: HashMap<String, i32>,
    choices: Vec<usize>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Step {
    Message {
        node_id: String,
    },
    Scene {
        resource: String,
        #[serde(default)]
        portraits: Vec<String>,
        duration_ms: u64,
        #[serde(default)]
        interruptible: bool,
        #[serde(default)]
        close_window: bool,
    },
    Music {
        resource: String,
        #[serde(default)]
        fade_ms: u64,
    },
    MusicFade {
        duration_ms: u64,
    },
    Voice {
        clip_id: String,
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
    Call {},
    Return {},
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
    },
}

#[derive(Debug, Deserialize)]
struct Score {
    steps: Vec<Step>,
    #[serde(default)]
    psc_definitions: Vec<PscDefinition>,
    #[serde(default)]
    review_routes: HashMap<String, ReviewRoute>,
    #[serde(default)]
    compatible_revisions: Vec<CompatibleRevision>,
}
#[derive(Debug, Deserialize)]
struct CompatibleRevision {
    fingerprint: String,
    cursors: Vec<usize>,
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MusicState {
    pub resource: Option<String>,
    pub started_ms: u64,
    pub fade_started_ms: u64,
    pub fade_duration_ms: u64,
    pub fade_from: f32,
    pub fade_to: f32,
}
impl Default for MusicState {
    fn default() -> Self {
        Self {
            resource: None,
            started_ms: 0,
            fade_started_ms: 0,
            fade_duration_ms: 0,
            fade_from: 0.,
            fade_to: 0.,
        }
    }
}
impl MusicState {
    pub fn gain(&self, now: u64) -> f32 {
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
    pub resource: String,
    #[serde(default)]
    pub portraits: Vec<String>,
    #[serde(default)]
    pub flags: HashMap<String, i32>,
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
            resource: "KURO".into(),
            portraits: Vec::new(),
            flags: HashMap::new(),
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
        match self.pattern {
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
    Voice(String),
    End,
}

#[derive(Clone)]
pub struct Director {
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
        let score: Score = serde_json::from_str(json).context("演出时间轴格式无效")?;
        ensure!(!score.steps.is_empty(), "演出时间轴为空");
        for step in &score.steps {
            if let Step::Unsupported { classification } = step {
                ensure!(
                    classification == "nonvisual_metadata",
                    "仍有未解析的视觉指令：{classification}"
                );
            }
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
                Step::Choice { options, .. } => {
                    ensure!((2..=6).contains(&options.len()), "选择项数量无效")
                }
                Step::Shake { pattern } => {
                    ensure!([0, 1, 4, 13].contains(pattern), "震动模式未绑定")
                }
                Step::CalendarPhase { phase } => ensure!(
                    ["background", "parts"].contains(&phase.as_str()),
                    "日期演出阶段无效"
                ),
                _ => {}
            }
        }
        let hash = json.bytes().fold(0xcbf29ce484222325_u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x100000001b3)
        });
        Ok(Self {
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
        let messages: Vec<_> = self
            .score
            .steps
            .iter()
            .filter_map(|s| match s {
                Step::Message { node_id } => Some(node_id),
                _ => None,
            })
            .collect();
        ensure!(
            messages.len() == nodes.len() && messages.iter().zip(nodes).all(|(a, b)| *a == b),
            "演出时间轴与剧情节点顺序不一致"
        );
        for step in &self.score.steps {
            match step {
                Step::Music { resource, .. } => {
                    ensure!(MUSIC_RESOURCES.contains(&resource.as_str()), "未绑定的配乐")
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
                        ["0414", "0415"].contains(&id.as_str())
                            && crate::assets::art(illustration).is_some(),
                        "日期图片未绑定"
                    );
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub fn reset(&mut self) -> Vec<Cue> {
        self.cursor = 0;
        self.now_ms = 0;
        self.state = State::default();
        self.gate = Gate::Ready;
        self.pump()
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
                Step::Message { node_id } => {
                    self.show_window(true);
                    self.state.message = Some(node_id.clone());
                    self.state.message_started_ms = self.now_ms;
                    self.gate = Gate::Message;
                    cues.push(Cue::Message(node_id));
                }
                Step::Scene {
                    resource,
                    portraits,
                    duration_ms,
                    interruptible,
                    close_window,
                } => {
                    let duration_ms = self.visual_duration(duration_ms, self.no_transitions);
                    let close_ms = if close_window && self.state.window.shown {
                        self.show_window(false);
                        self.state.window.duration_ms
                    } else {
                        0
                    };
                    let transition = Transition {
                        from: self.state.resource.clone(),
                        to: resource.clone(),
                        started_ms: self.now_ms + close_ms,
                        duration_ms,
                        from_portraits: self.state.portraits.clone(),
                        to_portraits: portraits.clone(),
                        from_calendar: self.state.calendar.take(),
                    };
                    self.state.resource = resource;
                    self.state.portraits = portraits;
                    self.state.transition = Some(transition);
                    self.wait(duration_ms + close_ms, interruptible, Barrier::Transition);
                }
                Step::Music { resource, fade_ms } => {
                    // Original-engine H probe: playing the same active BGM
                    // leaves get_play_pos unchanged. A stop/fade is separate.
                    if self.state.music.resource.as_ref() == Some(&resource)
                        && self.state.music.fade_to == 1.
                    {
                        continue;
                    }
                    self.state.music = MusicState {
                        resource: Some(resource.clone()),
                        started_ms: self.now_ms,
                        fade_started_ms: self.now_ms,
                        fade_duration_ms: fade_ms,
                        fade_from: if fade_ms == 0 { 1. } else { 0. },
                        fade_to: 1.,
                    };
                    cues.push(Cue::Music(resource));
                }
                Step::MusicFade { duration_ms } => {
                    let gain = self.state.music.gain(self.now_ms);
                    self.state.music.fade_from = gain;
                    self.state.music.fade_to = 0.;
                    self.state.music.fade_started_ms = self.now_ms;
                    self.state.music.fade_duration_ms = duration_ms;
                    // Asynchronous, matching bgm.stop(time). A following wait owns blocking.
                }
                Step::Voice { clip_id } => cues.push(Cue::Voice(clip_id)),
                Step::CalendarStart {
                    id,
                    label,
                    illustration,
                    date_resource,
                } => {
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
                Step::Call {} | Step::Return {} | Step::Unsupported { .. } => {}
            }
        }
        if self.cursor == self.score.steps.len() && self.gate == Gate::Ready {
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
        cues
    }

    pub fn advance(&mut self) -> Vec<Cue> {
        match self.gate {
            Gate::Message => {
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

    /// Number of consumed events; identifies the source event owning the gate.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Rebuild a shot's canonical entry by replaying preceding effects without audio side effects.
    pub fn seek(&mut self, id: &str) -> Result<()> {
        self.seek_entry(id, None)
    }

    pub fn seek_calendar(&mut self, id: &str) -> Result<()> {
        let node = match id {
            "0414" => "chapter1.00700",
            "0415" => "chapter2.03030",
            _ => bail!("未知日期过场"),
        };
        ensure!(
            self.score
                .steps
                .iter()
                .any(|s| matches!(s,Step::CalendarStart{id:date,..} if date==id)),
            "缺少日期过场"
        );
        self.seek_entry(node, Some(id))
    }

    fn seek_entry(&mut self, id: &str, calendar: Option<&str>) -> Result<()> {
        ensure!(
            self.score
                .steps
                .iter()
                .any(|s| matches!(s, Step::Message { node_id } if node_id == id)),
            "演出时间轴中没有该台词：{id}"
        );
        let route = self.score.review_routes.get(id).cloned();
        self.cursor = 0;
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
                return Ok(());
            }
            if calendar.is_none() && self.is_message() && self.state.message.as_deref() == Some(id)
            {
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
            saved.cursor = *revision
                .cursors
                .get(saved.cursor)
                .context("旧存档演出位置超出范围")?;
            saved.fingerprint = self.fingerprint.clone();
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

    pub fn validate_snapshot(&self, saved: &PlaybackSnapshot, node: &str) -> Result<()> {
        if let Some(c) = &saved.state.calendar {
            self.validate_calendar(c, saved.now_ms)?;
        }
        ensure!(
            valid_resource(&saved.state.resource)
                && saved.state.portraits.iter().all(|r| valid_portrait(r)),
            "存档中的场景资源无效"
        );
        if let Some(t) = &saved.state.transition {
            if let Some(c) = &t.from_calendar {
                self.validate_calendar(c, saved.now_ms)?;
            }
            ensure!(
                valid_resource(&t.from)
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
                .is_none_or(|r| MUSIC_RESOURCES.contains(&r.as_str())),
            "存档中的配乐资源无效"
        );
        if let Gate::Time { until_ms, .. } = saved.gate {
            ensure!(
                until_ms >= saved.now_ms && until_ms - saved.now_ms <= 10000,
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
            Step::Message { node_id } => Some(node_id.as_str()),
            _ => None,
        });
        ensure!(
            saved.state.message.as_deref() == Some(node)
                || (saved.state.message.is_none()
                    && initial_node == Some(node)
                    && self.score.steps[..saved.cursor]
                        .iter()
                        .all(|s| !matches!(s, Step::Message { .. }))),
            "演出位置和剧情位置不一致"
        );
        if saved.gate == Gate::Message {
            ensure!(
                matches!(&self.score.steps[saved.cursor-1], Step::Message { node_id } if node_id == node),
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
            saved.state.flags.len() <= 128
                && saved
                    .state
                    .flags
                    .iter()
                    .all(|(k, v)| k.len() <= 256 && v.unsigned_abs() <= 1000000),
            "剧情变量无效"
        );
        ensure!(
            saved
                .state
                .shake
                .as_ref()
                .is_none_or(|s| [1, 4, 13].contains(&s.pattern) && s.started_ms <= saved.now_ms),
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
            saved.state.music.fade_from.is_finite()
                && (0. ..=1.).contains(&saved.state.music.fade_from),
            "音乐包络无效"
        );
        Ok(())
    }

    pub fn restore(&mut self, saved: PlaybackSnapshot, node: &str) -> Result<()> {
        let saved = self.upgrade_snapshot(saved)?;
        self.validate_snapshot(&saved, node)?;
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

    #[test]
    fn chapter_control_flow_covers_all_477_lines_across_original_flag_and_choice_paths() {
        use std::collections::HashSet;
        let mut d = Director::embedded().unwrap();
        let story =
            crate::story::Engine::parse(include_str!("../assets/story/opening.json")).unwrap();
        let ids: Vec<_> = story.story.nodes.iter().map(|n| n.id.clone()).collect();
        d.validate_nodes(&ids).unwrap();
        let mut seen = HashSet::new();
        for rap in 0..8 {
            for mask in 0..8 {
                d.cursor = 0;
                d.now_ms = 0;
                d.state = State::default();
                d.gate = Gate::Ready;
                d.state.flags.insert("@ラップ回数".into(), rap);
                d.pump();
                let mut choice = 0;
                for _ in 0..2000 {
                    match d.gate {
                        Gate::Message => {
                            seen.insert(d.state.message.clone().unwrap());
                            d.advance();
                        }
                        Gate::Time { until_ms, .. } => {
                            d.tick(until_ms - d.now_ms);
                        }
                        Gate::Choice => {
                            d.choose((mask >> choice) & 1).unwrap();
                            choice += 1;
                        }
                        Gate::Ready => {
                            d.pump();
                        }
                        Gate::Finished => break,
                    }
                }
                assert_eq!(d.gate, Gate::Finished);
                assert!(d.state.date.contains("4月15日"));
                assert_eq!(d.state.flags.get("@日付曜日"), Some(&2));
                assert_eq!(d.state.flags.get("@日付表示"), Some(&1));
                assert_eq!(
                    d.state.flags.get("@オリジナルラップを歌った"),
                    if mask & 1 == 0 { Some(&1) } else { None }
                );
            }
        }
        assert_eq!(seen, ids.into_iter().collect());
    }

    #[test]
    fn every_review_route_reconstructs_and_snapshot_restores_complete_stage() {
        let mut d = Director::embedded().unwrap();
        let ids: Vec<_> = d.score.review_routes.keys().cloned().collect();
        assert_eq!(ids.len(), 477);
        for id in ids {
            d.seek(&id).unwrap();
            assert_eq!(d.state.message.as_deref(), Some(id.as_str()));
            let saved = d.snapshot();
            let mut restored = Director::embedded().unwrap();
            restored.restore(saved.clone(), &id).unwrap();
            assert_eq!(restored.snapshot(), saved);
        }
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
        let mut old = Director::parse(include_str!("../assets/direction/opening-v5.json")).unwrap();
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
        let mut old =
            Director::parse(include_str!("../assets/direction/opening-calendar-v5.json")).unwrap();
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
