//! Choose compact previews in map space, independently of the moving viewport.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Stop {
    pub index: usize,
    pub node: usize,
    pub picture: bool,
}

#[derive(Default)]
pub(super) struct Layout {
    zoom: f32,
    current: usize,
    selected: Option<usize>,
    anchor: Option<(usize, bool)>,
    folded: HashSet<usize>,
    pub stops: Vec<Stop>,
}

impl Timeline {
    pub(super) fn prepare_compact(&mut self) {
        let cached = &self.compact;
        if cached.zoom == self.zoom
            && cached.current == self.current
            && cached.selected == self.selected
            && cached.folded == self.folded
            && self
                .anchor
                .is_none_or(|anchor| cached.anchor == Some(anchor))
        {
            return;
        }
        let mut candidates = Vec::new();
        for (index, stop) in MAP.stops.iter().enumerate() {
            let Some(first) = stop.nodes.iter().copied().find(|&i| self.visible[i]) else {
                continue;
            };
            let held = self
                .anchor
                .filter(|(n, _)| stop.nodes.contains(n) && self.visible[*n]);
            let node = held
                .map(|a| a.0)
                .or(self
                    .selected
                    .filter(|n| stop.nodes.contains(n) && self.visible[*n]))
                .unwrap_or(
                    if stop.nodes.contains(&self.current) && self.visible[self.current] {
                        self.current
                    } else {
                        first
                    },
                );
            let p = &MAP.points[node];
            let weight = if held.is_some() {
                14
            } else if Some(node) == self.selected {
                12
            } else if node == self.current {
                10
            } else if !p.returns.is_empty() {
                8
            } else if !p.enters.is_empty() {
                7
            } else if !p.rows.is_empty() {
                5
            } else {
                1
            };
            candidates.push((weight, index, node, held));
        }
        candidates.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then(MAP.stops[a.1].x.total_cmp(&MAP.stops[b.1].x))
                .then(a.1.cmp(&b.1))
        });
        let (w, h) = canvas::dimensions(0, self.zoom, false);
        let cell_w = w * 1.9 + 8.;
        let cell_h = h + 8.;
        let mut samples = HashMap::<(i32, i32), Vec<(f32, f32, usize)>>::new();
        let mut stops = Vec::with_capacity(candidates.len());
        for (weight, index, node, held) in candidates {
            let stop = &MAP.stops[index];
            let (x, y) = (stop.x * self.zoom, stop.y * self.zoom);
            let cell = ((x / cell_w).floor() as i32, (y / cell_h).floor() as i32);
            let route = MAP.route_ids[node];
            let free = (cell.0 - 1..=cell.0 + 1).all(|cx| {
                (cell.1 - 1..=cell.1 + 1).all(|cy| {
                    samples.get(&(cx, cy)).is_none_or(|nearby| {
                        nearby.iter().all(|&(sx, sy, sr)| {
                            (sy - y).abs() > cell_h
                                || (sx - x).abs()
                                    > w * (if sr == route && weight <= 5 { 1.9 } else { 1. }) + 8.
                        })
                    })
                })
            });
            let picture = held.map_or(free, |(_, dot)| !dot);
            if picture {
                samples.entry(cell).or_default().push((x, y, route));
            }
            stops.push(Stop {
                index,
                node,
                picture,
            });
        }
        // Releasing a wheel anchor must not reshuffle the same zoom's previews.
        // Hover highlighting may change the member of a stop, never its geometry.
        self.compact = Layout {
            zoom: self.zoom,
            current: self.current,
            selected: self.selected,
            anchor: self.anchor,
            folded: self.folded.clone(),
            stops,
        };
    }
}
