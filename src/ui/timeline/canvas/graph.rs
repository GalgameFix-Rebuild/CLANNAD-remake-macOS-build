use super::*;

type Pt = [f32; 2];
pub(super) fn line(f: &mut Frame, a: Pt, b: Pt, width: f32, tint: [f32; 4]) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    if len < 0.05 {
        return;
    }
    if a[0].min(b[0]) > 1290.
        || a[0].max(b[0]) < -10.
        || a[1].min(b[1]) > 730.
        || a[1].max(b[1]) < -10.
    {
        return;
    }
    f.rect([a[0], a[1] - width / 2., len + 0.35, width], tint);
    let q = f.quads.last_mut().unwrap();
    q.rotation = dy.atan2(dx);
    q.pivot = a;
}
pub(super) fn curve(f: &mut Frame, a: Pt, b: Pt, width: f32, tint: [f32; 4], lift: f32) {
    if (a[1] - b[1]).abs() < 0.3 && lift == 0. {
        line(f, a, b, width, tint);
        return;
    }
    let mid = (a[0] + b[0]) / 2.;
    let samples = (((b[0] - a[0]).abs() + (b[1] - a[1]).abs()) / 12.).clamp(5., 24.) as usize;
    let mut prev = a;
    for k in 1..=samples {
        let t = k as f32 / samples as f32;
        let u = 1. - t;
        let p = [
            u * u * u * a[0] + 3. * u * t * mid + t * t * t * b[0],
            u * u * (1. + 2. * t) * a[1] + t * t * (3. - 2. * t) * b[1] + 3. * u * t * lift,
        ];
        line(f, prev, p, width, tint);
        prev = p;
    }
}
fn rounded(f: &mut Frame, points: &[Pt], width: f32, tint: [f32; 4], radius: f32) {
    let mut last = points[0];
    for abc in points.windows(3) {
        let [a, b, c] = [abc[0], abc[1], abc[2]];
        let ab = (a[0] - b[0]).hypot(a[1] - b[1]);
        let bc = (c[0] - b[0]).hypot(c[1] - b[1]);
        if ab < 0.1 || bc < 0.1 {
            continue;
        }
        let r = radius.min(ab / 2.).min(bc / 2.);
        let start = std::array::from_fn(|i| b[i] + (a[i] - b[i]) * r / ab);
        let end: Pt = std::array::from_fn(|i| b[i] + (c[i] - b[i]) * r / bc);
        line(f, last, start, width, tint);
        last = start;
        for j in 1..=5 {
            let t = j as f32 / 5.;
            let u = 1. - t;
            let p = std::array::from_fn(|i| u * u * start[i] + 2. * u * t * b[i] + t * t * end[i]);
            line(f, last, p, width, tint);
            last = p;
        }
    }
    line(f, last, *points.last().unwrap(), width, tint);
}
fn at(s: &Timeline, x: f32, y: f32) -> Pt {
    [s.x + x * s.zoom, s.y + y * s.zoom]
}
fn in_view(a: Pt, b: Pt, v: Rect, pad: f32) -> bool {
    a[0].max(b[0]) >= v[0] - pad
        && a[0].min(b[0]) <= v[0] + v[2] + pad
        && a[1].max(b[1]) >= v[1] - pad
        && a[1].min(b[1]) <= v[1] + v[3] + pad
}
fn track_color(s: &Timeline, e: &catalog::Edge, marked: Option<[u8; 3]>) -> ([f32; 4], f32) {
    let ra = &MAP.routes[MAP.route_ids[e.from]];
    let rb = &MAP.routes[MAP.route_ids[e.to]];
    let saved = s.active_edges.contains(&(e.from, e.to));
    let cross = MAP.route_ids[e.from] != MAP.route_ids[e.to];
    let tone = marked.or(e.ink).unwrap_or(if saved {
        ACTIVE
    } else if rb.rank == 0 && cross {
        ra.ink
    } else {
        rb.ink
    });
    let alpha = if marked.is_some() {
        1.
    } else if s.trace.origin.is_some()
        || !MAP.on_route(e.from, s.browsing)
        || !MAP.on_route(e.to, s.browsing)
    {
        0.15
    } else if saved {
        0.96
    } else if cross || e.option.is_some() {
        0.85
    } else {
        0.65
    };
    (
        color(tone, alpha),
        if marked.is_some() {
            4.5
        } else if cross || saved {
            3.6
        } else {
            2.7
        },
    )
}
fn draw_paths(f: &mut Frame, s: &Timeline, v: Rect) {
    let trace = &s.trace;
    for marked in [false, true] {
        if marked && trace.origin.is_none() {
            break;
        }
        if s.zoom < 0.64 {
            for bundle in &MAP.connections {
                let a = &MAP.stops[bundle.from];
                let b = &MAP.stops[bundle.to];
                let p = at(s, a.x, a.y);
                let q = at(s, b.x, b.y);
                if !in_view(p, q, v, 24.) {
                    continue;
                }
                let mut available = bundle.edges.iter().copied().filter(|&k| {
                    let e = &MAP.edges[k];
                    s.visible[e.from] && s.visible[e.to] && !s.folded.contains(&e.from)
                });
                let Some(first) = available.next() else {
                    continue;
                };
                let key = std::iter::once(first)
                    .chain(available)
                    .find(|k| trace.edges.contains_key(k));
                if marked != key.is_some() {
                    continue;
                }
                let e = &MAP.edges[key.unwrap_or(first)];
                let distant = b.x - a.x > catalog::COLUMN * 4. || b.x <= a.x;
                let inspected = s.selected == Some(e.from) || s.selected == Some(e.to);
                if distant
                    && !marked
                    && !inspected
                    && s.browsing.is_none()
                    && !(MAP.route_ids[e.from] != MAP.route_ids[e.to]
                        && contains(v, (p[0], p[1]))
                        && contains(v, (q[0], q[1])))
                {
                    continue;
                }
                let (t, w) = track_color(s, e, key.and_then(|k| trace.edges.get(&k).copied()));
                let lift = if distant && a.y == b.y {
                    if a.y < 0. { -14. } else { 14. }
                } else {
                    0.
                };
                curve(f, p, q, w, t, lift);
            }
        } else {
            for (k, e) in MAP.edges.iter().enumerate() {
                if !s.visible[e.from] || !s.visible[e.to] || s.folded.contains(&e.from) {
                    continue;
                }
                let hi = trace.edges.get(&k).copied();
                if marked != hi.is_some() {
                    continue;
                }
                let a = e.points[0];
                let b = *e.points.last().unwrap();
                let p = at(s, a[0], a[1]);
                let q = at(s, b[0], b[1]);
                if p[0].max(q[0]) < v[0] - 45. || p[0].min(q[0]) > 1280. + 45. {
                    continue;
                }
                if e.points.iter().all(|p| s.y + p[1] * s.zoom < v[1] - 24.)
                    || e.points
                        .iter()
                        .all(|p| s.y + p[1] * s.zoom > v[1] + v[3] + 24.)
                {
                    continue;
                }
                let (t, w) = track_color(s, e, hi);
                let distant =
                    b[0] - a[0] > catalog::COLUMN * 4. || (a[1] - b[1]).abs() > 800. || b[0] < a[0];
                let rail = if MAP.routes[MAP.route_ids[e.to]].rank == 0 {
                    MAP.route_ids[e.from]
                } else {
                    MAP.route_ids[e.to]
                };
                if distant
                    && !marked
                    && ![Some(e.from), Some(e.to)].contains(&s.selected)
                    && !s.active_edges.contains(&(e.from, e.to))
                    && !(MAP.route_ids[e.from] != MAP.route_ids[e.to]
                        && (s.browsing == Some(rail)
                            || contains(v, (p[0], p[1])) && contains(v, (q[0], q[1]))))
                {
                    for (end, sign) in [(p, 1.), (q, -1.)] {
                        for (a, b) in [(0., 11.), (15., 17.), (20., 22.)] {
                            line(
                                f,
                                [end[0] + sign * a, end[1]],
                                [end[0] + sign * b, end[1]],
                                w,
                                t,
                            );
                        }
                    }
                } else if e.adjacent {
                    if marked {
                        curve(f, p, q, w + 3., color(PANEL, 1.), 0.);
                    }
                    curve(f, p, q, w, t, 0.);
                } else {
                    let pts: Vec<_> = e.points.iter().map(|p| at(s, p[0], p[1])).collect();
                    if marked {
                        rounded(f, &pts, w + 3., color(PANEL, 1.), 24. * s.zoom);
                    }
                    rounded(f, &pts, w, t, 24. * s.zoom);
                }
            }
        }
    }
}
fn draw_card(
    f: &mut Frame,
    buttons: &mut Vec<Button>,
    engine: &Engine,
    s: &Timeline,
    i: usize,
    r: Rect,
    v: Rect,
) {
    let n = &MAP.nodes[i];
    let p = &MAP.points[i];
    let route = &MAP.routes[MAP.route_ids[i]];
    let [x, y, w, h] = r;
    let z = s.zoom;
    let dot = w <= 14.;
    let detail = z >= 0.64;
    let source = s.trace.origin.is_some_and(|o| o.node() == i);
    let trace = s.trace.nodes.get(&i).copied();
    let faded = if s.trace.origin.is_some() {
        trace.is_none()
    } else {
        !MAP.on_route(i, s.browsing)
    };
    let tone = trace.unwrap_or(route.ink);
    let border = if source {
        Some((3., TEXT))
    } else if let Some(t) = trace {
        Some((2., t))
    } else if i == s.current {
        Some((2., ACTIVE))
    } else if Some(i) == s.selected {
        Some((2., SAKURA))
    } else {
        None
    };
    hit(buttons, r, v, Control::Pick(i));
    if dot {
        let a = [x + 3., y + 3., 8., 8.];
        if let Some((w, c)) = border {
            outline(f, a, w, c);
        }
        f.rect(a, color(tone, if faded { 0.30 } else { 1. }));
        if !p.rows.is_empty() {
            let q = f.quads.last_mut().unwrap();
            q.rotation = 0.7854;
            q.pivot = [x + 7., y + 7.];
        }
        return;
    }
    let first = f.text.len();
    outline(
        f,
        r,
        border.map_or(1., |a| a.0),
        border.map_or(mix(tone, PANEL, 0.40), |a| a.1),
    );
    f.rect(r, color(CARD_INK,1.));
    let choice = detail && !p.rows.is_empty();
    let title_size = if detail { (16. * z).clamp(12., 23.) } else { 12. };
    let shared_size = (11. * z).clamp(9., 16.);
    let padding = if detail { title_size * 0.18 } else { 2. };
    let shared_height = if detail && p.passage.is_some() { shared_size * 1.5 } else { 0. };
    // Full cards give the still all space left after the displayed lines of text.
    let image_h = if choice {
        HEADER * z
    } else if detail {
        h - title_size * 1.5 - padding * 2. - shared_height
    } else {
        h * 0.60
    };
    still(f, engine, s, i, [x, y, w, image_h]);
    let spine = if route.after { "主线" } else { "共通线" };
    let name = if !p.returns.is_empty() {
        format!("汇回{spine}")
    } else if !p.enters.is_empty() {
        format!("分入{}", route.name)
    } else if p.passage.is_some() && route.rank == 0 {
        "多线共通".into()
    } else {
        route.name.clone()
    };
    let tag = if !p.rows.is_empty() {
        format!("{name} · 选择")
    } else {
        name
    };
    let tag_size = (11. * z).clamp(10., 15.);
    let tag_w = (tag.chars().count() as f32 * tag_size + 8.).min(w);
    f.rect(
        [x, y, tag_w, tag_size * 1.5],
        color(mix(tone, PANEL, 0.82), 1.),
    );
    label(
        f,
        format!("tl-line-{i}"),
        &short(&tag, tag_w - 3., tag_size),
        [x + 3., y, tag_w - 3., tag_size * 1.55],
        tag_size,
        ink(mix(TEXT, tone, 0.4)),
    );
    if choice {
        let fs = (15. * z).clamp(11., 22.);
        let band = fs * 1.6;
        f.rect([x, y + image_h - band, w, band], color(PANEL, 0.92));
        label(
            f,
            format!("tl-question-{i}"),
            &short(caption(&n.title), w - 10., fs),
            [x + 4., y + image_h - band, w - 8., band],
            fs,
            [255; 4],
        );
        for (j, row) in p.rows.iter().enumerate() {
            let y = y + image_h + j as f32 * ROW * z;
            let rect = [x, y, w, ROW * z];
            let on = s.trace.origin == Some(Origin::Answer(i, j));
            if on {
                f.rect(rect, color(mix(PANEL, row.ink, 0.17), 1.));
            }
            f.rect([x, y, 3., ROW * z], color(row.ink, 1.));
            f.rect([x + 3., y, w - 3., 1.], color(RULE, 1.));
            label(
                f,
                format!("tl-answer-{i}-{j}"),
                &short(&n.options[row.option].text, w - 18., fs),
                [x + 8., y + 1., w - 17., ROW * z * 0.55],
                fs,
                ink(TEXT),
            );
            let dest = match row.targets.as_slice() {
                [] => "无后续场景".into(),
                [a] => caption(&MAP.nodes[*a].title).to_owned(),
                many => {
                    let mut names = Vec::new();
                    for &t in many {
                        let name = MAP.routes[MAP.route_ids[t]].name.as_str();
                        if !names.contains(&name) {
                            names.push(name);
                        }
                    }
                    format!("{} · {} 个剧情入口", names.join(" / "), many.len())
                }
            };
            let small = (12. * z).clamp(9., 16.);
            label(
                f,
                format!("tl-dest-{i}-{j}"),
                &short(&dest, w - 18., small),
                [x + 8., y + ROW * z * 0.53, w - 17., ROW * z * 0.46],
                small,
                ink(QUIET),
            );
            f.rect(
                [x + w - 4., y + ROW * z * 0.5 - 2., 5., 5.],
                color(row.ink, 1.),
            );
            hit(buttons, rect, v, Control::Answer(i, j));
        }
        let fold = [x + w - 19., y + 2., 17., 17.];
        f.rect(fold, color(ACTIVE, 1.));
        label(
            f,
            format!("tl-fold-{i}"),
            if s.folded.contains(&i) { "+" } else { "−" },
            [fold[0] + 3., fold[1] - 1., 15., 18.],
            13.,
            ink(PANEL),
        );
        hit(buttons, fold, v, Control::Fold(i));
    } else {
        let title = if !p.rows.is_empty() {
            p.rows
                .iter()
                .map(|r| n.options[r.option].text.as_str())
                .collect::<Vec<_>>()
                .join(" / ")
        } else {
            caption(&n.title).into()
        };
        label(
            f,
            format!("tl-card-{}", n.id),
            &short(&title, w - 8., title_size),
            [x + 4., y + image_h + padding, w - 8., h - image_h - padding - shared_height],
            title_size,
            ink(TEXT),
        );
        if detail && let Some(k) = p.passage {
            let part = &MAP.passages[k];
            let (count, relation) = if part.together.len() > 1 {
                (part.together.len(), "共用")
            } else if part.incoming.len() > 1 {
                (part.incoming.len(), "汇入")
            } else {
                (part.outgoing.len(), "分出")
            };
            label(
                f,
                format!("tl-shared-{i}"),
                &format!("{count} 条路线{relation}"),
                [x + 5., y + h - padding - shared_height, w - 10., shared_height],
                shared_size,
                ink(QUIET),
            );
        }
    }
    if faded {
        f.rect(r, color(PANEL, 0.62));
        for t in &mut f.text[first..] {
            t.color[3] = 112;
        }
    }
}
pub(super) fn draw(
    f: &mut Frame,
    buttons: &mut Vec<Button>,
    engine: &Engine,
    s: &mut Timeline,
    v: Rect,
) {
    let z = s.zoom;
    let mut label_drawn = false;
    for &(a, b, route) in &MAP.spines {
        let x = (s.x + (a - CARD / 2.) * z).max(v[0]);
        let end = (s.x + (b + CARD / 2.) * z).min(1280.);
        if end > x {
            let h = (36. * z).clamp(7., 30.);
            if !label_drawn
                && end - x > 64.
                && s.y - h / 2. > v[1] + 32.
                && s.y - h / 2. < s.bottom()
            {
                let label_y = s.y - h / 2. - 18.;
                f.rect([x + 6., label_y, 52., 18.], color(PANEL, 0.96));
                label(
                    f,
                    "tl-spine",
                    &MAP.routes[route].name,
                    [x + 10., label_y, 48., 18.],
                    11.,
                    ink([229,189,133]),
                );
                label_drawn = true;
            }
            f.rect([x, s.y - h / 2., end - x, h], color([177, 139, 81], 0.12));
        }
    }
    draw_paths(f, s, v);
    let mut cards = Vec::new();
    if z >= 0.64 {
        for (i, p) in MAP.points.iter().enumerate() {
            if !s.visible[i] {
                continue;
            }
            let [x, y] = at(s, p.x, p.y);
            let (w, h) = dimensions(i, z, false);
            let r = [x - w / 2., y - h / 2., w, h];
            if overlaps(r, v) {
                cards.push((i, r));
            }
        }
    } else {
        let mut candidates = Vec::new();
        for stop in &MAP.stops {
            let [x, y] = at(s, stop.x, stop.y);
            if x < v[0] - 72. || x > 1352. || y < v[1] - 40. || y > v[1] + v[3] + 40. {
                continue;
            }
            let Some(first) = stop.nodes.iter().copied().find(|&i| s.visible[i]) else {
                continue;
            };
            let held = s
                .anchor
                .filter(|(n, _)| stop.nodes.contains(n) && s.visible[*n]);
            let base = held
                .map(|a| a.0)
                .or(s
                    .selected
                    .filter(|n| stop.nodes.contains(n) && s.visible[*n]))
                .unwrap_or(if stop.nodes.contains(&s.current) && s.visible[s.current] {
                    s.current
                } else {
                    first
                });
            let origin = s.trace.origin.map(Origin::node);
            let i = origin
                .filter(|n| stop.nodes.contains(n) && s.visible[*n])
                .or_else(|| {
                    stop.nodes
                        .iter()
                        .copied()
                        .find(|i| s.visible[*i] && s.trace.nodes.contains_key(i))
                })
                .unwrap_or(base);
            let p = &MAP.points[base];
            let weight = if held.is_some() {
                14
            } else if Some(base) == s.selected {
                12
            } else if base == s.current {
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
            candidates.push((weight, x, y, i, held));
        }
        candidates.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.total_cmp(&b.1)));
        let mut samples = Vec::<(f32, f32, usize)>::new();
        for (weight, x, y, i, held) in candidates {
            let (w, h) = dimensions(i, z, false);
            let route = MAP.route_ids[i];
            let free = x - w / 2. >= v[0]
                && x + w / 2. <= 1280.
                && y - h / 2. >= v[1]
                && y + h / 2. <= v[1] + v[3]
                && samples.iter().all(|&(sx, sy, sr)| {
                    (sy - y).abs() > h + 8.
                        || (sx - x).abs()
                            > w * (if sr == route && weight <= 5 { 1.9 } else { 1. }) + 8.
                });
            let sample = held.map_or(free, |(_, dot)| !dot);
            let (w, h) = if sample {
                samples.push((x, y, route));
                (w, h)
            } else {
                (14., 14.)
            };
            cards.push((i, [x - w / 2., y - h / 2., w, h]));
        }
    }
    for &(i, r) in &cards {
        draw_card(f, buttons, engine, s, i, r, v);
        if i == s.current {
            let marker = [r[0] + r[2] / 2. - 38., r[1] - 23., 76., 21.];
            f.rect(marker, color(ACTIVE, 1.));
            label(
                f,
                "tl-current",
                if s.journal.resume.is_some() || s.current != MAP.start {
                    "当前位置"
                } else {
                    "故事起点"
                },
                [marker[0] + 8., marker[1], 66., 21.],
                13.,
                ink(PANEL),
            );
            hit(buttons, marker, v, Control::Pick(i));
        }
    }
    s.cards = cards;
}
