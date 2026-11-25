//! A visit belongs to its actual parent, date and chosen exit. Slots refer to
//! that path, so loading an earlier slot can add another branch to the tree.
use super::super::*;
use super::catalog::MAP;
use clannad_remake::{direction::Gate, story::Snapshot};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::Path};

pub(in crate::ui) type Cursor = (u64, Option<usize>);
#[derive(Serialize, Deserialize)]
pub(in crate::ui) struct Visit {
    pub id: u64,
    pub parent: Option<u64>,
    pub option: Option<usize>,
    pub message: String,
    pub title: String,
    pub date: String,
    pub after: bool,
    pub options: Vec<String>,
    pub stage: PlaybackSnapshot,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_art: Option<(String, Vec<String>)>,
}

#[derive(Default)]
pub(in crate::ui) struct Journal {
    pub visits: Vec<Visit>,
    pub by_id: HashMap<u64, usize>,
    pub cursor: Option<Cursor>,
    pub resume: Option<u64>,
    pub imported: bool,
    dir: PathBuf,
}

// FNV-1a with explicit field boundaries, stable across processes and app versions.
fn path_id(parent: Option<Cursor>, message: &str, date: &str, options: &[String]) -> u64 {
    let (id, exit) = parent.unwrap_or((0, None));
    let mut hash = 14695981039346656037u64;
    for byte in id
        .to_le_bytes()
        .into_iter()
        .chain((exit.map_or(0, |i| i as u64 + 1)).to_le_bytes())
        .chain(message.bytes())
        .chain([0])
        .chain(date.bytes())
        .chain([0])
        .chain(options.iter().flat_map(|s| s.bytes().chain([0])))
    {
        hash = (hash ^ byte as u64).wrapping_mul(1099511628211);
    }
    hash
}

impl Journal {
    pub fn load(save_dir: &Path) -> Self {
        let mut journal = Self {
            dir: save_dir.join("timeline"),
            ..Default::default()
        };
        if let Ok(entries) = fs::read_dir(&journal.dir) {
            for item in entries.flatten() {
                let path = item.path();
                if path.extension().is_some_and(|ext| ext == "json") {
                    match crate::settings::read_json::<Visit>(&path) {
                        Ok(Some(visit)) => {
                            journal.insert(visit);
                        }
                        Err(e) => eprintln!("无法读取时间线节点 {}：{e}", path.display()),
                        _ => {}
                    }
                }
            }
        }
        journal
    }
    fn insert(&mut self, visit: Visit) {
        if !self.by_id.contains_key(&visit.id) {
            self.by_id.insert(visit.id, self.visits.len());
            self.visits.push(visit);
        }
    }
    pub(super) fn append(
        &mut self,
        message: &str,
        stage: &PlaybackSnapshot,
        options: Vec<String>,
        fallback: Option<&str>,
    ) {
        let scene = MAP.scenes.get(message).map(|&i| &MAP.nodes[i]);
        if options.is_empty() && scene.is_none() && fallback.is_none() {
            return;
        }
        let date = stage.state.date.clone();
        let after =
            date.starts_with("After Story") || scene.is_some_and(|s| s.date.starts_with("after-"));
        let key = path_id(self.cursor, message, &date, &options);
        if !self.by_id.contains_key(&key) {
            let title = if options.is_empty() {
                scene
                    .map(|s| s.title.as_str())
                    .or(fallback)
                    .unwrap_or(message)
                    .to_owned()
            } else {
                MAP.menus
                    .get(message)
                    .and_then(|items| {
                        items
                            .iter()
                            .map(|&i| &MAP.nodes[i])
                            .find(|n| n.options.iter().map(|o| &o.text).eq(&options))
                    })
                    .map(|n| n.title.clone())
                    .unwrap_or_else(|| "剧情选择".into())
            };
            let visit = Visit {
                id: key,
                parent: self.cursor.map(|c| c.0),
                option: self.cursor.and_then(|c| c.1),
                message: message.into(),
                title,
                date,
                after,
                options,
                stage: stage.clone(),
                preview_art: None,
            };
            self.persist(&visit);
            self.insert(visit);
        }
        self.cursor = Some((key, None));
    }
    fn persist(&self, visit: &Visit) {
        let key = visit.id;
        let dest = self.dir.join(format!("{key:016x}.json"));
        let tmp = self
            .dir
            .join(format!("{key:016x}-{}.staging", std::process::id()));
        if let Err(e) =
            crate::settings::write_json(&tmp, visit).and_then(|_| Ok(fs::rename(tmp, dest)?))
        {
            eprintln!("无法写入时间线：{e}");
        }
    }
    pub fn scene(&mut self, message: &str, stage: &PlaybackSnapshot) {
        if !MAP.scenes.contains_key(message)
            && stage.state.calendar.is_none()
            && !matches!(
                stage.state.resource.as_str(),
                "" | "CURRENT" | "KURO" | "SIRO"
            )
            && let Some(&i) = self.cursor.and_then(|(id, _)| self.by_id.get(&id))
        {
            let visit = &mut self.visits[i];
            if visit.preview_art.is_none()
                && matches!(visit.stage.state.resource.as_str(), "KURO" | "SIRO")
            {
                visit.preview_art =
                    Some((stage.state.resource.clone(), stage.state.portraits.clone()));
                self.persist(&self.visits[i]);
            }
        }
        self.append(message, stage, vec![], None);
    }
    pub fn choice(&mut self, director: &Director) {
        let options = director.choice_options();
        let Some(message) = director.state.message.as_deref() else {
            return;
        };
        if options.is_empty() {
            return;
        }
        // apply_cues also runs during idle ticks at a choice gate.
        if self.cursor.is_some_and(|(_, exit)| exit.is_none())
            && self.current().is_some_and(|v| {
                !v.options.is_empty()
                    && v.message == message
                    && v.options
                        .iter()
                        .map(String::as_str)
                        .eq(options.iter().map(|o| o.text.as_str()))
            })
        {
            return;
        }
        self.append(
            message,
            &director.snapshot(),
            options.iter().map(|o| o.text.clone()).collect(),
            None,
        );
    }
    pub fn current(&self) -> Option<&Visit> {
        self.cursor
            .and_then(|(id, _)| self.by_id.get(&id))
            .map(|&i| &self.visits[i])
    }

    pub fn restore_slot(
        &mut self,
        saved: &Snapshot,
        engine: &Engine,
        archive: &archive::Archive,
        director: &Director,
    ) {
        if let Some(cursor) = saved
            .timeline_visit
            .filter(|(id, _)| self.by_id.contains_key(id))
        {
            self.cursor = Some(cursor);
            return;
        }
        self.cursor = None;
        // A legacy slot proves the order of its retained history. Only import
        // stages whose message still agrees with the actual saved bookmark.
        for (id, stage) in saved.history.iter().zip(&saved.direction_history) {
            if stage.state.message.as_ref() == Some(id) {
                self.scene(id, stage);
            }
        }
        if let Some(stage) = &saved.direction {
            if stage.state.message.as_deref() != Some(saved.node_id.as_str()) {
                return;
            }
            if stage.gate == Gate::Choice {
                let mut restored = director.clone();
                if restored
                    .upgrade_snapshot(stage.clone())
                    .and_then(|s| restored.restore(s, &saved.node_id))
                    .is_ok()
                {
                    self.choice(&restored);
                }
            } else if self.current().is_none_or(|v| v.message != saved.node_id) {
                let title = engine
                    .node_by_id(&saved.node_id)
                    .and_then(|n| archive.scene_title(n));
                self.append(&saved.node_id, stage, vec![], title);
            }
        } else if let Some(node) = engine.node_by_id(&saved.node_id) {
            let mut replay = director.clone();
            if replay.seek(&node.id).is_ok() {
                let title = archive.scene_title(node).unwrap_or("存档位置");
                self.append(&node.id, &replay.snapshot(), vec![], Some(title));
            }
        }
    }
    pub fn rewind(&mut self, target: &PlaybackSnapshot) {
        while let Some(v) = self.current() {
            if v.stage.now_ms < target.now_ms
                || (v.stage.now_ms == target.now_ms
                    && (v.stage.state.message == target.state.message
                        && (v.options.is_empty() || target.gate == Gate::Choice)))
            {
                break;
            }
            self.cursor = v.parent.map(|parent| (parent, v.option));
        }
        if target.gate == Gate::Choice
            && self.current().is_some_and(|v| {
                !v.options.is_empty() && Some(&v.message) == target.state.message.as_ref()
            })
            && let Some(cursor) = &mut self.cursor
        {
            cursor.1 = None;
        }
    }
}
