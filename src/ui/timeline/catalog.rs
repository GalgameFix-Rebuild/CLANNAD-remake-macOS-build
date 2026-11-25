//! The compiled script defines what exists. Player visits supply the bookmarks.
use super::{routes::Route, visits::Visit};
use serde::Deserialize;
use std::collections::{HashMap, VecDeque};
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct OptionDef {
    pub id: String,
    pub text: String,
}
#[derive(Deserialize)]
pub struct Node {
    pub id: String,
    pub title: String,
    pub date: String,
    pub entry_message: String,
    #[serde(default)]
    pub entry_messages: Vec<String>,
    #[serde(default)]
    pub options: Vec<OptionDef>,
}
impl Node {
    pub fn matches_options(&self, actual: &[clannad_remake::direction::ChoiceOption]) -> bool {
        self.options.len() == actual.len()
            && self.options.iter().zip(actual).all(|(a, b)| {
                b.text_id.is_some_and(|id| {
                    a.id.rsplit('.').next().and_then(|s| s.parse().ok()) == Some(id)
                }) || a.text == b.text
            })
    }
}
#[derive(Deserialize)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub option: Option<usize>,
    pub ink: Option<[u8; 3]>,
    pub points: Vec<[f32; 2]>,
    pub adjacent: bool,
}
#[derive(Deserialize)]
pub struct Row {
    pub option: usize,
    pub ink: [u8; 3],
    pub targets: Vec<usize>,
    pub returns: Vec<usize>,
    pub nodes: Vec<usize>,
    pub edges: Vec<usize>,
}
#[derive(Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub group: usize,
    pub stop: usize,
    pub next: Option<usize>,
    pub rows: Vec<Row>,
    pub passage: Option<usize>,
    pub enters: Vec<usize>,
    pub returns: Vec<usize>,
    pub related: Vec<usize>,
}
#[derive(Deserialize)]
pub struct Stop {
    pub x: f32,
    pub y: f32,
    pub nodes: Vec<usize>,
}
#[derive(Deserialize)]
pub struct Connection {
    pub from: usize,
    pub to: usize,
    pub edges: Vec<usize>,
}
#[derive(Deserialize)]
pub struct Day {
    pub weighted: f32,
    pub name: String,
    pub x: f32,
}
#[derive(Deserialize)]
pub struct Passage {
    pub nodes: Vec<usize>,
    pub incoming: Vec<usize>,
    pub outgoing: Vec<usize>,
    pub together: Vec<usize>,
}
#[derive(Deserialize)]
pub struct Section {
    pub scene: usize,
    pub parts: Vec<usize>,
}
pub const COLUMN: f32 = 324.;
#[derive(Deserialize)]
pub struct Map {
    pub routes: Vec<Route>,
    pub directory: [Vec<usize>; 2],
    pub route_ids: Vec<usize>,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub points: Vec<Point>,
    #[serde(skip)]
    pub incoming: Vec<Vec<usize>>,
    #[serde(skip)]
    pub outgoing: Vec<Vec<usize>>,
    #[serde(skip)]
    pub scenes: HashMap<String, usize>,
    #[serde(skip)]
    pub menus: HashMap<String, Vec<usize>>,
    pub days: Vec<Day>,
    pub start: usize,
    pub after_start: usize,
    pub roots: Vec<usize>,
    pub width: f32,
    pub height: f32,
    pub boundary: f32,
    pub spines: Vec<(f32, f32, usize)>,
    pub stops: Vec<Stop>,
    pub connections: Vec<Connection>,
    pub passages: Vec<Passage>,
    pub sections: Vec<Section>,
}
pub static MAP: LazyLock<Map> = LazyLock::new(Map::read);
impl Map {
    fn read() -> Self {
        let mut map: Self = serde_json::from_str(include_str!(concat!(
            env!("OUT_DIR"),
            "/timeline-layout.json"
        )))
        .expect("compiled timeline");
        map.incoming.resize_with(map.nodes.len(), Vec::new);
        map.outgoing.resize_with(map.nodes.len(), Vec::new);
        for (i, e) in map.edges.iter().enumerate() {
            map.incoming[e.to].push(i);
            map.outgoing[e.from].push(i);
        }
        for exits in &mut map.outgoing {
            exits.sort_by_key(|&e| (map.edges[e].option, map.edges[e].to));
        }
        for (i, n) in map.nodes.iter().enumerate() {
            if n.options.is_empty() {
                map.scenes.insert(n.entry_message.clone(), i);
            } else {
                for key in std::iter::once(&n.entry_message).chain(&n.entry_messages) {
                    let group = map.menus.entry(key.clone()).or_default();
                    if !group.contains(&i) {
                        group.push(i);
                    }
                }
            }
        }
        map
    }
    // The atlas expands branching dates; below the card threshold it blends back to world space.
    pub fn project(&self, value: f32, zoom: f32, inverse: bool) -> f32 {
        if zoom >= 0.085 || value <= 0. || value >= self.width {
            return value;
        }
        let t = ((0.085 - zoom) / 0.0425).clamp(0., 1.);
        let blend = t * t * (3. - 2. * t);
        let stops = |d: &Day| {
            let weighted = d.x + (d.weighted - d.x) * blend;
            if inverse {
                (weighted, d.x)
            } else {
                (d.x, weighted)
            }
        };
        let end = self.days.partition_point(|d| stops(d).0 <= value);
        let (a, b) = stops(&self.days[end.saturating_sub(1)]);
        let (c, d) = self
            .days
            .get(end)
            .map(stops)
            .unwrap_or((self.width, self.width));
        b + (value - a) / (c - a) * (d - b)
    }
    pub fn on_route(&self, i: usize, filter: Option<usize>) -> bool {
        filter.is_none_or(|r| {
            self.route_ids[i] == r
                || ((self.points[i].passage.is_some() || self.routes[self.route_ids[i]].rank == 0)
                    && self.points[i].related.contains(&r))
        })
    }
    pub fn match_visit(&self, v: &Visit) -> Option<usize> {
        if v.options.is_empty() {
            return self.scenes.get(&v.message).copied();
        }
        self.menus
            .get(&v.message)?
            .iter()
            .copied()
            .find(|&i| self.nodes[i].options.iter().map(|o| &o.text).eq(&v.options))
    }
    pub fn route(&self, i: usize) -> String {
        let route = &self.routes[self.route_ids[i]];
        format!(
            "{} · {}",
            if route.after {
                "After Story"
            } else {
                "学园篇"
            },
            route.name
        )
    }
    pub fn visible(&self, folded: &std::collections::HashSet<usize>) -> Vec<bool> {
        if folded.is_empty() {
            return vec![true; self.nodes.len()];
        }
        let mut visible = vec![false; self.nodes.len()];
        let mut queue: VecDeque<_> = self.roots.iter().copied().collect();
        while let Some(i) = queue.pop_front() {
            if visible[i] {
                continue;
            }
            visible[i] = true;
            if !folded.contains(&i) {
                queue.extend(self.outgoing[i].iter().map(|&e| self.edges[e].to))
            }
        }
        visible
    }
}
