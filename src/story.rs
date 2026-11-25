use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Scene {
    #[default]
    Hill,
    Black,
    White,
    Snow,
    Road,
    Gate,
    Sky,
    NagisaA,
    NagisaB,
    NagisaC,
    NagisaD,
    NagisaE,
    Uphill,
    Chapter,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Music {
    Fantasy,
    #[default]
    Town,
    Nagisa,
}

impl Music {
    pub fn key(self) -> &'static str {
        match self {
            Self::Fantasy => "fantasy",
            Self::Town => "town",
            Self::Nagisa => "nagisa",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Credit {
    pub heading: String,
    pub names: String,
    #[serde(default)]
    pub right: bool,
}

pub const OPENING_SHOTS: [(&str, &str, &str); 10] = [
    ("snow", "白色世界", "prologue.1000160"),
    ("road", "上学的路", "hill.00040"),
    ("gate", "空荡的校门", "hill.00160"),
    ("sky", "仰望天空", "hill.sigh"),
    ("nagisa-a", "树下的女孩", "hill.girl"),
    ("nagisa-b", "轻轻点头", "hill.nod"),
    ("nagisa-c", "你喜欢这所学校吗", "hill.question"),
    ("nagisa-d", "惊讶的回眸", "hill.surprised"),
    ("nagisa-e", "风起时的渚", "hill.breeze"),
    ("uphill", "樱花坂道", "hill.uphill"),
];

#[derive(Debug, Clone, Deserialize)]
pub struct Story {
    pub id: String,
    pub title: String,
    pub start: String,
    pub preview: String,
    #[serde(default)]
    pub additional_starts: Vec<String>,
    pub nodes: Vec<Node>,
    #[serde(default)]
    pub node_aliases: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Node {
    pub id: String,
    pub source: Option<ScriptPosition>,
    #[serde(default)]
    pub speaker: String,
    pub text: String,
    #[serde(default)]
    pub japanese_text: String,
    #[serde(default)]
    pub japanese_speaker: String,
    #[serde(default)]
    pub scene: Scene,
    #[serde(default)]
    pub music: Music,
    pub credit: Option<Credit>,
    pub voice: Option<String>,
    pub next: Option<String>,
    #[serde(default)]
    pub choices: Vec<Choice>,
    #[serde(default)]
    pub background: String,
    #[serde(default)]
    pub portraits: Vec<String>,
    #[serde(default)]
    pub alternatives: Vec<String>,
    #[serde(default = "default_text_size")]
    pub text_size: f32,
}
#[derive(Debug, Clone, Deserialize)]
pub struct ScriptPosition {
    pub scene: String,
    pub line: u32,
}
fn default_text_size() -> f32 {
    27.
}
impl Node {
    pub fn japanese(&self) -> &str {
        if self.japanese_text.is_empty() {
            &self.text
        } else {
            &self.japanese_text
        }
    }
    pub fn speaker_japanese(&self) -> &str {
        if self.japanese_speaker.is_empty() {
            &self.speaker
        } else {
            &self.japanese_speaker
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Choice {
    pub text: String,
    pub target: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Snapshot {
    pub version: u32,
    pub story_id: String,
    pub node_id: String,
    pub history: Vec<String>,
    #[serde(default)]
    pub review: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<crate::direction::PlaybackSnapshot>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub direction_history: Vec<crate::direction::PlaybackSnapshot>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction_pending: Option<crate::direction::PlaybackSnapshot>,
    /// Last visited scene or choice, and the chosen exit pending its next scene.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeline_visit: Option<(u64, Option<usize>)>,
}

pub struct Engine {
    pub story: Story,
    index: HashMap<String, usize>,
    current: usize,
    history: Vec<String>,
    japanese_choices: HashMap<u64, String>,
}

impl Engine {
    pub fn attach_japanese(&mut self, json: &str) -> Result<()> {
        #[derive(Deserialize)]
        struct Message {
            text: String,
            speaker: String,
        }
        #[derive(Deserialize)]
        struct Catalogue {
            story_id: String,
            messages: HashMap<String, Message>,
            choices: HashMap<u64, String>,
        }
        let catalogue: Catalogue = serde_json::from_str(json).context("日文文本目录无效")?;
        if catalogue.story_id != self.story.id {
            bail!("日文文本与当前剧情不匹配");
        }
        for node in &self.story.nodes {
            if !catalogue
                .messages
                .get(&node.id)
                .is_some_and(|m| !m.text.is_empty())
            {
                bail!("缺少日文文本：{}", node.id);
            }
        }
        for node in &mut self.story.nodes {
            let message = &catalogue.messages[&node.id];
            node.japanese_text = message.text.clone();
            node.japanese_speaker = message.speaker.clone();
        }
        self.japanese_choices = catalogue.choices;
        Ok(())
    }
    pub fn japanese_choice(&self, id: Option<u64>) -> Option<&str> {
        self.japanese_choices.get(&id?).map(String::as_str)
    }
    pub fn parse(json: &str) -> Result<Self> {
        let story: Story = serde_json::from_str(json).context("剧情文件格式不正确")?;
        let mut index = HashMap::new();
        for (i, node) in story.nodes.iter().enumerate() {
            if node.id.is_empty() || index.insert(node.id.clone(), i).is_some() {
                bail!("剧情节点编号为空或重复：{}", node.id);
            }
            if !node.choices.is_empty() && node.next.is_some() {
                bail!("选择节点不能同时指定自动后续：{}", node.id);
            }
        }
        for (alias, target) in &story.node_aliases {
            let target = *index.get(target).context("旧剧情别名的目标不存在")?;
            if index.insert(alias.clone(), target).is_some() {
                bail!("旧剧情别名重复");
            }
        }
        let current = *index.get(&story.start).context("找不到剧情起点")?;
        if !index.contains_key(&story.preview) {
            bail!("找不到预览起点");
        }
        for root in &story.additional_starts {
            if !index.contains_key(root) { bail!("找不到篇章起点：{root}"); }
        }
        for node in &story.nodes {
            for target in node
                .next
                .iter()
                .chain(node.choices.iter().map(|c| &c.target))
                .chain(node.alternatives.iter())
            {
                if !index.contains_key(target) {
                    bail!("剧情跳转目标不存在：{target}");
                }
            }
        }
        Ok(Self {
            story,
            index,
            current,
            history: Vec::new(),
            japanese_choices: HashMap::new(),
        })
    }

    pub fn node_by_id(&self, id: &str) -> Option<&Node> {
        self.index.get(id).map(|&index| &self.story.nodes[index])
    }
    pub fn node(&self) -> &Node {
        &self.story.nodes[self.current]
    }

    pub fn restart(&mut self, preview: bool) {
        self.current = self.index[if preview {
            &self.story.preview
        } else {
            &self.story.start
        }];
        self.history.clear();
    }

    /// A named entry for reviewing a shot; history starts at this position.
    pub fn seek(&mut self, id: &str) -> Result<()> {
        let current = *self.index.get(id).context("找不到场景位置")?;
        self.current = current;
        self.history.clear();
        Ok(())
    }

    fn go(&mut self, target: &str) -> Result<()> {
        let next = *self.index.get(target).context("剧情跳转目标不存在")?;
        self.history.push(self.node().id.clone());
        if self.history.len() > 1000 {
            self.history.remove(0);
        }
        self.current = next;
        Ok(())
    }

    pub fn visit(&mut self, target: &str) -> Result<()> {
        if self.node().id == target {
            return Ok(());
        }
        self.go(target)
    }

    /// False means a choice or the end was reached; advancing never skips a choice.
    pub fn advance(&mut self) -> bool {
        if !self.node().choices.is_empty() {
            return false;
        }
        if let Some(target) = self.node().next.clone() {
            self.go(&target).expect("validated story graph");
            true
        } else {
            false
        }
    }

    pub fn choose(&mut self, choice: usize) -> Result<()> {
        let target = self
            .node()
            .choices
            .get(choice)
            .context("选择项不存在")?
            .target
            .clone();
        self.go(&target)
    }

    pub fn rollback(&mut self) -> bool {
        self.history.len().checked_sub(1).is_some_and(|index| self.rollback_to(index))
    }

    /// Rewind to a specific visit, including when the same node occurs more than once.
    pub fn rollback_to(&mut self, index: usize) -> bool {
        let Some(id) = self.history.get(index) else { return false };
        self.current = self.index[id];
        self.history.truncate(index);
        true
    }

    pub fn history_nodes(&self) -> impl DoubleEndedIterator<Item = &Node> {
        self.history
            .iter()
            .map(|id| &self.story.nodes[self.index[id]])
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            version: 1,
            story_id: self.story.id.clone(),
            node_id: self.node().id.clone(),
            history: self.history.clone(),
            review: false,
            direction: None,
            direction_history: Vec::new(),
            direction_pending: None,
            timeline_visit: None,
        }
    }

    pub fn restore(&mut self, snapshot: Snapshot) -> Result<()> {
        if snapshot.version != 1 {
            bail!("存档版本暂不支持");
        }
        if snapshot.story_id != self.story.id {
            bail!("这份存档属于另一部故事");
        }
        if snapshot.history.len() > 1000 {
            bail!("存档历史数据过长");
        }
        let current = *self
            .index
            .get(&snapshot.node_id)
            .context("存档中的剧情位置已不存在")?;
        for id in &snapshot.history {
            if !self.index.contains_key(id) {
                bail!("存档历史包含未知剧情位置");
            }
        }
        self.current = current;
        self.history = snapshot
            .history
            .into_iter()
            .map(|id| self.story.nodes[self.index[&id]].id.clone())
            .collect();
        Ok(())
    }

    pub fn validate_reachable(&self) -> bool {
        let mut visited = HashSet::new();
        let mut pending = vec![self.story.start.clone()];
        pending.extend(self.story.additional_starts.iter().cloned());
        while let Some(id) = pending.pop() {
            if !visited.insert(id.clone()) {
                continue;
            }
            let node = &self.story.nodes[self.index[&id]];
            pending.extend(node.next.iter().cloned());
            pending.extend(node.choices.iter().map(|c| c.target.clone()));
            pending.extend(node.alternatives.iter().cloned());
        }
        visited.len() == self.story.nodes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DEMO: &str = include_str!("../assets/story/opening.json");
    #[test]
    fn every_authored_branch_is_reachable_and_default_route_finishes() {
        let mut e = Engine::parse(DEMO).unwrap();
        assert!(e.validate_reachable());
        // Shared scenes have multiple continuations. Execute the score's call
        // stack and choices, then let the text engine follow its message cues.
        use crate::direction::{Cue, Director, Gate};
        let mut director = Director::embedded().unwrap();
        let mut cues = director.reset();
        let mut count = 0;
        for _ in 0..30000 {
            for cue in cues {
                if let Cue::Message(id) = cue {
                    if e.node().id != id {
                        e.visit(&id).unwrap();
                    }
                    count += 1;
                }
            }
            cues = match director.gate {
                Gate::Message => director.advance(),
                Gate::Choice => director.choose(0).unwrap(),
                Gate::Time { until_ms, .. } => director.tick(until_ms - director.now_ms),
                Gate::Ready => director.tick(0),
                Gate::Finished => break,
            };
        }
        assert_eq!(director.gate, Gate::Finished);
        // Misae's shared route now includes the complete original dream and ending.
        assert!(["misae.10014620", "misae.10027710"].contains(&e.node().id.as_str()));
        assert_eq!(director.state.flags.get("@日付日"), Some(&25));
        assert_eq!(director.state.flags.get("@日付曜日"), Some(&5));
        director.validate_nodes(&e.story.nodes.iter().map(|n| n.id.clone()).collect::<Vec<_>>()).unwrap();
        assert!(count > 350);
    }
    #[test]
    fn rollback_and_save_preserve_exact_story_position_and_history() {
        let mut e = Engine::parse(DEMO).unwrap();
        e.advance();
        e.advance();
        let before = e.snapshot();
        e.advance();
        assert!(e.rollback());
        assert_eq!(e.snapshot(), before);
        e.restart(true);
        e.restore(before.clone()).unwrap();
        assert_eq!(e.snapshot(), before);
    }
    #[test]
    fn reject_foreign_or_corrupt_save_without_changing_current_state() {
        let mut e = Engine::parse(DEMO).unwrap();
        let before = e.snapshot();
        let mut bad = before.clone();
        bad.story_id = "another-game".into();
        assert!(e.restore(bad).is_err());
        let mut bad = before.clone();
        bad.history.push("absent".into());
        assert!(e.restore(bad).is_err());
        assert_eq!(e.snapshot(), before);
    }
    #[test]
    fn choices_block_advancement_and_select_the_right_branch() {
        let json = r#"{"id":"test","title":"test","start":"a","preview":"a","nodes":[
          {"id":"a","text":"choose","choices":[{"text":"left","target":"b"},{"text":"right","target":"c"}]},
          {"id":"b","text":"left"},{"id":"c","text":"right"}]}"#;
        let mut e = Engine::parse(json).unwrap();
        assert!(!e.advance());
        assert!(e.choose(9).is_err());
        e.choose(1).unwrap();
        assert_eq!(e.node().id, "c");
        assert!(e.rollback());
        assert_eq!(e.node().id, "a");
    }
    #[test]
    fn invalid_graph_is_rejected_at_startup() {
        let json = r#"{"id":"test","title":"test","start":"a","preview":"a","nodes":[{"id":"a","text":"bad","next":"missing"}]}"#;
        assert!(Engine::parse(json).is_err());
    }

    #[test]
    fn original_opening_preserves_shot_order_and_audio_after_restore() {
        let mut e = Engine::parse(DEMO).unwrap();
        let mut shots = Vec::new();
        loop {
            let node = e.node();
            if node.scene == Scene::Chapter {
                break;
            }
            if shots.last() != Some(&node.scene) {
                shots.push(node.scene);
            }
            if !e.advance() {
                break;
            }
        }
        assert_eq!(
            shots,
            [
                Scene::Snow,
                Scene::Black,
                Scene::Road,
                Scene::Gate,
                Scene::Sky,
                Scene::NagisaA,
                Scene::NagisaB,
                Scene::NagisaC,
                Scene::NagisaD,
                Scene::NagisaE,
                Scene::Uphill
            ]
        );
        e.seek("hill.question").unwrap();
        assert_eq!(e.node().voice.as_deref(), Some("080"));
        let saved = e.snapshot();
        e.seek("hill.surprised").unwrap();
        assert_eq!(e.node().scene, Scene::NagisaD);
        assert_eq!(e.node().voice.as_deref(), Some("220"));
        e.restore(saved).unwrap();
        assert_eq!(e.node().scene, Scene::NagisaC);
        assert_eq!(e.node().music, Music::Nagisa);
        let before = e.snapshot();
        assert!(e.seek("not-a-shot").is_err());
        assert_eq!(e.snapshot(), before);
    }
}
