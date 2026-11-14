//! Deterministic execution of the bounded, source-derived opening score.
//! Rendering and audio consume this clock; waits never sleep the UI thread.
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Step {
    Message {
        node_id: String,
    },
    Scene {
        resource: String,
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
    Unsupported {
        classification: String,
    },
}

#[derive(Debug, Deserialize)]
struct Score {
    steps: Vec<Step>,
    #[serde(default)]
    psc_definitions: Vec<PscDefinition>,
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
}

impl Transition {
    pub fn progress(&self, now: u64) -> f32 {
        fraction(now.saturating_sub(self.started_ms), self.duration_ms)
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
    fn show(&mut self, shown: bool, now: u64) {
        if self.shown != shown {
            self.from_opacity = self.opacity(now);
            self.was_shown = self.shown;
            self.shown = shown;
            self.changed_ms = now;
            self.duration_ms = self.animation_ms;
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
            transition: None,
            window: Window::default(),
            psc: Vec::new(),
            music: MusicState::default(),
            message: None,
            message_started_ms: 0,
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
                Step::Music { resource, .. } => ensure!(
                    ["BGM26A", "BGM01", "BGM02A"].contains(&resource.as_str()),
                    "未绑定的配乐"
                ),
                Step::Scene { resource, .. } => ensure!(
                    [
                        "SIRO", "KURO", "BG300", "BG031", "BG033", "FGNG01A", "FGNG01B", "FGNG01C",
                        "FGNG01D"
                    ]
                    .contains(&resource.to_ascii_uppercase().as_str()),
                    "未绑定的场景"
                ),
                Step::PscStart { index } => {
                    ensure!(self.psc_definition(*index).is_some(), "缺少并行动画定义")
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

    fn pump(&mut self) -> Vec<Cue> {
        let mut cues = Vec::new();
        while self.gate == Gate::Ready && self.cursor < self.score.steps.len() {
            let step = self.score.steps[self.cursor].clone();
            self.cursor += 1;
            match step {
                Step::Message { node_id } => {
                    self.state.window.show(true, self.now_ms);
                    self.state.message = Some(node_id.clone());
                    self.state.message_started_ms = self.now_ms;
                    self.gate = Gate::Message;
                    cues.push(Cue::Message(node_id));
                }
                Step::Scene {
                    resource,
                    duration_ms,
                    interruptible,
                    close_window,
                } => {
                    let close_ms = if close_window && self.state.window.shown {
                        self.state.window.show(false, self.now_ms);
                        self.state.window.duration_ms
                    } else {
                        0
                    };
                    let transition = Transition {
                        from: self.state.resource.clone(),
                        to: resource.clone(),
                        started_ms: self.now_ms + close_ms,
                        duration_ms,
                    };
                    self.state.resource = resource;
                    self.state.transition = Some(transition);
                    self.wait(duration_ms + close_ms, interruptible, Barrier::Transition);
                }
                Step::Music { resource, fade_ms } => {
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
                        window.show(show, self.now_ms);
                        let duration = if changed { window.duration_ms } else { 0 };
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

    /// Number of consumed events; identifies the source event owning the gate.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Rebuild a shot's canonical entry by replaying preceding effects without audio side effects.
    pub fn seek(&mut self, id: &str) -> Result<()> {
        ensure!(
            self.score
                .steps
                .iter()
                .any(|s| matches!(s, Step::Message { node_id } if node_id == id)),
            "演出时间轴中没有该台词：{id}"
        );
        self.reset();
        for _ in 0..=self.score.steps.len() * 2 {
            if self.is_message() && self.state.message.as_deref() == Some(id) {
                return Ok(());
            }
            match self.gate {
                Gate::Time { until_ms, .. } => {
                    self.tick(until_ms.saturating_sub(self.now_ms));
                }
                Gate::Message => {
                    self.advance();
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

    pub fn validate_snapshot(&self, saved: &PlaybackSnapshot, node: &str) -> Result<()> {
        let resources = [
            "SIRO", "KURO", "BG300", "BG031", "BG033", "FGNG01A", "FGNG01B", "FGNG01C", "FGNG01D",
        ];
        ensure!(
            resources.contains(&saved.state.resource.to_ascii_uppercase().as_str()),
            "存档中的场景资源无效"
        );
        if let Some(t) = &saved.state.transition {
            ensure!(
                resources.contains(&t.from.to_ascii_uppercase().as_str())
                    && resources.contains(&t.to.to_ascii_uppercase().as_str()),
                "存档中的转场资源无效"
            );
        }
        ensure!(
            saved
                .state
                .music
                .resource
                .as_ref()
                .is_none_or(|r| ["BGM26A", "BGM01", "BGM02A"].contains(&r.as_str())),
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
            crate::story::Engine::parse(include_str!("../assets/story/opening.json")).unwrap();
        let ids: Vec<_> = story.story.nodes.iter().map(|n| n.id.clone()).collect();
        let mut d = Director::embedded().unwrap();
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
}
