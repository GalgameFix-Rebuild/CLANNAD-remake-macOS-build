use super::*;
use std::collections::BTreeMap;

pub(super) fn draw(
    f: &mut Frame,
    buttons: &mut Vec<Button>,
    s: &Timeline,
    v: Rect,
    cursor: (f32, f32),
) {
    let left = v[0];
    let px = |x: f32| s.x + x * s.zoom;
    let seam = px(MAP.boundary);
    let row_h = s.directory_row();
    let axis_y = 148.;
    let body_top = 175.;
    let mut row_y = vec![0.; MAP.routes.len()];
    for (book, list) in MAP.directory.iter().enumerate() {
        let start = if book == 0 { left } else { seam.max(left) };
        let end = if book == 0 { seam.min(1280.) } else { 1280. };
        if end <= start {
            continue;
        }
        for (index, &id) in list.iter().enumerate() {
            let y = body_top + (index as f32 + 0.5) * row_h - s.directory_offset;
            row_y[id] = y;
            if y + row_h / 2. < body_top || y - row_h / 2. > s.bottom() {
                continue;
            }
            let route = &MAP.routes[id];
            if route.rank == 0 {
                f.rect(
                    [start, y - row_h / 2., end - start, row_h],
                    color([177, 139, 81], 0.12),
                );
            }
            for &(first, last) in &route.spans {
                let x = px(MAP.points[first].x).max(start);
                let right = px(MAP.points[last].x + CARD / 2.).min(end);
                if right < x {
                    continue;
                }
                let h = if route.rank == 0 { 10. } else { 7. };
                let r = [x, y - row_h / 2. + 1., (right - x).max(3.), row_h - 2.];
                let hover = contains(r, cursor);
                let tone = color(
                    route.ink,
                    if hover || route.after == s.after {
                        1.
                    } else {
                        0.48
                    },
                );
                f.rect([x, y - h / 2., r[2], h], tone);
                hit(
                    buttons,
                    r,
                    [left, body_top, v[2], s.bottom() - body_top],
                    Control::Focus(first),
                );
            }
            if id == MAP.route_ids[s.current] {
                let x = px(MAP.points[s.current].x);
                if x >= start && x < end {
                    let r = [x - 2., y - 12., 4., 24.];
                    outline(f, r, 1., PAPER);
                    f.rect(r, color(ACTIVE, 1.));
                    hit(buttons, r, v, Control::Locate);
                }
            }
        }
    }
    let focus = if cursor.1 >= body_top && cursor.1 < s.bottom() {
        s.row_at(cursor)
    } else {
        None
    };
    let mut joins = BTreeMap::new();
    for e in &MAP.edges {
        let ra = MAP.route_ids[e.from];
        let rb = MAP.route_ids[e.to];
        let a = &MAP.routes[ra];
        let b = &MAP.routes[rb];
        if a.after != b.after
            || (a.rank == 0) == (b.rank == 0)
            || focus.is_some_and(|r| r != ra && r != rb)
        {
            continue;
        }
        let x = px(MAP.points[e.from].x);
        let xx = px(MAP.points[e.to].x);
        if x.max(xx) < left || x.min(xx) > 1280. {
            continue;
        }
        let id = if a.rank == 0 { rb } else { ra };
        let key = (
            id,
            a.rank == 0,
            focus.map(|_| (MAP.points[e.from].group, MAP.points[e.to].group)),
        );
        let val = joins.entry(key).or_insert((x, xx, ra, rb));
        if (a.rank == 0 && x < val.0) || (a.rank != 0 && xx > val.1) {
            *val = (x, xx, ra, rb);
        }
    }
    for ((id, _, _), (x, xx, a, b)) in joins {
        if row_y[a] < body_top || row_y[b] < body_top {
            continue;
        }
        let col = color(
            MAP.routes[id].ink,
            if focus.is_some() { 0.86 } else { 0.59 },
        );
        graph::curve(
            f,
            [x.clamp(left, 1280.), row_y[a]],
            [xx.clamp(left, 1280.), row_y[b]],
            if focus.is_some() { 2. } else { 1.3 },
            col,
            0.,
        );
    }
    f.rect([left, axis_y, v[2], body_top - axis_y], color(PAPER, 1.));
    let mut last = left - 100.;
    for (i, d) in MAP.days.iter().enumerate() {
        let x = px(d.x);
        if x < left
            || x > 1230.
            || x < last + 84.
            || (seam > left && seam < 1250. && (x - seam).abs() < 82.)
        {
            continue;
        }
        label(
            f,
            format!("tl-day-{i}"),
            &d.name,
            [x + 2., axis_y + 3., 85., 22.],
            12.,
            ink(QUIET),
        );
        last = x;
    }
    if seam >= left && seam < 1270. {
        hit(
            buttons,
            [seam, axis_y, 85., 24.],
            v,
            Control::Focus(MAP.after_start),
        );
        label(
            f,
            "tl-macro-After Story",
            "After Story",
            [seam + 4., axis_y + 2., 90., 23.],
            13.,
            ink(ACTIVE),
        );
    }
    f.rect([left, body_top - 1., v[2], 1.], color(RULE, 1.));
}
