use super::*;

pub(super) fn directory(f: &mut Frame, b: &mut Vec<Button>, s: &Timeline) {
    if !s.directory {
        return;
    }
    let w = s.left();
    f.rect([0., 64., w, s.bottom() - 64.], color(PANEL, 1.));
    f.rect([w - 1., 64., 1., s.bottom() - 64.], color(RULE, 1.));
    label(
        f,
        "tl-dir-title",
        "故事线",
        [12., 75., 95., 32.],
        19.,
        ink(TEXT),
    );
    control(
        f,
        b,
        "tl-hide-directory",
        "‹",
        [w - 34., 75., 25., 26.],
        Control::Directory,
        false,
        true,
    );
    control(
        f,
        b,
        "tl-all",
        "全部路线",
        [10., 111., w - 21., 30.],
        Control::Route(None),
        s.browsing.is_none(),
        true,
    );
    label(
        f,
        "tl-book",
        if s.after { "After Story" } else { "学园篇" },
        [14., 149., w - 21., 24.],
        13.,
        ink(QUIET),
    );
    let area = [0., 175., w, s.bottom() - 175.];
    let row = s.directory_row();
    for (j, &id) in MAP.directory[s.after as usize].iter().enumerate() {
        let route = &MAP.routes[id];
        let y = 175. + j as f32 * row - s.directory_offset;
        let r = [7., y, w - 16., row];
        let Some(clip) = intersect(area, r) else {
            continue;
        };
        if s.browsing == Some(id) {
            f.rect(clip, color(mix(PANEL, route.ink, 0.14), 1.));
        }
        if route.rank == 0 {
            for edge in [y, y + row - 1.] {
                if edge >= area[1] && edge < s.bottom() {
                    f.rect([8., edge, w - 17., 1.], color([85, 79, 78], 1.));
                }
            }
        }
        if y + row * 0.5 >= area[1] && y + row * 0.5 < s.bottom() {
            f.rect([14., y + row * 0.5 - 1.5, 12., 3.], color(route.ink, 1.));
        }
        label(
            f,
            format!("tl-dir-{id}"),
            &route.name,
            [32., y + 4., w - 40., 24.],
            14.,
            ink(if route.rank == 0 { route.ink } else { TEXT }),
        );
        f.text.last_mut().unwrap().clip = Some(clip);
        if id == MAP.route_ids[s.current] {
            label(
                f,
                "tl-dir-current",
                "当前",
                [w - 38., y + 6., 33., 20.],
                11.,
                ink(ACTIVE),
            );
            f.text.last_mut().unwrap().clip = Some(clip);
        }
        hit(b, r, area, Control::Route(Some(id)));
    }
    let total = s.directory_height();
    if total > area[3] {
        let thumb = area[3] * area[3] / total;
        f.rect(
            [
                w - 5.,
                175. + s.directory_offset / total * area[3],
                2.,
                thumb,
            ],
            color(RULE, 1.),
        );
    }
}

pub(super) fn library(
    f: &mut Frame,
    b: &mut Vec<Button>,
    engine: &Engine,
    s: &mut Timeline,
    v: Rect,
) {
    let top = v[1] + 49.;
    let clip = [v[0], top, v[2], s.bottom() - top];
    let cols = ((v[2] - 20.) / 300.).floor().max(1.) as usize;
    let pitch = (v[2] - 28.) / cols as f32;
    let mut y = top + 6. - s.library_scroll;
    let mut col = 0;
    let mut day = None;
    for (j, section) in MAP.sections.iter().enumerate() {
        let parts: Vec<_> = section
            .parts
            .iter()
            .map(|&k| &MAP.passages[k])
            .filter(|p| MAP.on_route(p.nodes[0], s.browsing))
            .collect();
        let Some(&part) = parts.first() else {
            continue;
        };
        let first = part.nodes[0];
        let group = MAP.points[first].group;
        if day != Some(group) {
            if col != 0 {
                y += 114.;
                col = 0;
            }
            if y >= top - 3. && y < s.bottom() {
                label(
                    f,
                    format!("tl-group-{group}"),
                    &MAP.days[group].name,
                    [v[0] + 14., y, v[2] - 24., 29.],
                    18.,
                    ink(TEXT),
                );
            }
            y += 32.;
            day = Some(group);
        }
        let r = [v[0] + 14. + col as f32 * pitch, y, pitch - 9., 104.];
        col += 1;
        if col == cols {
            col = 0;
            y += 114.;
        }
        if !overlaps(r, clip) {
            continue;
        }
        let [x, y, w, h] = r;
        f.rect(r, color(PANEL, 1.));
        outline(f, r, 1., RULE);
        still(f, engine, s, section.scene, [x, y, 90., h]);
        let fs = 15.;
        label(
            f,
            format!("tl-lib-{j}"),
            &short(caption(&MAP.nodes[section.scene].title), w - 106., fs),
            [x + 97., y + 7., w - 101., 26.],
            fs,
            ink(TEXT),
        );
        let mut groups: [Vec<usize>; 3] = Default::default();
        for part in &parts {
            for (group, ids) in [
                (0, part.together.clone()),
                (1, part.incoming.iter().map(|&n| MAP.route_ids[n]).collect()),
                (2, part.outgoing.iter().map(|&n| MAP.route_ids[n]).collect()),
            ] {
                for id in ids {
                    if !groups[group].contains(&id)
                        && (group == 0
                            || part.together.is_empty()
                            || MAP.route_ids[part.nodes[0]] != id)
                    {
                        groups[group].push(id);
                    }
                }
            }
        }
        let count = if parts.len() > 1 {
            format!("{} 个共通入口", parts.len())
        } else if part.nodes.len() > 1 {
            format!("{} 个连续节点", part.nodes.len())
        } else {
            String::new()
        };
        label(
            f,
            format!("tl-lib-count-{j}"),
            &count,
            [x + 97., y + 27., w - 103., 17.],
            11.,
            ink(QUIET),
        );
        let mut line_y = y + 45.;
        for (k, ids) in groups.iter().enumerate().filter(|(_, ids)| !ids.is_empty()) {
            let names = ids
                .iter()
                .map(|&id| MAP.routes[id].name.as_str())
                .collect::<Vec<_>>()
                .join("、");
            let text = format!("{}　{names}", ["共有", "汇入", "通往"][k]);
            label(
                f,
                format!("tl-lib-routes-{j}-{k}"),
                &short(&text, w - 103., 12.),
                [x + 97., line_y, w - 103., 18.],
                12.,
                ink(QUIET),
            );
            line_y += 17.;
        }
        hit(b, r, clip, Control::Passage(first));
    }
    if day.is_none() {
        label(
            f,
            "tl-empty",
            "这条故事线没有共通段落",
            [v[0] + 20., top + 12., 420., 32.],
            16.,
            ink(QUIET),
        );
    }
    s.library_height =
        (y + if col > 0 { 114. } else { 0. } + s.library_scroll + 12. - s.bottom()).max(0.);
    s.library_scroll = s.library_scroll.min(s.library_height);
}

fn detail_button(
    f: &mut Frame,
    b: &mut Vec<Button>,
    key: &str,
    name: &str,
    r: Rect,
    c: Control,
    enabled: bool,
) {
    f.rect(r, color([230, 233, 223], 1.));
    outline(f, r, 1., [184, 193, 179]);
    control(f, b, key, name, r, c, false, enabled);
    f.text.last_mut().unwrap().color = ink(if enabled { PAPER_INK } else { [108, 117, 110] });
}

pub(super) fn details(
    f: &mut Frame,
    b: &mut Vec<Button>,
    engine: &Engine,
    s: &mut Timeline,
    i: usize,
) {
    let p = &MAP.points[i];
    let y = s.bottom();
    let route = &MAP.routes[MAP.route_ids[i]];
    f.rect([0., y, 1280., 680. - y], color(PAPER, 1.));
    f.rect([0., y, 1280., 1.], color(RULE, 1.));
    still(f, engine, s, i, [17., y + 10., 144., 83.]);
    let status = if i == s.current {
        "当前位置"
    } else if s.bookmarks.contains_key(&i) {
        "已走过"
    } else {
        "未走过"
    };
    label(
        f,
        "tl-detail-meta",
        &format!(
            "{} · {} · {} · {status}",
            if route.after {
                "After Story"
            } else {
                "学园篇"
            },
            MAP.days[p.group].name,
            route.name
        ),
        [180., y + 4., 1050., 21.],
        13.,
        ink(PAPER_INK),
    );
    label(
        f,
        "tl-detail-title",
        &short(&MAP.nodes[i].title, 1060., 21.),
        [180., y + 24., 1070., 32.],
        21.,
        ink(PAPER_INK),
    );
    f.text
        .last_mut()
        .unwrap()
        .set_fixed_font(crate::ui::extras::SERIF);
    let mut links: Vec<(String, Control)> = Vec::new();
    let mut add = |prefix: &str, target: usize| {
        links.push((
            format!(
                "{prefix}{} · {}",
                MAP.routes[MAP.route_ids[target]].name,
                caption(&MAP.nodes[target].title)
            ),
            Control::Target(target),
        ));
    };
    if let Some((n, j)) = s.pinned.filter(|(n, _)| *n == i) {
        let row = &MAP.points[n].rows[j];
        for &t in &row.targets {
            add("去向 · ", t);
        }
        for &t in &row.returns {
            add("汇回 · ", t);
        }
    } else {
        for &t in &p.returns {
            add("从此汇入 · ", t);
        }
        for &t in &p.enters {
            add("分出自 · ", t);
        }
        if let Some(k) = p.passage {
            let part = &MAP.passages[k];
            for &t in &part.incoming {
                add("汇入 · ", t);
            }
            for &t in &part.outgoing {
                add("通往 · ", t);
            }
            for &t in &part.nodes {
                if t != i {
                    add("同段 · ", t);
                }
            }
            if let Some(section) = MAP.sections.iter().find(|s| s.parts.contains(&k)) {
                for &p in &section.parts {
                    if p != k {
                        add("共通入口 · ", MAP.passages[p].nodes[0]);
                    }
                }
            }
            if !part.together.is_empty() {
                let names = part
                    .together
                    .iter()
                    .map(|&r| MAP.routes[r].name.as_str())
                    .collect::<Vec<_>>()
                    .join("、");
                label(
                    f,
                    "tl-detail-shared",
                    &format!("共用 · {names}"),
                    [850., y + 4., 405., 22.],
                    13.,
                    ink(PAPER_INK),
                );
            }
        }
        for &t in &MAP.stops[p.stop].nodes {
            if t != i && s.visible[t] {
                add("同处入口 · ", t);
            }
        }
        for (j, row) in p.rows.iter().enumerate() {
            links.push((
                MAP.nodes[i].options[row.option].text.clone(),
                Control::Answer(i, j),
            ));
        }
    }
    let pages = links.len().div_ceil(4).max(1);
    s.detail_page = s.detail_page.min(pages - 1);
    for (j, (text, c)) in links.iter().skip(s.detail_page * 4).take(4).enumerate() {
        detail_button(
            f,
            b,
            &format!("tl-detail-link-{j}"),
            &short(text, 205., 16.),
            [180. + j as f32 * 224., y + 62., 218., 31.],
            c.clone(),
            true,
        );
    }
    if pages > 1 {
        detail_button(
            f,
            b,
            "tl-detail-prev",
            "‹",
            [1092., y + 62., 34., 31.],
            Control::DetailPage(-1),
            s.detail_page > 0,
        );
        label(
            f,
            "tl-detail-page",
            &format!("{} / {pages}", s.detail_page + 1),
            [1132., y + 66., 70., 25.],
            13.,
            ink([82, 103, 90]),
        );
        detail_button(
            f,
            b,
            "tl-detail-next",
            "›",
            [1208., y + 62., 34., 31.],
            Control::DetailPage(1),
            s.detail_page + 1 < pages,
        );
    }
}
