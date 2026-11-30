use super::*;
use crate::ui::settings_design::color;

mod atlas;
mod graph;
mod panels;
const PANEL: [u8; 3] = [39, 45, 60];
const CARD_INK: [u8; 3] = [48, 55, 71];
const ACTIVE: [u8; 3] = [200, 217, 235];
const RULE: [u8; 3] = [76, 82, 99];
const PAPER: [u8; 3] = [242, 241, 231];
const PAPER_INK: [u8; 3] = [40, 68, 56];
const TEXT: [u8; 3] = [244, 239, 231];
const QUIET: [u8; 3] = [196, 197, 209];
const SAKURA: [u8; 3] = [242, 168, 194];
const CARD: f32 = 222.;
const HEADER: f32 = 68.;
const ROW: f32 = 42.;

// The footer uses 14 px Noto Serif. Reserve space for three fullwidth characters,
// two spaces and the digits in the count. Painting and hit-testing share this rect.
pub(super) fn node_word_rect() -> Rect {
    let digits = MAP.nodes.len().max(1).ilog10() + 1;
    [16. + 50. + 8. * digits as f32, 687., 28., 25.]
}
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
    let t = f.text.last_mut().unwrap();
    t.clip = Some(r);
    t.set_fixed_font(crate::ui::extras::SERIF);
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
    if active {
        f.rect(r, color(CARD_INK, 1.));
        f.rect([x, y + h - 2., w, 2.], color(ACTIVE, 1.));
    }
    f.styled_text(
        key,
        name,
        [x, y + (h - 24.) * 0.5, w, 25.],
        16.,
        ink(if !enabled {
            [136, 142, 156]
        } else if active {
            ACTIVE
        } else {
            TEXT
        }),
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
    let start = f.quads.len();
    let definition = &MAP.nodes[i];
    if let Some(v) = s.bookmarks.get(&i).map(|&j| &s.journal.visits[j])
        && let Some(node) = engine.node_by_id(&v.message)
    {
        f.quads.extend(picture(node, v, r));
    } else if let Some(node) = engine.node_by_id(&definition.entry_message) {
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
    if s.zoom < 0.64 && !s.library {
        for quad in &mut f.quads[start..] {
            quad.thumbnail = quad.texture != 0;
        }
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
    f.vertical_gradient(r, color([37, 50, 71], 1.), color([64, 61, 82], 1.));
    f.horizontal_gradient(r, color([63, 46, 68], 0.), color([100, 68, 89], 0.24));
    let phase = if motion {
        (time / 32. * std::f32::consts::PI).cos()
    } else {
        0.
    };
    f.glow(
        [
            x + w * (0.12 + 0.035 * phase),
            y + h * 0.62,
            w * 1.5,
            h * 0.70,
        ],
        color([189, 131, 156], 0.14),
        false,
    );
    for (sx, sy, sz, delay, period) in [
        (0.07, 0.46, 1.7, 4., 6.7),
        (0.19, 0.17, 3., 1., 5.5),
        (0.23, 0.32, 1.5, 7., 6.7),
        (0.37, 0.73, 2., 3., 7.4),
        (0.51, 0.26, 1.5, 8., 6.7),
        (0.64, 0.58, 2., 2., 5.9),
        (0.77, 0.22, 3., 5., 7.1),
        (0.82, 0.4, 1.5, 3., 6.7),
        (0.94, 0.62, 2., 6., 6.7),
    ] {
        let alpha = if motion {
            0.54 + 0.32 * ((time + delay) * std::f32::consts::PI / period).sin()
        } else {
            0.58
        };
        let c = color([244, 233, 215], alpha);
        let (cx, cy) = (x + w * sx, y + 41. + (h * 0.24).min(155.) * sy);
        f.glow([cx - sz / 2., cy - sz / 2., sz, sz], c, false);
        if sz > 2. {
            f.rect([cx - 3., cy - 0.5, 6., 1.], c);
            f.rect([cx - 0.5, cy - 3., 1., 6.], c);
        }
    }
    f.image(
        [1248. - 126., y + h - 43., 126., 28.875],
        crate::render::TITLE_WORDMARK_TEXTURE,
        0.72,
    );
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
            color([208, 167, 189], if overview { 0.16 } else { 0.40 }),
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
        if s.screen_x(MAP.boundary) < s.left() {
            s.book(true);
        } else if s.screen_x(MAP.boundary) > 1280. {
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
        if s.mini_visible() {
            let r = s.mini_panel();
            let plot = s.mini_plot();
            let seam = MAP.project(MAP.boundary, 0., false) / MAP.width * plot[2];
            f.rect(r, color(PANEL, 1.));
            outline(f, r, 1., RULE);
            label(
                f,
                "tl-mini-school",
                "学园篇",
                [plot[0], r[1] + 1., seam, 17.],
                11.,
                ink(QUIET),
            );
            label(
                f,
                "tl-mini-after",
                "After Story",
                [plot[0] + seam + 4., r[1] + 1., 90., 17.],
                11.,
                ink(QUIET),
            );
            f.rect(plot, color([34, 40, 56], 1.));
            f.image(
                plot,
                crate::render::TIMELINE_NAV_TEXTURE + s.mini_mode(),
                1.,
            );
            f.rect([plot[0] + seam, plot[1], 1., plot[3]], color(QUIET, 0.35));
            let range = s.mini_frame();
            f.rect(range, color([255, 217, 155], 0.17));
            outline(f, range, 1., [255, 226, 171]);
            hit(&mut self.buttons, r, viewport, Control::Blank);
        }
        panels::directory(f, &mut self.buttons, s);
        f.rect([s.left(), 64., viewport[2], 40.], color(PANEL, 1.));
        f.rect([s.left(), 103., viewport[2], 1.], color(RULE, 1.));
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
        f.rect([x, 72., w, 27.], color(PANEL, 1.));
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
            f.rect([x + w, 72., width, 27.], color(PANEL, 1.));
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
        f.rect([0., 0., 1280., 64.], color(PAPER, 1.));
        f.rect([0., 63., 1280., 1.], color([163, 143, 100], 1.));
        f.image(
            [24., 20., 110., 25.2],
            crate::render::TITLE_WORDMARK_TEXTURE,
            0.84,
        );
        let logo = f.quads.last_mut().unwrap();
        logo.overlay_tint = color(PAPER_INK, 1.);
        logo.bottom_overlay_tint = logo.overlay_tint;
        f.rect([149., 20., 1., 25.], color([168, 176, 163], 1.));
        label(
            f,
            "tl-title",
            "剧情时间线",
            [165., 16., 156., 34.],
            20.,
            ink(PAPER_INK),
        );
        let back = [1131., 12., 138., 40.];
        let back_text = match self.navigation.last() {
            Some(View::Extras) => "← 返回特别收录",
            Some(View::Play) => "← 返回剧情",
            _ => "← 返回标题",
        };
        label(
            f,
            "tl-back",
            back_text,
            [1138., 20., 131., 28.],
            16.,
            ink(PAPER_INK),
        );
        self.buttons.push(Button {
            rect: back,
            action: Action::Timeline(Control::Exit),
        });
        let route = MAP.route(s.current);
        let current_day = &MAP.days[MAP.points[s.current].group].name;
        label(
            f,
            "tl-route",
            &format!("当前路线　{route}"),
            [349., 5., 412., 29.],
            19.,
            ink(PAPER_INK),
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
            ink([82, 103, 90]),
        );
        let percent = if z < 0.001 {
            format!("{:.2}%", 100. * z)
        } else if z < 0.01 {
            format!("{:.1}%", 100. * z)
        } else {
            format!("{:.0}%", 100. * z)
        };
        for (id, text, x, w, c, active, enabled) in [
            (
                "minus",
                "−",
                944.,
                38.,
                Control::Zoom(1. / 1.22),
                false,
                z > s.min_zoom() + f32::EPSILON,
            ),
            (
                "scale",
                percent.as_str(),
                982.,
                65.,
                Control::Reset,
                false,
                true,
            ),
            ("plus", "+", 1045., 38., Control::Zoom(1.22), false, z < 2.),
            (
                "fit",
                "全图",
                1085.,
                54.,
                Control::Fit,
                !s.library && !s.mini_visible(),
                true,
            ),
            (
                "locate",
                "定位当前路线",
                1141.,
                128.,
                Control::Locate,
                false,
                true,
            ),
        ] {
            control(
                f,
                &mut self.buttons,
                id,
                text,
                [x, 68., w, 30.],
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
        f.rect([0., 680., 1280., 40.], color(PANEL, 1.));
        f.rect([0., 680., 1280., 1.], color(RULE, 1.));
        let word = node_word_rect();
        label(f, "tl-count", &format!("全部 {} 个", MAP.nodes.len()),
              [16., word[1], word[0] - 16., word[3]], 14., ink(QUIET));
        label(f, "tl-node-word", "节点", word, 14., ink(QUIET));
        label(f, "tl-visited", &format!("　·　已走过 {}", s.bookmarks.len()),
              [word[0] + word[2], word[1], 240., word[3]], 14., ink(QUIET));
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
        let origin = hovering.or(pinned).or_else(|| {
            (!s.dragged
                && !s.library
                && z >= 0.085
                && s.browsing.is_none()
                && s.selected == Some(s.current)
                && s.cards.iter().any(|(i, _)| *i == s.current))
            .then_some(Origin::Node(s.current))
        });
        s.trace.set(origin);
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
