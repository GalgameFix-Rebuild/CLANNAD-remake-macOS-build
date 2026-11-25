use super::*;
use crate::ui::settings_design::color;

mod atlas;
mod graph;
mod panels;
const ACTIVE: [u8; 3] = [64, 92, 125];
const RULE: [u8; 3] = [203, 211, 215];
const PAPER: [u8; 3] = [250, 249, 246];
const TEXT: [u8; 3] = [40, 56, 75];
const QUIET: [u8; 3] = [81, 97, 114];
const SAKURA: [u8; 3] = [146, 81, 106];
const CARD: f32 = 222.;
const HEADER: f32 = 68.;
const ROW: f32 = 42.;
fn ink(c: [u8; 3]) -> [u8; 4] {
    [c[0], c[1], c[2], 255]
}
fn overlaps(a: Rect, b: Rect) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}
fn intersect(a: Rect, b: Rect) -> Option<Rect> {
    let x = a[0].max(b[0]);
    let y = a[1].max(b[1]);
    let w = (a[0] + a[2]).min(b[0] + b[2]) - x;
    let h = (a[1] + a[3]).min(b[1] + b[3]) - y;
    (w > 0. && h > 0.).then_some([x, y, w, h])
}
fn label(f: &mut Frame, key: impl Into<String>, s: &str, r: Rect, size: f32, c: [u8; 4]) {
    f.text(key, s, r, size, c);
    f.text.last_mut().unwrap().clip = Some(r);
}
fn control(
    f: &mut Frame,
    buttons: &mut Vec<Button>,
    key: &str,
    name: &str,
    r: Rect,
    c: Control,
    active: bool,
    enabled: bool,
) {
    let [x, y, w, h] = r;
    f.rect(r, color(if active { ACTIVE } else { RULE }, 1.));
    if !active {
        f.rect([x + 1., y + 1., w - 2., h - 2.], [1.; 4]);
    }
    f.styled_text(
        key,
        name,
        [x, y + (h - 24.) * 0.5, w, 25.],
        16.,
        if !enabled {
            [153, 165, 157, 255]
        } else if active {
            [255; 4]
        } else {
            INK
        },
        TextStyle {
            centered: true,
            ..Default::default()
        },
    );
    f.text.last_mut().unwrap().clip = Some(r);
    if enabled {
        buttons.push(Button {
            rect: r,
            action: Action::Timeline(c),
        });
    }
}
fn picture(
    node: &clannad_remake::story::Node,
    visit: &visits::Visit,
    rect: Rect,
) -> Vec<crate::render::Quad> {
    let stage = &visit.stage;
    let mut frame = Frame::default();
    if let Some((resource, portraits)) = &visit.preview_art {
        draw_stage(&mut frame, resource, portraits, 1.);
    } else if matches!(stage.state.resource.as_str(), "SIRO" | "KURO")
        && !matches!(node.scene, Scene::Black | Scene::White | Scene::Chapter)
    {
        draw_scene(&mut frame, node.scene, 1.);
    } else {
        let settled = stage
            .state
            .transition
            .as_ref()
            .map_or(stage.now_ms, |t| t.started_ms.saturating_add(t.duration_ms));
        return archive::scene_picture(node, &stage.state, settled, rect, 0.5);
    }
    frame
        .quads
        .into_iter()
        .filter_map(|q| archive::thumbnail_quad(q, rect, 0.5))
        .collect()
}
fn short(value: &str, width: f32, size: f32) -> String {
    let mut result = String::new();
    let mut used = 0.;
    for ch in value.chars() {
        let advance = if ch.is_ascii() { size * 0.54 } else { size };
        if used + advance > width {
            result.pop();
            result.push('…');
            return result;
        }
        used += advance;
        result.push(ch);
    }
    result
}
fn hit(buttons: &mut Vec<Button>, r: Rect, viewport: Rect, c: Control) {
    if let Some(rect) = intersect(r, viewport) {
        buttons.push(Button {
            rect,
            action: Action::Timeline(c),
        });
    }
}
fn still(f: &mut Frame, engine: &Engine, s: &Timeline, i: usize, r: Rect) {
    let definition = &MAP.nodes[i];
    if let Some(v) = s.bookmarks.get(&i).map(|&j| &s.journal.visits[j])
        && let Some(node) = engine.node_by_id(&v.message)
    {
        f.quads.extend(picture(node, v, r));
        return;
    }
    if let Some(node) = engine.node_by_id(&definition.entry_message) {
        let mut art = Frame::default();
        if node.id == "hill.00020" {
            draw_scene(&mut art, Scene::Road, 1.)
        } else if matches!(node.background.as_str(), "" | "CURRENT" | "SIRO" | "KURO")
            && node.scene != Scene::Chapter
        {
            draw_scene(&mut art, node.scene, 1.)
        } else {
            draw_stage(&mut art, &node.background, &node.portraits, 1.)
        }
        f.quads.extend(
            art.quads
                .into_iter()
                .filter_map(|q| archive::thumbnail_quad(q, r, 0.5)),
        );
    }
}

fn caption(title: &str) -> &str {
    title
        .rsplit(" · ")
        .map(str::trim)
        .find(|s| !s.is_empty())
        .unwrap_or(title)
}
fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}
fn outline(f: &mut Frame, r: Rect, t: f32, c: [u8; 3]) {
    let [x, y, w, h] = r;
    for side in [
        [x - t, y - t, w + 2. * t, t],
        [x - t, y + h, w + 2. * t, t],
        [x - t, y, t, h],
        [x + w, y, t, h],
    ] {
        f.rect(side, color(c, 1.));
    }
}
pub(super) fn dimensions(i: usize, z: f32, dot: bool) -> (f32, f32) {
    if z >= 0.64 {
        (
            CARD * z,
            if MAP.points[i].rows.is_empty() {
                132. * z
            } else {
                (HEADER + ROW * MAP.points[i].rows.len() as f32) * z
            },
        )
    } else if dot {
        (14., 14.)
    } else {
        (
            (catalog::COLUMN * z - 18.).clamp(98., 142.),
            (132. * z).clamp(52., 76.),
        )
    }
}
fn scenery(f: &mut Frame, r: Rect, time: f32, overview: bool, motion: bool) {
    let [x, y, w, h] = r;
    f.rect(r, color([244, 246, 245], 1.));
    f.image(
        r,
        crate::render::scene_texture(Scene::Uphill),
        if overview { 0.30 } else { 0.53 },
    );
    let q = f.quads.last_mut().unwrap();
    let frac = (w / h) / (16. / 9.);
    if frac < 1. {
        q.uv = [(1. - frac) * 0.5, 0., frac, 1.];
    } else {
        q.uv = [0., (1. - 1. / frac) * 0.46, 1., 1. / frac];
    }
    let stops = [
        (0., 0.15),
        (0.2, 0.72),
        (0.55, 0.84),
        (0.84, 0.55),
        (1., 0.30),
    ];
    for pair in stops.windows(2) {
        let [(a, aa), (b, bb)] = [pair[0], pair[1]];
        f.vertical_gradient(
            [x, y + a * h, w, (b - a) * h],
            color(PAPER, aa),
            color(PAPER, bb),
        );
    }
    if !motion {
        return;
    }
    for (start, offset, duration, size) in [
        (0.16, 7., 24., 7.),
        (0.32, 18., 28., 9.),
        (0.46, 1., 20., 7.),
        (0.6, 12., 23., 9.),
        (0.73, 22., 26., 8.),
        (0.87, 6., 21., 9.),
        (1.03, 15., 27., 11.),
    ] {
        let phase = ((time + offset) / duration).fract();
        let px = x + w * (start - 0.16 * phase + 0.012 * (phase * 12.).sin());
        let py = y - 8. + phase * (h + 20.);
        let turn = (time * 0.7 + offset).sin();
        let pw = size * (0.68 + 0.25 * turn);
        f.glow(
            [px - pw / 2., py - size * 0.24, pw, size * 0.48],
            color([190, 116, 148], 0.78),
            false,
        );
        let q = f.quads.last_mut().unwrap();
        q.rotation = turn;
        q.pivot = [px, py];
    }
}
impl Ui {
    pub(in crate::ui) fn draw_timeline(&mut self, f: &mut Frame) {
        let s = &mut self.timeline;
        let z = s.zoom;
        let viewport = [s.left(), 64., 1280. - s.left(), s.bottom() - 64.];
        if s.x + MAP.boundary * z < s.left() {
            s.book(true);
        } else if s.x + MAP.boundary * z > 1280. {
            s.book(false);
        }
        f.underlay_clip = Some(viewport);
        scenery(
            f,
            viewport,
            s.opened.elapsed().as_secs_f32(),
            z < 0.085,
            !self.settings.no_transition_animation,
        );
        s.cards.clear();
        hit(&mut self.buttons, viewport, viewport, Control::Blank);
        if s.library {
            panels::library(f, &mut self.buttons, &self.engine, s, viewport);
        } else if z < 0.085 {
            atlas::draw(f, &mut self.buttons, s, viewport, self.cursor);
        } else {
            graph::draw(f, &mut self.buttons, &self.engine, s, viewport);
        }
        f.begin_overlay();
        panels::directory(f, &mut self.buttons, s);
        let mut x = s.left() + 10.;
        if !s.directory {
            control(
                f,
                &mut self.buttons,
                "tl-show-directory",
                "故事线",
                [x, 72., 66., 27.],
                Control::Directory,
                false,
                true,
            );
            x += 74.;
        }
        let title = if s.library {
            "共通段落"
        } else if z < 0.085 {
            "路线总览"
        } else {
            let center = (s.left() + viewport[2] / 2. - s.x) / z;
            &MAP.days[MAP
                .days
                .partition_point(|d| d.x <= center)
                .saturating_sub(1)]
            .name
        };
        let w = 16. * title.chars().count() as f32 + 16.;
        f.rect([x, 72., w, 27.], color(PAPER, 0.96));
        label(
            f,
            "tl-day",
            title,
            [x + 5., 74., w - 5., 25.],
            15.,
            ink(TEXT),
        );
        let context = s
            .browsing
            .map(|r| MAP.routes[r].name.as_str())
            .unwrap_or("");
        let context = if s.library {
            let count = MAP
                .sections
                .iter()
                .filter(|section| {
                    section
                        .parts
                        .iter()
                        .any(|&k| MAP.on_route(MAP.passages[k].nodes[0], s.browsing))
                })
                .count();
            if context.is_empty() {
                format!("{count} 个场景")
            } else {
                format!("{context} · {count} 个场景")
            }
        } else {
            context.to_owned()
        };
        if !context.is_empty() {
            let width = context.chars().count() as f32 * 13. + 12.;
            f.rect([x + w, 72., width, 27.], color(PAPER, 0.96));
            label(
                f,
                "tl-browsing",
                &context,
                [x + w + 5., 76., width - 5., 21.],
                12.,
                ink(QUIET),
            );
            x += width;
        }
        control(
            f,
            &mut self.buttons,
            "tl-library",
            if s.library {
                "返回路线图"
            } else {
                "共通段落"
            },
            [x + w + 4., 72., 92., 27.],
            Control::Library,
            s.library,
            true,
        );
        f.rect([0., 0., 1280., 65.], color(PAPER, 1.));
        f.rect([0., 64., 1280., 1.], color(RULE, 1.));
        control(
            f,
            &mut self.buttons,
            "tl-back",
            if self.navigation.last() == Some(&View::Play) {
                "‹ 返回剧情"
            } else {
                "‹ 返回标题"
            },
            [16., 15., 112., 34.],
            Control::Exit,
            false,
            true,
        );
        label(
            f,
            "tl-title",
            "剧情时间线",
            [145., 9., 185., 48.],
            30.,
            ink(TEXT),
        );
        let title = f.text.last_mut().unwrap();
        title.set_fixed_font(crate::ui::extras::SERIF);
        title.style.weight = glyphon::Weight::SEMIBOLD;
        f.rect([334., 11., 3., 43.], color(ACTIVE, 1.));
        let route = MAP.route(s.current);
        let current_day = &MAP.days[MAP.points[s.current].group].name;
        label(
            f,
            "tl-route",
            &format!("当前路线　{route}"),
            [349., 5., 412., 29.],
            19.,
            ink(ACTIVE),
        );
        let section = self
            .engine
            .node_by_id(&MAP.nodes[s.current].entry_message)
            .and_then(|n| self.archive.scene_title(n))
            .unwrap_or(&MAP.nodes[s.current].title);
        let context = if let Some(answer) = &s.current_choice {
            format!("{current_day} · {section} · 上次选择「{answer}」")
        } else {
            format!("{current_day} · {section}")
        };
        label(
            f,
            "tl-position",
            &short(&context, 396., 13.),
            [349., 35., 408., 23.],
            13.,
            MUTED,
        );
        let percent = if z < 0.01 {
            format!("{:.1}%", 100. * z)
        } else {
            format!("{:.0}%", 100. * z)
        };
        for (id, text, x, w, c, active, enabled) in [
            (
                "minus",
                "−",
                766.,
                38.,
                Control::Zoom(1. / 1.22),
                false,
                z > s.min_zoom() + f32::EPSILON,
            ),
            (
                "scale",
                percent.as_str(),
                810.,
                65.,
                Control::Reset,
                false,
                true,
            ),
            ("plus", "+", 881., 38., Control::Zoom(1.22), false, z < 2.),
            ("fit", "全图", 931., 75., Control::Fit, false, true),
            (
                "locate",
                "定位当前路线",
                1025.,
                229.,
                Control::Locate,
                true,
                true,
            ),
        ] {
            control(
                f,
                &mut self.buttons,
                id,
                text,
                [x, 15., w, 34.],
                c,
                active,
                enabled && (!s.library || id == "fit" || id == "locate"),
            );
        }

        if s.details
            && let Some(i) = s.selected
        {
            panels::details(f, &mut self.buttons, &self.engine, s, i);
        }
        f.rect([0., 680., 1280., 40.], color(PAPER, 1.));
        f.rect([0., 680., 1280., 1.], color(RULE, 1.));
        label(
            f,
            "tl-count",
            &format!(
                "全部 {} 个节点　·　已走过 {}",
                MAP.nodes.len(),
                s.bookmarks.len()
            ),
            [16., 687., 410., 25.],
            14.,
            ink(QUIET),
        );
        let hovering = if s.dragged || s.library || z < 0.085 {
            None
        } else {
            self.buttons
                .iter()
                .rev()
                .find(|b| contains(b.rect, self.cursor))
                .and_then(|b| match &b.action {
                    Action::Timeline(c) => Origin::from_control(c),
                    _ => None,
                })
        };
        let pinned = s
            .pinned
            .filter(|_| s.details && !s.library && z >= 0.085)
            .map(|(n, r)| Origin::Answer(n, r));
        s.trace.set(hovering.or(pinned));
        if matches!(s.trace.origin, Some(Origin::Node(_))) {
            if s.trace.edges.is_empty() {
                label(
                    f,
                    "tl-alone",
                    "此处没有无条件相连的剧情",
                    [1020., 687., 250., 25.],
                    14.,
                    ink(QUIET),
                );
            } else {
                for (k, text, x, tone) in [
                    ("before", "必经此处的前序", 970., trace::BEFORE),
                    ("after", "从此必达的后续", 1120., trace::AFTER),
                ] {
                    f.rect([x, 699., 14., 3.], color(tone, 1.));
                    label(f, k, text, [x + 19., 687., 134., 27.], 14., ink(tone));
                }
            }
        } else {
            label(
                f,
                "tl-hints",
                "单击查看　双击进入剧情　按住拖动　滚轮缩放　Esc 返回",
                [785., 687., 483., 26.],
                14.,
                ink(QUIET),
            );
        }
    }
}
