use super::{Control, catalog::MAP};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Origin {
    Node(usize),
    Answer(usize, usize),
}
impl Origin {
    pub fn from_control(c: &Control) -> Option<Self> {
        match *c {
            Control::Pick(n) => Some(Self::Node(n)),
            Control::Answer(n, r) => Some(Self::Answer(n, r)),
            _ => None,
        }
    }
    pub fn node(self) -> usize {
        match self {
            Self::Node(n) | Self::Answer(n, _) => n,
        }
    }
}
pub(super) const BEFORE: [u8; 3] = [146, 85, 18];
pub(super) const AFTER: [u8; 3] = [20, 111, 105];
#[derive(Default)]
pub(super) struct Trace {
    pub origin: Option<Origin>,
    pub nodes: HashMap<usize, [u8; 3]>,
    pub edges: HashMap<usize, [u8; 3]>,
}
impl Trace {
    pub fn set(&mut self, origin: Option<Origin>) {
        if self.origin == origin {
            return;
        }
        self.origin = origin;
        self.nodes.clear();
        self.edges.clear();
        let Some(origin) = origin else {
            return;
        };
        if let Origin::Answer(n, r) = origin {
            let row = &MAP.points[n].rows[r];
            self.nodes.extend(row.nodes.iter().map(|&i| (i, row.ink)));
            self.edges.extend(row.edges.iter().map(|&i| (i, row.ink)));
            return;
        }
        let source = origin.node();
        // Reverse only from the inspected node. A later merge is not a reason
        // to include its other incoming branches.
        let mut past = HashSet::from([source]);
        let mut stack = vec![source];
        while let Some(n) = stack.pop() {
            for &i in &MAP.incoming[n] {
                let parent = MAP.edges[i].from;
                if MAP.points[parent].next != Some(i) {
                    continue;
                }
                self.edges.insert(i, BEFORE);
                self.nodes.insert(parent, BEFORE);
                if past.insert(parent) {
                    stack.push(parent);
                }
            }
        }
        let mut n = source;
        let mut forward = HashSet::new();
        while let Some(i) = MAP.points[n].next {
            if !forward.insert(i) {
                break;
            }
            n = MAP.edges[i].to;
            self.edges.insert(i, AFTER);
            self.nodes.insert(n, AFTER);
        }
        self.nodes.insert(source, [40, 56, 75]);
    }
}
