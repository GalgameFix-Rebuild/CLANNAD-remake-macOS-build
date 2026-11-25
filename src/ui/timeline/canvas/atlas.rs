use super::*;
use std::collections::BTreeMap;

const TOP: f32 = 175.;
#[derive(Clone, Copy)]
struct Band {
    area: Rect,
    first: usize,
    target: usize,
}

impl Timeline {
    fn atlas_bands(
        &self,
        id: usize,
        mut visit: impl FnMut(Band),
        mut name: impl FnMut(Rect, usize),
    ) {
        let route = &MAP.routes[id];
        let seam = self.screen_x(MAP.boundary);
        let (start, end) = if route.after {
            (seam.max(self.left()), 1280.)
        } else {
            (self.left(), seam.min(1280.))
        };
        if end <= start {
            return;
        }
        let list = &MAP.directory[route.after as usize];
        let row = list.iter().position(|r| *r == id).unwrap();
        let top = TOP + row as f32 * self.directory_row() - self.directory_offset;
        if top < TOP - 0.1 || top >= self.bottom() {
            return;
        }
        let mut named = false;
        for &(first, last) in &route.spans {
            let x = self.screen_x(MAP.points[first].x).max(start);
            let right = self.screen_x(MAP.points[last].x + CARD / 2.).min(end);
            if right < x {
                continue;
            }
            let target = if self.screen_x(MAP.points[first].x) >= start {
                first
            } else {
                let i = route
                    .nodes
                    .partition_point(|&n| MAP.points[n].x < self.world_at(start));
                route
                    .nodes
                    .get(i)
                    .copied()
                    .filter(|&n| MAP.points[n].group == MAP.points[first].group)
                    .unwrap_or(last)
            };
            visit(Band {
                area: [
                    x,
                    top + 4.,
                    (right - x).max(3.).min(end - x),
                    self.directory_row() - 6.,
                ],
                first,
                target,
            });
            if !named {
                let w = (route.name.chars().count() as f32 * 12. + 4.).min(end - start);
                name([x.min(end - w), top, w, 14.], target);
                named = true;
            }
        }
    }
    fn atlas_hit(&self, p: (f32, f32)) -> Option<(usize, usize)> {
        if p.0 < self.left()
            || p.1 < TOP
            || p.1 >= self.bottom()
            || self.mini_visible() && contains(self.mini_panel(), p)
        {
            return None;
        }
        let row = ((p.1 - TOP + self.directory_offset) / self.directory_row()).floor() as usize;
        let book = usize::from(p.0 >= self.screen_x(MAP.boundary));
        let id = *MAP.directory[book].get(row)?;
        let mut span = None;
        let mut label = None;
        self.atlas_bands(
            id,
            |b| {
                if contains(b.area, p) {
                    span = Some(b.first)
                }
            },
            |r, i| {
                if contains(r, p) {
                    label = Some(i)
                }
            },
        );
        label.or(span).map(|i| (id, i))
    }
    pub(in crate::ui::timeline) fn atlas_route_at(&self, p: (f32, f32)) -> Option<usize> {
        self.atlas_hit(p).map(|v| v.0)
    }
}
pub(super) fn draw(
    f: &mut Frame,
    buttons: &mut Vec<Button>,
    s: &Timeline,
    v: Rect,
    cursor: (f32, f32),
) {
    let left = v[0];
    let px = |x| s.screen_x(x);
    let seam = px(MAP.boundary);
    let hovered = s.atlas_hit(cursor);
    let focus =
        if s.directory && cursor.0 >= 7. && cursor.0 < s.left() - 8. && cursor.1 < s.bottom() {
            s.row_at(cursor)
        } else {
            hovered.map(|v| v.0)
        };
    let mut row_y = vec![0.; MAP.routes.len()];
    let mut names = Vec::new();
    for (book, list) in MAP.directory.iter().enumerate() {
        let start = if book == 0 { left } else { seam.max(left) };
        let end = if book == 0 { 1280f32.min(seam) } else { 1280. };
        if end <= start {
            continue;
        }
        for (row, &id) in list.iter().enumerate() {
            let top = TOP + row as f32 * s.directory_row() - s.directory_offset;
            let y = top + s.directory_row() * 0.68;
            row_y[id] = y;
            if top < TOP - 0.1 || top >= s.bottom() {
                continue;
            }
            let route = &MAP.routes[id];
            if route.rank == 0 {
                f.rect(
                    [start, top, end - start, s.directory_row()],
                    color(route.ink, 0.105),
                );
            }
            let alpha = if focus.is_some_and(|r| r != id) {
                0.32
            } else if route.after == s.after || focus == Some(id) {
                1.
            } else {
                0.48
            };
            s.atlas_bands(
                id,
                |b| {
                    let h = if route.rank == 0 { 8. } else { 6. };
                    f.rect(
                        [b.area[0], y - h / 2., b.area[2], h],
                        color(route.ink, alpha),
                    );
                    hit(buttons, b.area, v, Control::Focus(b.target));
                },
                |r, i| names.push((id, r, i)),
            );
            if id == MAP.route_ids[s.current] {
                let x = px(MAP.points[s.current].x);
                if (start..end).contains(&x) {
                    let r = [x - 1., y - 7., 3., 14.];
                    outline(f, r, 1., PANEL);
                    f.rect(r, color(ACTIVE, 1.));
                    hit(buttons, r, v, Control::Locate);
                }
            }
        }
    }
    if let Some(id) = focus {
        let mut joins = BTreeMap::new();
        for e in &MAP.edges {
            let a = MAP.route_ids[e.from];
            let b = MAP.route_ids[e.to];
            if (id != a && id != b)
                || MAP.routes[a].after != MAP.routes[b].after
                || (MAP.routes[a].rank == 0) == (MAP.routes[b].rank == 0)
            {
                continue;
            }
            let (ap, bp) = (&MAP.points[e.from], &MAP.points[e.to]);
            let (x, xx) = (px(ap.x), px(bp.x));
            if x.max(xx) < left || x.min(xx) > 1280. {
                continue;
            }
            let from = MAP.routes[a].rank == 0;
            let r = if from { b } else { a };
            let j = joins
                .entry((r, from, ap.group, bp.group))
                .or_insert((x, xx, a, b));
            if (from && x < j.0) || (!from && xx > j.1) {
                *j = (x, xx, a, b);
            }
        }
        for ((r, _, _, _), (x, xx, a, b)) in joins {
            if row_y[a] < TOP || row_y[b] < TOP {
                continue;
            }
            graph::curve(
                f,
                [x.clamp(left, 1280.), row_y[a]],
                [xx.clamp(left, 1280.), row_y[b]],
                2.,
                color(MAP.routes[r].ink, 0.98),
                0.,
            );
        }
    }
    for (id, r, i) in names {
        label(
            f,
            format!("tl-atlas-route-{id}"),
            &short(&MAP.routes[id].name, r[2], 11.),
            r,
            11.,
            ink(mix(MAP.routes[id].ink, TEXT, 0.28)),
        );
        hit(buttons, r, v, Control::Focus(i));
    }
    let axis_y = 148.;
    f.rect([left, axis_y, v[2], TOP - axis_y], color(PANEL, 1.));
    let tip = hovered.map(|(_, i)| {
        let d = &MAP.days[MAP.points[i].group].name;
        let w = d.chars().count() as f32 * 13. + 14.;
        ([cursor.0.clamp(left, 1280. - w), axis_y, w, 25.], d)
    });
    let mut prev = left - 100.;
    for (i, d) in MAP.days.iter().enumerate() {
        let x = px(d.x);
        let r = [x + 2., axis_y + 3., 85., 22.];
        if x < left
            || x > 1230.
            || x < prev + 84.
            || (seam > left && seam < 1250. && (x - seam).abs() < 82.)
        {
            continue;
        }
        if !tip.as_ref().is_some_and(|(t, _)| overlaps(*t, r)) {
            label(f, format!("tl-day-{i}"), &d.name, r, 12., ink(QUIET));
        }
        prev = x;
    }
    if seam >= left && seam < 1270. {
        let r = [seam + 4., axis_y + 2., 90., 23.];
        if !tip.as_ref().is_some_and(|(t, _)| overlaps(*t, r)) {
            label(
                f,
                "tl-macro-After Story",
                "After Story",
                r,
                13.,
                ink(ACTIVE),
            );
        }
        hit(
            buttons,
            [seam, axis_y, 85., 24.],
            v,
            Control::Focus(MAP.after_start),
        );
    }
    f.rect([left, TOP - 1., v[2], 1.], color(RULE, 1.));
    if let Some((r, d)) = tip {
        label(f, "tl-hover-date", d, r, 13., ink(ACTIVE));
        f.rect([cursor.0, TOP - 5., 2., 6.], color(ACTIVE, 1.));
    }
}
