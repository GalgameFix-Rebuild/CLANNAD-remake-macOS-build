//! Native presentation for the settings design, sharing the real preferences and audio paths.
use super::BindingAction;
use super::settings::{SETTINGS_TABS, SettingChange, TAB_RAIL};
use super::settings_input::{ResetScope, SLIDER_END_INSET, SliderHit, SliderTarget};
use super::{Action, Button, Frame, Rect, Ui, View, contains};
use crate::audio::{PreviewMix, VOICE_CHARACTERS};
use crate::bindings::{self, Shortcut};
use crate::render::{Quad, TITLE_WORDMARK_TEXTURE, Text, TextStyle};
use glyphon::Weight;

pub(super) const INK: [u8; 4] = [36, 75, 64, 255];
pub(super) const MUTED: [u8; 4] = [46, 80, 66, 255];
pub(super) const ACCENT: [u8; 4] = [11, 101, 83, 255];
const INPUT_SELECTED: [u8; 3] = [40, 119, 91];
pub(super) fn color(rgb: [u8; 3], alpha: f32) -> [f32; 4] {
    let [r, g, b] = rgb.map(|v| {
        let c = v as f32 / 255.;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    [r, g, b, alpha]
}
pub(super) fn control(selected: bool) -> [f32; 4] {
    if selected {
        color([24, 110, 84], 0.14)
    } else {
        color([253, 255, 247], 0.38)
    }
}
pub(super) fn line(f: &mut Frame, a: [f32; 2], b: [f32; 2], tint: [f32; 4]) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    f.rect([a[0], a[1], dx.hypot(dy), 1.4], tint);
    let q = f.quads.last_mut().unwrap();
    q.rotation = dy.atan2(dx);
    q.pivot = a;
}
fn rounded(f: &mut Frame, rect: Rect, tint: [f32; 4], radius: f32, border: f32) {
    f.rect(rect, tint);
    f.quads.last_mut().unwrap().rounding = [radius, border];
}
fn label(f: &mut Frame, id: &str, value: &str, rect: Rect, size: f32, bold: bool) {
    f.styled_text(
        id,
        value,
        rect,
        size,
        INK,
        TextStyle {
            weight: if bold {
                Weight::SEMIBOLD
            } else {
                Weight::NORMAL
            },
            ..Default::default()
        },
    );
}

pub(super) fn tab_icon(f: &mut Frame, index: usize, x: f32, y: f32, ink: [f32; 4]) {
    let paths: &[&[[f32; 2]]] = match index {
        0 => &[
            &[[0., 0.], [15., 0.], [15., 11.], [0., 11.], [0., 0.]],
            &[[7.5, 11.], [7.5, 15.]],
            &[[3., 15.], [12., 15.]],
        ],
        5 => &[
            &[[0., 1.], [11., 1.]],
            &[[5.5, 1.], [5.5, 15.]],
            &[[2., 15.], [9., 15.]],
            &[[11., 15.], [14., 7.], [17., 15.]],
            &[[12., 12.], [16., 12.]],
        ],
        1 => &[&[
            [8., 2.],
            [3., 0.],
            [0., 1.],
            [0., 14.],
            [3., 13.],
            [8., 15.],
            [13., 13.],
            [16., 14.],
            [16., 1.],
            [13., 0.],
            [8., 2.],
            [8., 15.],
        ]],
        2 => &[
            &[
                [0., 5.],
                [4., 5.],
                [9., 1.],
                [9., 15.],
                [4., 11.],
                [0., 11.],
                [0., 5.],
            ],
            &[[12., 4.], [14., 8.], [12., 12.]],
            &[[15., 1.], [18., 8.], [15., 15.]],
        ],
        3 => &[
            &[[5., 0.], [11., 0.], [11., 10.], [5., 10.], [5., 0.]],
            &[[2., 7.], [2., 11.], [8., 14.], [14., 11.], [14., 7.]],
            &[[8., 14.], [8., 17.]],
            &[[4., 17.], [12., 17.]],
        ],
        _ => &[
            &[[0., 4.], [16., 4.]],
            &[[0., 12.], [16., 12.]],
            &[[5., 1.], [5., 7.]],
            &[[11., 9.], [11., 15.]],
        ],
    };
    for path in paths {
        for pair in path.windows(2) {
            line(
                f,
                [x + pair[0][0], y + pair[0][1]],
                [x + pair[1][0], y + pair[1][1]],
                ink,
            );
        }
    }
}

const GLASS_RAIL_SHAPE: f32 = 12.;
const GLASS_LENS_SHAPE: f32 = 13.;
const GLASS_INK: [u8; 4] = [21, 62, 50, 255];

fn luminance([r, g, b, _]: [f32; 4]) -> f32 {
    r * 0.2126 + g * 0.7152 + b * 0.0722
}

fn ease_between(t: f32, start: f32, end: f32) -> f32 {
    let p = ((t - start) / (end - start)).clamp(0., 1.);
    p * p * (3. - 2. * p)
}

fn glass_quad(
    f: &mut Frame,
    rect: Rect,
    (texture, [u, v, w, h]): (usize, Rect),
    shape: f32,
    tint: [f32; 4],
    optics: [f32; 3],
) {
    let [x, y, width, height] = rect;
    f.image(rect, texture, tint[3]);
    let quad = f.quads.last_mut().unwrap();
    quad.shape = shape;
    quad.uv = [
        u + x * w / 1280.,
        v + y * h / 720.,
        width * w / 1280.,
        height * h / 720.,
    ];
    quad.tint = tint;
    quad.bottom_tint = tint;
    // Glass shaders use this channel for highlight position, taper, and text luminance.
    let [highlight, taper, foreground] = optics;
    quad.overlay_tint = [highlight, taper, foreground, 0.];
    quad.bottom_overlay_tint = quad.overlay_tint;
}

const KEYBOARD_SCALE: f32 = 0.68;
fn keyboard_rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    [
        120. + x * KEYBOARD_SCALE,
        307. + y * KEYBOARD_SCALE,
        width * KEYBOARD_SCALE,
        height * KEYBOARD_SCALE,
    ]
}
const MOUSE_AREAS: [(Rect, &str); 5] = [
    ([710., 333., 34., 54.], "MouseLeft"),
    ([758., 333., 34., 54.], "MouseRight"),
    ([742., 342., 19., 17.], "MouseMiddle"),
    ([742., 327., 19., 15.], "WheelUp"),
    ([742., 359., 19., 14.], "WheelDown"),
];
pub(super) fn rounded_all_corners(
    f: &mut Frame,
    rect: Rect,
    tint: [f32; 4],
    radius: f32,
    border: f32,
) {
    rounded(f, rect, tint, radius, border);
    f.quads.last_mut().unwrap().shape = 4.;
}
fn mouse_curve(f: &mut Frame, points: [[f32; 2]; 4], tint: [f32; 4]) {
    let mut previous = points[0];
    for step in 1..=20 {
        let t = step as f32 / 20.;
        let u = 1. - t;
        let point = std::array::from_fn(|axis| {
            u.powi(3) * points[0][axis]
                + 3. * u * u * t * points[1][axis]
                + 3. * u * t * t * points[2][axis]
                + t.powi(3) * points[3][axis]
        });
        line(f, previous, point, tint);
        previous = point;
    }
}
fn mouse_reference_point([x, y]: [f32; 2]) -> [f32; 2] {
    [751. + (x - 205.) * 0.7, 316. + (y - 189.) * 0.7]
}
fn draw_mouse_guide(f: &mut Frame, selected: impl Fn(&str) -> bool) {
    let [x, y] = mouse_reference_point([131., 187.]);
    f.rect([x, y, 149. * 0.7, 218. * 0.7], color(INPUT_SELECTED, 1.));
    let shell = f.quads.last_mut().unwrap();
    shell.shape = if selected("MouseLeft") {
        6.
    } else if selected("MouseRight") {
        7.
    } else {
        5.
    };
    shell.rounding = [1.5, 0.];
    for points in [
        [[139., 234.], [143., 282.], [145., 344.], [157., 384.]],
        [[268., 234.], [270., 278.], [262., 347.], [254., 384.]],
    ] {
        mouse_curve(
            f,
            points.map(mouse_reference_point),
            color([36, 75, 64], 0.8),
        );
    }
    let [x, y] = mouse_reference_point([192., 205.]);
    rounded_all_corners(
        f,
        [x, y, 27. * 0.7, 64. * 0.7],
        color([36, 75, 64], 0.85),
        2.8,
        1.5,
    );
    let [x, y] = mouse_reference_point([199., 211.]);
    let wheel_selected = ["MouseMiddle", "WheelUp", "WheelDown"]
        .into_iter()
        .any(&selected);
    rounded_all_corners(
        f,
        [x, y, 12. * 0.7, 38. * 0.7],
        color(
            if wheel_selected {
                INPUT_SELECTED
            } else {
                [36, 75, 64]
            },
            if wheel_selected { 1. } else { 0.65 },
        ),
        3.,
        if wheel_selected { 0. } else { 1.2 },
    );
    for (part, y, dy) in [("WheelUp", 334., -4.), ("WheelDown", 365., 4.)] {
        let tint = color(INPUT_SELECTED, if selected(part) { 1. } else { 0.55 });
        line(f, [747., y], [751., y + dy], tint);
        line(f, [751., y + dy], [755., y], tint);
    }
}

#[derive(Clone, Default)]
struct Content {
    quads: Vec<Quad>,
    text: Vec<Text>,
}
impl Content {
    fn from_frame(f: &Frame, start: (usize, usize)) -> Self {
        Self {
            quads: f.quads[start.0..].to_vec(),
            text: f.text[start.1..].to_vec(),
        }
    }
    fn paint(&self, f: &mut Frame, opacity: f32, dy: f32) {
        for original in &self.quads {
            let mut q = original.clone();
            q.rect[1] += dy;
            q.pivot[1] += dy;
            q.tint[3] *= opacity;
            q.bottom_tint[3] *= opacity;
            f.quads.push(q);
        }
        for original in &self.text {
            let mut t = original.clone();
            t.rect[1] += dy;
            if let Some(clip) = &mut t.clip {
                clip[1] += dy;
            }
            t.color[3] = (t.color[3] as f32 * opacity).round() as u8;
            if let Some((color, _)) = &mut t.style.shadow {
                color[3] = (color[3] as f32 * opacity) as u8;
            }
            if let Some((color, _)) = &mut t.style.outline {
                color[3] = (color[3] as f32 * opacity) as u8;
            }
            f.text.push(t);
        }
    }
}
pub(super) struct Motion {
    elapsed: u64,
    presented: Content,
    outgoing: Option<Content>,
}
impl Default for Motion {
    fn default() -> Self {
        Self {
            elapsed: 400,
            presented: Content::default(),
            outgoing: None,
        }
    }
}
impl Motion {
    pub fn begin(&mut self) {
        // A rapid second selection continues the current exit instead of flashing
        // the untouched old page back to full opacity. The newest tab wins.
        if self.elapsed >= 140 {
            self.outgoing = Some(self.presented.clone());
            self.elapsed = 0;
        }
    }
    fn tick(&mut self, delta: u64, animated: bool) {
        self.elapsed = if animated {
            (self.elapsed + delta).min(400)
        } else {
            400
        };
        if self.elapsed >= 400 {
            self.outgoing = None;
        }
    }
    fn exiting(&self) -> bool {
        self.elapsed < 140 && self.outgoing.is_some()
    }
    fn paint_outgoing(&self, f: &mut Frame) -> bool {
        if !self.exiting() {
            return false;
        }
        let p = self.elapsed as f32 / 140.;
        self.outgoing
            .as_ref()
            .unwrap()
            .paint(f, 1. - p * p, -14. * p);
        true
    }
    fn finish(&mut self, f: &mut Frame, start: (usize, usize)) {
        let raw = Content::from_frame(f, start);
        f.quads.truncate(start.0);
        f.text.truncate(start.1);
        let p = ((self.elapsed as f32 - 140.) / 260.).clamp(0., 1.);
        let amount = 1. - (1. - p).powi(3);
        raw.paint(f, amount, 18. * (1. - amount));
        self.presented = Content::from_frame(f, start);
    }
}
#[derive(Default)]
pub(super) struct ValueMotion {
    pub value: f32,
    from: f32,
    target: f32,
    elapsed: u64,
    initialized: bool,
}
impl ValueMotion {
    const DURATION: u64 = 240;
    pub(super) fn snap(&mut self, value: f32) {
        self.value = value;
        self.from = value;
        self.target = value;
        self.elapsed = Self::DURATION;
        self.initialized = true;
    }
    fn sync(&mut self, value: f32) {
        if !self.initialized || (self.target - value).abs() > 0.0001 {
            // Direct adjustment takes over immediately; only character selection
            // interpolates the presentation, never the persisted audio settings.
            self.snap(value);
        }
    }
    pub fn selection_sample(&mut self, index: usize, animated: bool) -> (f32, f32) {
        let next = index as f32;
        if !self.initialized || !animated {
            self.snap(next);
        } else if self.target != next {
            self.select(self.value, next);
        }
        let t = self.elapsed as f32 / Self::DURATION as f32;
        (self.value, 4. * t * (1. - t))
    }
    pub fn select(&mut self, previous: f32, next: f32) {
        if !self.initialized {
            self.snap(previous);
        }
        self.from = self.value;
        self.target = next;
        self.elapsed = 0;
    }
    fn tick(&mut self, delta: u64, animated: bool) {
        self.tick_duration(delta, animated, Self::DURATION);
    }
    pub(super) fn tick_duration(&mut self, delta: u64, animated: bool, duration: u64) {
        if !self.initialized {
            return;
        }
        self.elapsed = if animated {
            self.elapsed.saturating_add(delta).min(duration)
        } else {
            duration
        };
        let t = self.elapsed as f32 / duration as f32;
        let amount = t * t * (3. - 2. * t);
        self.value = self.from + (self.target - self.from) * amount;
        if self.elapsed == duration {
            self.value = self.target;
        }
    }
}

struct TabMotion {
    selected: usize,
    from: f32,
    elapsed: u64,
    text_from: [f32; SETTINGS_TABS.len()],
}
impl TabMotion {
    const DURATION: u64 = 440;

    fn progress(&self) -> f32 {
        self.elapsed as f32 / Self::DURATION as f32
    }

    fn target(&self) -> f32 {
        let [x, _, width, _] = Ui::settings_tab_rect(self.selected);
        x + width * 0.5
    }

    fn center(&self) -> f32 {
        let amount = 1. - (1. - self.progress()).powi(3);
        self.from + (self.target() - self.from) * amount
    }

    fn text_scale(&self, tab: usize) -> f32 {
        let target = if self.selected == tab { 1.10 } else { 1. };
        let amount = ease_between(self.elapsed as f32, 0., 270.);
        self.text_from[tab] + (target - self.text_from[tab]) * amount
    }

    fn select(&mut self, tab: usize) {
        if self.selected != tab {
            self.from = self.center();
            self.text_from = std::array::from_fn(|tab| self.text_scale(tab));
            self.selected = tab;
            self.elapsed = 0;
        }
    }

    fn tick(&mut self, delta: u64, animated: bool) {
        self.elapsed = if animated {
            self.elapsed.saturating_add(delta).min(Self::DURATION)
        } else {
            Self::DURATION
        };
    }
}

impl Default for TabMotion {
    fn default() -> Self {
        let [x, _, width, _] = Ui::settings_tab_rect(0);
        Self {
            selected: 0,
            from: x + width * 0.5,
            elapsed: Self::DURATION,
            text_from: [1.; SETTINGS_TABS.len()],
        }
    }
}

pub(super) struct State {
    pub page: Motion,
    pub voice: Motion,
    pub volume: ValueMotion,
    pub subtitle_selection: ValueMotion,
    pub font_selection: ValueMotion,
    pub font_picker: ValueMotion,
    pub display_mode_selection: ValueMotion,
    pub art_selection: ValueMotion,
    pub transition_selection: ValueMotion,
    pub reading_wait_selection: ValueMotion,
    pub character: usize,
    pub shortcut: usize,
    tabs: TabMotion,
    control_hover: Vec<(Rect, f32)>,
    time: f32,
    voice_scroll: f32,
    voice_scroll_target: f32,
}
impl Default for State {
    fn default() -> Self {
        Self {
            page: Motion::default(),
            voice: Motion::default(),
            volume: ValueMotion::default(),
            subtitle_selection: ValueMotion::default(),
            font_selection: ValueMotion::default(),
            font_picker: ValueMotion::default(),
            display_mode_selection: ValueMotion::default(),
            art_selection: ValueMotion::default(),
            transition_selection: ValueMotion::default(),
            reading_wait_selection: ValueMotion::default(),
            character: 0,
            shortcut: 0,
            tabs: TabMotion::default(),
            control_hover: Vec::new(),
            time: 0.,
            voice_scroll: 0.,
            voice_scroll_target: 0.,
        }
    }
}
impl State {
    pub fn select_tab(&mut self, tab: usize) {
        self.tabs.select(tab);
    }

    pub fn select_shortcut(&mut self, index: usize) {
        self.shortcut = index.min(Shortcut::ALL.len() + FIXED_GUIDE.len() - 1);
    }
    pub fn scroll_voices(&mut self, delta: f32) {
        let target = (self.voice_scroll_target + delta).clamp(0., 38.);
        if target != self.voice_scroll_target {
            self.voice_scroll_target = target;
            self.control_hover.clear();
        }
    }
    pub fn tick(&mut self, delta: u64, animated: bool) {
        self.voice_scroll += (self.voice_scroll_target - self.voice_scroll)
            * if animated {
                1. - (-(delta as f32) / 65.).exp()
            } else {
                1.
            };
        if (self.voice_scroll_target - self.voice_scroll).abs() < 0.05 {
            self.voice_scroll = self.voice_scroll_target;
        }
        self.page.tick(delta, animated);
        self.voice.tick(delta.saturating_mul(2), animated);
        self.volume.tick(delta, animated);
        self.subtitle_selection.tick(delta, animated);
        self.font_selection.tick(delta, animated);
        self.font_picker.tick_duration(delta, animated, 280);
        self.display_mode_selection.tick(delta, animated);
        self.art_selection.tick(delta, animated);
        self.transition_selection.tick(delta, animated);
        self.reading_wait_selection.tick(delta, animated);
        self.tabs.tick(delta, animated);
        if animated {
            self.time += delta as f32 / 1000.;
        }
    }
}

impl Ui {
    fn settings_hover_ready(&self) -> bool {
        self.view == View::Settings && self.settings_design.page.elapsed >= 400
    }

    fn settings_hover_pointer(&self) -> Option<(f32, f32)> {
        (self.settings_hover_ready()
            && self.font_color_picker.is_none()
            && self.menu.pointer_ready()
            && self.panel.reset.is_none()
            && self.panel.dragging.is_none())
        .then(|| self.menu.local_point(false, self.cursor))
    }

    pub(super) fn tick_settings_hover(&mut self, delta: u64) {
        if self.settings.no_window_animation || !self.settings_hover_ready() {
            self.settings_design.control_hover.clear();
            return;
        }
        let pointer = self.settings_hover_pointer();
        let blend = 1. - (-(delta as f32) / 45.).exp();
        self.settings_design
            .control_hover
            .retain_mut(|(rect, amount)| {
                let hovered = pointer.is_some_and(|point| contains(*rect, point));
                let target = if hovered { 1. } else { 0. };
                *amount += (target - *amount) * blend;
                if (*amount - target).abs() < 0.005 {
                    *amount = target;
                }
                hovered || *amount > 0.
            });
    }

    fn settings_hover_amount(&mut self, rect: Rect) -> f32 {
        let hovered = self
            .settings_hover_pointer()
            .is_some_and(|point| contains(rect, point));
        if self.settings.no_window_animation {
            return if hovered { 1. } else { 0. };
        }
        let controls = &mut self.settings_design.control_hover;
        if let Some((_, amount)) = controls.iter().find(|(candidate, _)| *candidate == rect) {
            return *amount;
        }
        if hovered {
            controls.push((rect, 0.));
        }
        0.
    }

    pub(super) fn settings_hover_style(&mut self, rect: Rect) -> ([u8; 4], f32, f32) {
        let amount = self.settings_hover_amount(rect);
        let ink = std::array::from_fn(|i| {
            let rest = f32::from(INK[i]);
            (rest + (f32::from(ACCENT[i]) - rest) * amount).round() as u8
        });
        let motion = if self.settings.no_window_animation {
            0.
        } else {
            amount
        };
        (ink, 1. + 0.065 * motion, 1.5 * motion)
    }

    pub(super) fn settings_surface(&self, f: &mut Frame, rect: Rect) {
        rounded(
            f,
            [rect[0] + 2., rect[1] + 7., rect[2], rect[3]],
            color([37, 79, 44], 0.16),
            30.,
            0.,
        );
        rounded(f, rect, [1.; 4], 30., 0.);
        // The shader draws the accepted daylight/teal gradient in local panel
        // coordinates, so the surface is independent of the current scene.
        f.quads.last_mut().unwrap().shape = 3.;
        let t = self.settings_design.time;
        for i in 0..27 {
            let seed = i as f32;
            let phase = seed * 2.39996;
            let x = rect[0]
                + 30.
                + ((seed * 87.7 + t * (3. + (i % 4) as f32)).rem_euclid(rect[2] - 60.));
            let y = rect[1]
                + 30.
                + ((seed * 137.3 - t * (6. + (i % 5) as f32)).rem_euclid(rect[3] - 60.));
            let near = i % 7 == 0;
            let size = if near { 36. } else { 7. + (i % 3) as f32 * 3. };
            let alpha = (0.46 + 0.22 * (t * 0.7 + phase).sin()) * if near { 0.5 } else { 1. };
            f.glow(
                [x - size / 2., y - size / 2., size, size],
                color([250, 255, 235], alpha),
                false,
            );
            if !near {
                f.glow([x - 1.5, y - 1.5, 3., 3.], [1., 1., 0.91, alpha], false);
            }
        }
        rounded(f, rect, color([134, 189, 170], 0.95), 30., 1.1);
        rounded(
            f,
            [rect[0] + 1.5, rect[1] + 1.5, rect[2] - 3., rect[3] - 3.],
            color([247, 255, 240], 0.65),
            29.,
            0.7,
        );
    }
    pub(super) fn settings_header(&mut self, f: &mut Frame) {
        label(
            f,
            "panel_heading",
            "环境设置",
            [150., 85., 600., 48.],
            32.,
            true,
        );
        label(
            f,
            "settings_subtitle",
            "让故事，以你喜欢的方式继续。",
            [150., 131., 650., 28.],
            16.,
            false,
        );
        f.image([1019., 105., 141., 33.], TITLE_WORDMARK_TEXTURE, 0.64);
        let tint = color([36, 75, 64], 0.85);
        line(f, [125., 111.], [113., 123.], tint);
        line(f, [113., 123.], [125., 135.], tint);
        self.buttons.push(Button {
            rect: [100., 97., 40., 48.],
            action: Action::Back,
        });
        f.rect([110., 165., 1050., 1.], color([32, 105, 81], 0.18));
    }
    pub(super) fn draw_settings_tabs(&mut self, f: &mut Frame) {
        if self.settings.no_window_animation {
            self.settings_design.tabs.tick(0, false);
        }
        let art = self.menu_scene_art();
        let custom_ink = self
            .font_preferences
            .text_color(super::FontTarget::Ui)
            .map(|[r, g, b]| [r, g, b, 255]);
        let [r, g, b, _] = custom_ink.unwrap_or(INK);
        let foreground = luminance(color([r, g, b], 1.));
        glass_quad(
            f,
            TAB_RAIL,
            art,
            GLASS_RAIL_SHAPE,
            color([193, 218, 204], 0.95),
            [0.25, 0., foreground],
        );
        let motion = &self.settings_design.tabs;
        let progress = motion.progress();
        let stretch = ease_between(progress, 0., 0.30) * (1. - ease_between(progress, 0.47, 0.82));
        let travel = motion.target() - motion.from;
        let direction = travel.signum();
        let inset = 2.;
        let cell = Self::settings_tab_rect(motion.selected);
        let width = (cell[2] - 2. * inset) * (1. + 0.13 * stretch);
        let height = (TAB_RAIL[3] - 2. * inset) * (1. - 0.13 * stretch);
        let center = motion.center().clamp(
            TAB_RAIL[0] + inset + width * 0.5,
            TAB_RAIL[0] + TAB_RAIL[2] - inset - width * 0.5,
        );
        let middle = TAB_RAIL[1] + TAB_RAIL[3] * 0.5;
        let lens = [center - width * 0.5, middle - height * 0.5, width, height];
        let pointer = self.menu.local_point(false, self.cursor);
        let highlight = if !self.settings.no_window_animation
            && self.menu.pointer_ready()
            && self.panel.reset.is_none()
            && contains(TAB_RAIL, pointer)
        {
            ((pointer.0 - lens[0]) / width).clamp(0., 1.)
        } else {
            0.25
        };
        let trail = ease_between(progress, 0.08, 0.31) * (1. - ease_between(progress, 0.53, 0.82));
        if trail > 0. && travel.abs() > 2. {
            let size = 9. + trail * 11.;
            let trailing_x =
                center - direction * (width * 0.5 + (travel.abs() * 0.04 + 4.).min(26.) * trail);
            let x = trailing_x.clamp(
                TAB_RAIL[0] + size * 0.5,
                TAB_RAIL[0] + TAB_RAIL[2] - size * 0.5,
            );
            glass_quad(
                f,
                [x - size * 0.5, middle - size * 0.45, size, size * 0.9],
                art,
                GLASS_LENS_SHAPE,
                color([244, 255, 244], trail * 0.88),
                [0.32, direction * 0.23, foreground],
            );
        }
        glass_quad(
            f,
            lens,
            art,
            GLASS_LENS_SHAPE,
            color([244, 255, 244], 1.),
            [highlight, direction * stretch, foreground],
        );
        for (position, (index, title)) in SETTINGS_TABS.into_iter().enumerate() {
            let rect @ [x, y, width, height] = Self::settings_tab_rect(index);
            let selected = self.settings_tab == index;
            let divider = x;
            if position > 0 && (divider - center).abs() > lens[2] * 0.5 + 9. {
                f.rect([divider, y + 13., 1., 16.], color([98, 128, 105], 0.33));
            }
            let (ink, lift) = if selected {
                (custom_ink.unwrap_or(GLASS_INK), 0.)
            } else {
                let (ink, _, lift) = self.settings_hover_style(rect);
                (custom_ink.unwrap_or(ink), lift)
            };
            let inset = (width - title.chars().count() as f32 * 17. - 28.) * 0.5;
            let [r, g, b, _] = ink;
            tab_icon(f, index, x + inset, y + 13. - lift, color([r, g, b], 1.));
            f.styled_text(
                format!("settings_tab{index}"),
                title,
                [
                    x + inset + 28.,
                    y + 10. - lift,
                    width - inset - 28.,
                    height - 10.,
                ],
                17.,
                ink,
                TextStyle {
                    scale: self.settings_design.tabs.text_scale(index),
                    weight: if selected {
                        Weight::BOLD
                    } else {
                        Weight::SEMIBOLD
                    },
                    ..Default::default()
                },
            );
            self.buttons.push(Button {
                rect,
                action: Action::SettingsTab(index),
            });
        }
    }

    pub(super) fn draw_segmented_choices<const N: usize>(
        &mut self,
        frame: &mut Frame,
        id: &str,
        rail: Rect,
        choices: [(&str, Action); N],
        selected: usize,
        (position, pulse): (f32, f32),
    ) {
        let [x, y, w, h] = rail;
        let cell = (w - 6.) / N as f32;
        rounded_all_corners(frame, rail, color([46, 113, 86], 0.14), h / 2., 0.);
        rounded_all_corners(frame, rail, color([49, 106, 84], 0.22), h / 2., 1.);
        let left = x + 3. + cell * position;
        let right = left + cell;
        let stretch = cell * 0.045 * pulse;
        let chip_left = (left - stretch).max(x + 3.);
        let chip_right = (right + stretch).min(x + w - 3.);
        let inset = 3. + (h - 6.) * 0.04 * pulse;
        let chip = [chip_left, y + inset, chip_right - chip_left, h - 2. * inset];
        rounded_all_corners(
            frame,
            [chip[0], chip[1] + 1.5, chip[2], chip[3]],
            color([50, 91, 70], 0.20),
            chip[3] / 2.,
            0.,
        );
        rounded_all_corners(frame, chip, color([249, 255, 243], 0.97), chip[3] / 2., 0.);
        frame.quads.last_mut().unwrap().bottom_tint = color([224, 242, 229], 0.97);
        for (index, (caption, action)) in choices.into_iter().enumerate() {
            let rect = [x + 3. + cell * index as f32, y, cell, h];
            let (ink, scale, lift) = if index == selected {
                ([21, 63, 48, 255], 1. + 0.07 * pulse, 0.)
            } else {
                self.settings_hover_style(rect)
            };
            frame.styled_text(
                format!("{id}{index}"),
                caption,
                [rect[0], y + (h - 23.) / 2. - lift, cell, 27.],
                17.,
                ink,
                TextStyle {
                    centered: true,
                    scale,
                    weight: if index == selected {
                        Weight::BOLD
                    } else {
                        Weight::MEDIUM
                    },
                    ..Default::default()
                },
            );
            self.buttons.push(Button { rect, action });
        }
    }

    pub(super) fn settings_button(
        &mut self,
        f: &mut Frame,
        id: &str,
        text: &str,
        rect: Rect,
        action: Action,
        enabled: bool,
        large: bool,
    ) {
        let hover = enabled && contains(rect, self.menu.local_point(false, self.cursor));
        rounded(
            f,
            rect,
            if !enabled {
                color([253, 255, 247], 0.15)
            } else if hover {
                color([253, 255, 247], 0.7)
            } else {
                control(false)
            },
            5.,
            0.,
        );
        rounded(
            f,
            rect,
            color([32, 105, 81], if hover { 0.5 } else { 0.2 }),
            5.,
            0.8,
        );
        f.styled_text(
            id,
            text,
            [rect[0] + 6., rect[1] + 7., rect[2] - 12., rect[3] - 7.],
            if large { 24. } else { 19. },
            if !enabled {
                [84, 113, 102, 155]
            } else if hover {
                ACCENT
            } else {
                INK
            },
            TextStyle {
                weight: Weight::MEDIUM,
                centered: true,
                ..Default::default()
            },
        );
        if enabled {
            self.buttons.push(Button { rect, action });
        }
    }
    pub(super) fn settings_slider_presented(
        &mut self,
        f: &mut Frame,
        id: &str,
        rect: Rect,
        target: SliderTarget,
        enabled: bool,
        displayed: f32,
    ) {
        let [x, y, width, height] = rect;
        let (min, max, step) = Self::slider_range(target);
        let value = self.slider_value(target);
        let displayed = displayed.clamp(min, max);
        let ratio = (displayed - min) / (max - min);
        let center_y = y + height * 0.5;
        let end_width = 34.;
        let value_width = if target == SliderTarget::TextSpeed {
            92.
        } else {
            60.
        };
        let control_width = width - value_width - 4.;
        let track = [x + end_width, y, control_width - 2. * end_width, height];
        let left = track[0] + SLIDER_END_INSET;
        let travel = track[2] - 2. * SLIDER_END_INSET;
        let filled = travel * ratio;
        let thumb_x = left + filled;
        let pointer = self.menu.local_point(false, self.cursor);
        let interactive = enabled
            && self.settings_design.page.elapsed >= 400
            && self.menu.pointer_ready()
            && self.panel.reset.is_none()
            && self.panel.dragging.is_none();
        let dragging = enabled && self.panel.dragging.is_some_and(|hit| hit.target == target);
        let active = dragging || (interactive && contains(track, pointer));

        for edge in [track[0], track[0] + track[2]] {
            f.rect([edge, center_y - 7., 1., 14.], color([44, 106, 85], 0.22));
        }
        rounded_all_corners(
            f,
            [left, center_y - 2., travel, 4.],
            color([62, 107, 89], 0.28),
            2.,
            0.,
        );
        let (accent, opacity) = if !enabled {
            ([96, 123, 111], 0.55)
        } else if active {
            ([25, 104, 82], 1.)
        } else {
            ([47, 113, 92], 1.)
        };
        if filled > 0. {
            rounded_all_corners(
                f,
                [left, center_y - 2., filled, 4.],
                color(accent, opacity),
                (filled * 0.5).min(2.),
                0.,
            );
        }
        let radius = if dragging && !self.settings.no_window_animation {
            9.
        } else {
            7.5
        };
        if active {
            let halo = radius + 3.5;
            rounded_all_corners(
                f,
                [thumb_x - halo, center_y - halo, halo * 2., halo * 2.],
                color(accent, if dragging { 0.23 } else { 0.14 }),
                halo,
                0.,
            );
        }
        let thumb = [
            thumb_x - radius,
            center_y - radius,
            radius * 2.,
            radius * 2.,
        ];
        rounded_all_corners(f, thumb, color([252, 255, 245], opacity), radius, 0.);
        rounded_all_corners(f, thumb, color(accent, opacity), radius, 1.7);

        for (suffix, glyph, left, delta, in_range) in [
            ("minus", "−", x, -step, value > min),
            (
                "plus",
                "+",
                x + control_width - end_width,
                step,
                value < max,
            ),
        ] {
            let hit = [left, y, end_width, height];
            let step_enabled = enabled && in_range;
            let hover = step_enabled && interactive && contains(hit, pointer);
            f.styled_text(
                format!("{id}_{suffix}"),
                glyph,
                [left, center_y - 11., end_width, 27.],
                17.,
                if !step_enabled {
                    [65, 101, 87, 110]
                } else if hover {
                    ACCENT
                } else {
                    INK
                },
                TextStyle {
                    weight: if hover { Weight::BOLD } else { Weight::MEDIUM },
                    centered: true,
                    ..Default::default()
                },
            );
            if step_enabled {
                self.buttons.push(Button {
                    rect: hit,
                    action: Action::Setting(Self::slider_change(target, delta)),
                });
            }
        }
        let label = match target {
            SliderTarget::TextSpeed => format!("{}字/秒", displayed.round() as u32),
            SliderTarget::FontColor(..) | SliderTarget::FontSize(_) => (displayed.round() as u32).to_string(),
            _ => format!("{}%", (displayed * 100.).round() as u32),
        };
        f.styled_text(
            format!("{id}_value"),
            label,
            [x + width - value_width, center_y - 11., value_width, 27.],
            18.,
            if !enabled {
                [76, 104, 91, 185]
            } else if active {
                ACCENT
            } else {
                INK
            },
            TextStyle {
                weight: Weight::SEMIBOLD,
                right_aligned: true,
                ..Default::default()
            },
        );
        if enabled {
            self.panel.sliders.push(SliderHit {
                rect: track,
                target,
            });
            self.buttons.push(Button {
                rect: track,
                action: Action::Slider(target),
            });
        }
    }

    fn draw_audition_row(
        &mut self,
        f: &mut Frame,
        id: &str,
        name: &str,
        rect: Rect,
        playing: bool,
        action: Option<Action>,
    ) {
        let [x, y, width, height] = rect;
        let (ink, scale, lift) = if action.is_some() {
            let (ink, scale, lift) = self.settings_hover_style(rect);
            (if playing { ACCENT } else { ink }, scale, lift)
        } else {
            ([76, 104, 91, 185], 1., 0.)
        };
        let tint = color([ink[0], ink[1], ink[2]], f32::from(ink[3]) / 255.);
        let cx = x + 12.;
        let cy = y + height * 0.5 - lift;
        if playing {
            let half = 4.75 * scale;
            rounded_all_corners(
                f,
                [cx - half, cy - half, half * 2., half * 2.],
                tint,
                1.5,
                0.,
            );
        } else {
            let top = [cx - 4. * scale, cy - 5.5 * scale];
            let tip = [cx + 5. * scale, cy];
            let bottom = [top[0], cy + 5.5 * scale];
            line(f, top, tip, tint);
            line(f, tip, bottom, tint);
            line(f, bottom, top, tint);
        }
        let text_width = (width - 31.).min(152.);
        f.styled_text(
            id,
            name,
            [
                x + 31. + text_width * 0.5 * (scale - 1.),
                y + 7. - lift,
                text_width,
                30.,
            ],
            19.,
            ink,
            TextStyle {
                weight: if playing {
                    Weight::SEMIBOLD
                } else {
                    Weight::MEDIUM
                },
                scale,
                ..Default::default()
            },
        );
        if let Some(action) = action {
            self.buttons.push(Button { rect, action });
        }
    }

    pub(super) fn draw_audio_preview_controls(&mut self, f: &mut Frame) {
        label(
            f,
            "audition_heading",
            "试听",
            [850., 236., 295., 36.],
            23.,
            true,
        );
        let current = self.audio.active_preview_mix();
        for (index, (mode, name)) in [
            (PreviewMix::Music, "音乐"),
            (PreviewMix::Voice, "语音"),
            (PreviewMix::Both, "音乐与语音"),
        ]
        .into_iter()
        .enumerate()
        {
            let [x, y, width, height] = [850., 276. + index as f32 * 42., 295., 40.];
            let rect = [x, y, width, height];
            let playing = current == Some(mode);
            self.draw_audition_row(
                f,
                &format!("audio_preview{index}"),
                name,
                rect,
                playing,
                Some(Action::AudioPreview(mode)),
            );
            if playing {
                f.styled_text(
                    "audio_preview_status",
                    "正在试听",
                    [x + width - 94., y + 10., 91., 24.],
                    15.,
                    ACCENT,
                    TextStyle {
                        right_aligned: true,
                        ..Default::default()
                    },
                );
            }
        }
        let note = if !self.settings.audio.enabled[0] || self.settings.audio.volumes[0] <= 0. {
            "总音量已静音，请先开启。"
        } else {
            "最多试听 20 秒，再点当前项停止。"
        };
        f.text("audio_help", note, [850., 411., 295., 26.], 15., MUTED);
        f.rect([850., 449., 295., 1.], color([32, 105, 81], 0.24));
        label(
            f,
            "mute_unfocused_label",
            "切换窗口时静音",
            [850., 473., 187., 30.],
            18.,
            false,
        );
        self.settings_toggle_at_end(
            f,
            "mute_unfocused",
            [850., 465., 295., 40.],
            self.settings.audio.mute_unfocused,
            SettingChange::MuteUnfocused,
        );
        f.text(
            "movie_audio_help",
            "影片音量为后续内容预设。",
            [850., 524., 295., 27.],
            15.,
            MUTED,
        );
    }

    pub(super) fn settings_footer(&mut self, f: &mut Frame) {
        let tint = color([47, 121, 91], 0.24);
        f.horizontal_gradient([112., 613., 100., 1.], [0.; 4], tint);
        f.rect([212., 613., 842., 1.], tint);
        f.horizontal_gradient([1054., 613., 106., 1.], tint, [0.; 4]);
        f.glow([120., 633., 19., 19.], color([53, 109, 84], 0.6), true);
        line(f, [126., 642.], [129., 645.], tint);
        line(f, [129., 645.], [134., 638.], tint);
        label(
            f,
            "settings_saved_note",
            "更改自动保存",
            [146., 633., 180., 28.],
            16.,
            false,
        );
        f.rect([317., 635., 1., 19.], color([47, 121, 91], 0.22));
        let pointer = self.menu.local_point(false, self.cursor);
        for (id, caption, x, scope) in [
            (
                "settings_page_reset",
                "↶  恢复本页默认",
                337.,
                ResetScope::Page(self.settings_tab),
            ),
            ("settings_reset", "恢复全部设置…", 510., ResetScope::All),
        ] {
            if matches!(scope, ResetScope::All) {
                if self.settings_tab != 4 {
                    continue;
                }
                f.rect([496., 635., 1., 19.], tint);
            }
            let rect = [x, 626., 148., 34.];
            f.text(
                id,
                caption,
                [x + 8., 633., 140., 28.],
                16.,
                if contains(rect, pointer) {
                    ACCENT
                } else {
                    MUTED
                },
            );
            self.buttons.push(Button {
                rect,
                action: Action::RequestReset(scope),
            });
        }
        let rect = [1006., 620., 154., 44.];
        let [x, y, width, height] = rect;
        let mid = y + height * 0.5;
        let hover = self.settings_hover_amount(rect);
        let shift = if self.settings.no_window_animation {
            0.
        } else {
            3. * hover
        };
        let arrow_x = x + 7. + shift;
        let ink = color([27, 78, 64], 1.);
        for segment in [
            [0., -6.],
            [0., -3.],
            [0.5, -1.],
            [2., 0.5],
            [4., 1.],
            [17., 1.],
        ]
        .windows(2)
        {
            line(
                f,
                [arrow_x + segment[0][0], mid + segment[0][1]],
                [arrow_x + segment[1][0], mid + segment[1][1]],
                ink,
            );
        }
        line(f, [arrow_x + 12., mid - 4.], [arrow_x + 17., mid + 1.], ink);
        line(f, [arrow_x + 17., mid + 1.], [arrow_x + 12., mid + 6.], ink);
        let title = if self.previous == View::Title {
            "返回标题"
        } else {
            "返回游戏"
        };
        let label_x = x + 33.;
        f.styled_text(
            "settings_return",
            title,
            [label_x, mid - 13.5, 78., 27.],
            18.,
            [27, 78, 64, 255],
            TextStyle {
                weight: Weight::BOLD,
                ..Default::default()
            },
        );
        let underline = if self.panel.focus == Some(rect) {
            1.
        } else {
            hover
        };
        if underline > 0. {
            f.rect(
                [label_x, mid + 13., 72. * underline, 1.],
                color([27, 78, 64], 0.55),
            );
        }
        let key = [x + width - 37., mid - 10., 31., 20.];
        rounded_all_corners(f, key, color([246, 250, 240], 0.24), 4., 0.);
        rounded_all_corners(f, key, color([65, 102, 84], 0.4), 4., 1.);
        f.styled_text(
            "settings_return_key",
            "Esc",
            [key[0], mid - 9., key[2], 18.],
            12.,
            [56, 89, 75, 255],
            TextStyle {
                centered: true,
                ..Default::default()
            },
        );
        self.buttons.push(Button {
            rect,
            action: Action::ReturnFromSettings,
        });
    }
    pub(super) fn settings_content_start(&self, f: &Frame) -> (usize, usize, usize, usize) {
        (
            f.quads.len(),
            f.text.len(),
            self.buttons.len(),
            self.panel.sliders.len(),
        )
    }
    pub(super) fn paint_settings_outgoing(&mut self, f: &mut Frame) -> bool {
        if self.settings.no_window_animation {
            self.settings_design.page.tick(0, false);
        }
        self.settings_design.page.paint_outgoing(f)
    }
    pub(super) fn finish_settings_content(
        &mut self,
        f: &mut Frame,
        start: (usize, usize, usize, usize),
    ) {
        if self.settings_design.page.elapsed < 400 {
            self.buttons.truncate(start.2);
            self.panel.sliders.truncate(start.3);
        }
        self.settings_design.page.finish(f, (start.0, start.1));
    }
    pub(super) fn draw_character_designer(&mut self, f: &mut Frame) {
        label(
            f,
            "voice_heading",
            "角色语音",
            [120., 235., 300., 34.],
            24.,
            true,
        );
        label(
            f,
            "voice_note",
            "选择角色，单独调整配音。",
            [489., 240., 660., 30.],
            16.,
            false,
        );
        let start = (f.quads.len(), f.text.len());
        let i = self.settings_design.character;
        let enabled = self.settings.audio.character_enabled[i];
        self.settings_design
            .volume
            .sync(self.settings.audio.character_volumes[i]);
        if self.settings.no_window_animation {
            self.settings_design.volume.tick(0, false);
            self.settings_design.voice.tick(0, false);
        }
        if !self.settings_design.voice.paint_outgoing(f) {
            let name = VOICE_CHARACTERS[i].name;
            rounded(
                f,
                [120., 279., 270., 270.],
                color([245, 255, 240], 0.28),
                5.,
                0.,
            );
            if let Some((resource, crop)) = PORTRAITS.get(i) {
                if let Some(art) = clannad_remake::assets::art(resource) {
                    f.image([125., 284., 260., 260.], art.texture, 1.);
                    f.quads.last_mut().unwrap().uv = [
                        crop[0] / art.size[0],
                        crop[1] / art.size[1],
                        crop[2] / art.size[0],
                        crop[3] / art.size[1],
                    ];
                }
            } else {
                label(
                    f,
                    "voice_portrait_placeholder",
                    "暂无头像",
                    [187., 391., 166., 35.],
                    21.,
                    false,
                );
            }
            rounded(
                f,
                [120., 279., 270., 270.],
                color([32, 105, 81], 0.4),
                5.,
                1.,
            );
            label(
                f,
                "voice_selected_name",
                name,
                [120., 555., 280., 34.],
                25.,
                true,
            );
            f.text(
                "voice_status",
                if enabled {
                    "配音已开启"
                } else {
                    "配音已关闭"
                },
                [120., 590., 270., 22.],
                14.,
                MUTED,
            );
            self.settings_design.voice.finish(f, start);
        }
        label(
            f,
            "voice_enable_label",
            "角色配音",
            [489., 490., 170., 34.],
            20.,
            true,
        );
        self.settings_toggle(
            f,
            "character_enabled",
            640.,
            482.,
            enabled,
            SettingChange::CharacterEnabled(i),
        );
        label(
            f,
            "voice_volume_label",
            "相对音量",
            [489., 538., 150., 34.],
            20.,
            true,
        );
        self.settings_slider_presented(
            f,
            "character_volume",
            [640., 530., 505., 40.],
            SliderTarget::Character(i),
            enabled,
            self.settings_design.volume.value,
        );
        let playing = self.audio.previewing_character(i);
        let available = self.voice_preview_id(i).is_some();
        let audible = self.settings.audio.voice_gain(i as u8, true) > 0.;
        self.draw_audition_row(
            f,
            "character_preview",
            if playing {
                "停止试听"
            } else if !available {
                "暂无语音样本"
            } else if !audible {
                "已静音"
            } else {
                "试听配音"
            },
            [807., 482., 155., 40.],
            playing,
            (playing || available && audible).then_some(Action::VoicePreview(i)),
        );
        let restore_rect = [977., 482., 168., 40.];
        let (ink, scale, lift) = self.settings_hover_style(restore_rect);
        f.styled_text(
            "voice_restore",
            "↶  恢复该角色默认",
            [
                restore_rect[0],
                restore_rect[1] + 8. - lift,
                restore_rect[2],
                30.,
            ],
            18.,
            ink,
            TextStyle {
                weight: Weight::MEDIUM,
                centered: true,
                scale,
                ..Default::default()
            },
        );
        self.buttons.push(Button {
            rect: restore_rect,
            action: Action::RequestReset(ResetScope::Character(i)),
        });
        let note = if !self.settings.audio.enabled[0] || self.settings.audio.volumes[0] <= 0. {
            "总音量已静音，请在声音页面开启。"
        } else if self
            .settings
            .audio
            .bus_gain(crate::audio::AudioBus::Voice, true)
            <= 0.
        {
            "角色配音总开关已关闭，请在声音页面开启。"
        } else {
            "100% 为原始音量，可调整至 200%。更改只影响当前角色。"
        };
        f.text(
            "voice_volume_note",
            note,
            [489., 582., 660., 30.],
            15.,
            MUTED,
        );
        let viewport = [489., 281., 656., 146.];
        let viewport_bottom = viewport[1] + viewport[3];
        let scrolling =
            self.settings_design.voice_scroll != self.settings_design.voice_scroll_target;
        let dark_selection = self
            .font_preferences
            .text_color(super::FontTarget::Ui)
            .is_none_or(|rgb| luminance(color(rgb, 1.)) >= 0.3);
        for character in &VOICE_CHARACTERS {
            let i = usize::from(character.code);
            let [x, y, w, h] = [
                489. + (i % 4) as f32 * 167.,
                281. + (i / 4) as f32 * 38. - self.settings_design.voice_scroll,
                155.,
                32.,
            ];
            let top = y.max(viewport[1]);
            let bottom = (y + h).min(viewport_bottom);
            if bottom <= top {
                continue;
            }
            let rect = [x, top, w, bottom - top];
            let (ink, scale, lift) = if scrolling {
                (INK, 1., 0.)
            } else {
                self.settings_hover_style(rect)
            };
            let selected = self.settings_design.character == i;
            let mut text_ink = ink;
            if selected {
                let chip_width = (character.name.chars().count() as f32 * 17. + 24.) * scale;
                let center_y = y + h * 0.5 - lift;
                let chip_top = (center_y - 14.5 * scale).max(top);
                let chip_bottom = (center_y + 14.5 * scale).min(bottom);
                let chip_height = chip_bottom - chip_top;
                let chip = [
                    x + (w - chip_width) * 0.5,
                    chip_top,
                    chip_width,
                    chip_height,
                ];
                if chip_height > 0. {
                    let fill = if dark_selection {
                        [23, 94, 74]
                    } else {
                        [235, 252, 240]
                    };
                    let radius = chip_height * 0.5;
                    rounded_all_corners(f, chip, color(fill, 1.), radius, 0.);
                    if !dark_selection {
                        rounded_all_corners(f, chip, color([23, 94, 74], 0.9), radius, 1.2);
                    }
                }
                text_ink = if dark_selection {
                    [246, 255, 242, 255]
                } else {
                    ACCENT
                };
            }
            f.styled_text(
                format!("voice_select{i}"),
                character.name,
                [x, y + 4. - lift, w, 29.],
                17.,
                text_ink,
                TextStyle {
                    weight: if selected {
                        Weight::BOLD
                    } else {
                        Weight::MEDIUM
                    },
                    centered: true,
                    scale,
                    ..Default::default()
                },
            );
            f.text.last_mut().unwrap().clip = Some(viewport);
            self.buttons.push(Button {
                rect,
                action: Action::SelectVoice(i),
            });
        }
        f.rect([1153., 281., 3., 146.], color([32, 105, 81], 0.15));
        f.rect(
            [
                1153.,
                281. + self.settings_design.voice_scroll / 38. * 29.,
                3.,
                117.,
            ],
            color([32, 105, 81], 0.5),
        );
        label(
            f,
            "voice_scroll_hint",
            "滚轮 / PgUp PgDn 浏览全部 20 位角色",
            [489., 445., 660., 28.],
            14.,
            false,
        );
        f.rect([489., 473., 656., 1.], color([32, 105, 81], 0.22));
    }

    pub(super) fn draw_system_designer(&mut self, f: &mut Frame) {
        label(
            f,
            "system_heading",
            "键盘与鼠标说明",
            [120., 235., 885., 36.],
            24.,
            true,
        );
        f.text.last_mut().unwrap().append_caption(
            "点选键位，再按新键、点击鼠标或滚动滚轮。点「＋」可增加键位。",
            13.,
        );
        let reset = [1017., 235., 132., 31.];
        let modified = !self.settings.bindings.is_default();
        f.text(
            "reset_bindings",
            "恢复默认键位",
            [1040., 241., 110., 24.],
            14.,
            if modified { INK } else { [84, 113, 102, 160] },
        );
        if modified {
            if contains(reset, self.menu.local_point(false, self.cursor)) {
                f.rect([1040., 262., 86., 1.], color(INPUT_SELECTED, 0.8));
            }
            self.buttons.push(Button {
                rect: reset,
                action: Action::RequestReset(ResetScope::Bindings),
            });
        }
        let mut keys = Vec::new();
        keys.push(("Esc".to_owned(), 10., 5., 40., 27.));
        for n in 1..=12 {
            keys.push((
                format!("F{n}"),
                98. + (n - 1) as f32 * 44.
                    + if n > 4 { 12. } else { 0. }
                    + if n > 8 { 12. } else { 0. },
                5.,
                40.,
                27.,
            ));
        }
        let rows: &[&[(&str, f32)]] = &[
            &[
                ("`", 1.),
                ("1", 1.),
                ("2", 1.),
                ("3", 1.),
                ("4", 1.),
                ("5", 1.),
                ("6", 1.),
                ("7", 1.),
                ("8", 1.),
                ("9", 1.),
                ("0", 1.),
                ("-", 1.),
                ("=", 1.),
                ("Backspace", 2.),
            ],
            &[
                ("Tab", 1.5),
                ("Q", 1.),
                ("W", 1.),
                ("E", 1.),
                ("R", 1.),
                ("T", 1.),
                ("Y", 1.),
                ("U", 1.),
                ("I", 1.),
                ("O", 1.),
                ("P", 1.),
                ("[", 1.),
                ("]", 1.),
                ("\\", 1.5),
            ],
            &[
                ("Caps", 1.75),
                ("A", 1.),
                ("S", 1.),
                ("D", 1.),
                ("F", 1.),
                ("G", 1.),
                ("H", 1.),
                ("J", 1.),
                ("K", 1.),
                ("L", 1.),
                (";", 1.),
                ("'", 1.),
                ("Enter", 2.25),
            ],
            &[
                ("Shift", 2.25),
                ("Z", 1.),
                ("X", 1.),
                ("C", 1.),
                ("V", 1.),
                ("B", 1.),
                ("N", 1.),
                ("M", 1.),
                (",", 1.),
                (".", 1.),
                ("/", 1.),
                ("Shift", 2.75),
            ],
            &[
                ("Ctrl", 1.5),
                ("Win", 1.),
                ("Alt", 1.25),
                ("Space", 6.25),
                ("Alt", 1.25),
                ("Win", 1.),
                ("Menu", 1.),
                ("Ctrl", 1.75),
            ],
        ];
        for (row, specs) in rows.iter().enumerate() {
            let mut x = 10.;
            for &(name, units) in *specs {
                keys.push((
                    name.to_owned(),
                    x,
                    45. + row as f32 * 40.,
                    units * 44. - 4.,
                    36.,
                ));
                x += units * 44.;
            }
        }
        for (row, names) in [["Ins", "Home", "PgUp"], ["Del", "End", "PgDn"]]
            .into_iter()
            .enumerate()
        {
            for (i, name) in names.into_iter().enumerate() {
                keys.push((
                    name.into(),
                    700. + i as f32 * 44.,
                    45. + row as f32 * 40.,
                    40.,
                    36.,
                ));
            }
        }
        keys.push(("↑".into(), 744., 165., 40., 36.));
        for (i, name) in ["←", "↓", "→"].into_iter().enumerate() {
            keys.push((name.into(), 700. + i as f32 * 44., 205., 40., 36.));
        }
        let pointer = self.menu.local_point(false, self.cursor);
        let edit = self.inputs.edit.clone();
        let mapping = &self.settings.bindings;
        let group_for = |name: &str| {
            mapping
                .owner(name)
                .map(|(g, _)| g as usize)
                .or_else(|| fixed_group(name))
        };
        let hovered = keys
            .iter()
            .find(|(_, x, y, w, h)| contains(keyboard_rect(*x, *y, *w, *h), pointer))
            .map(|(s, ..)| s.as_str())
            .or_else(|| {
                MOUSE_AREAS
                    .iter()
                    .rev()
                    .find(|(r, _)| contains(*r, pointer))
                    .map(|(_, s)| *s)
            });
        rounded_all_corners(
            f,
            [114., 276., 688., 318.],
            color([244, 251, 238], 0.26),
            12.,
            0.,
        );
        for (i, (x, caption, fill)) in [
            (128., "当前操作", color(INPUT_SELECTED, 1.)),
            (218., "已绑定", color([247, 255, 243], 0.65)),
            (296., "未绑定", color([247, 255, 243], 0.2)),
        ]
        .into_iter()
        .enumerate()
        {
            let swatch = [x, 289., 10., 10.];
            rounded_all_corners(f, swatch, fill, 2., 0.);
            rounded_all_corners(f, swatch, color([56, 123, 91], 0.45), 2., 1.);
            f.text(
                format!("keyboard_legend{i}"),
                caption,
                [x + 15., 283., 68., 23.],
                12.,
                MUTED,
            );
        }
        f.text(
            "shortcut_action_column",
            "操作",
            [820., 278., 115., 20.],
            13.,
            MUTED,
        );
        f.text(
            "shortcut_key_column",
            "键位",
            [945., 278., 155., 20.],
            13.,
            MUTED,
        );
        let row_rect = |i: usize| {
            let gap = if i >= Shortcut::ALL.len() { 5. } else { 0. };
            [813., 302. + i as f32 * 26. + gap, 339., 26.]
        };
        f.rect(
            [817., row_rect(Shortcut::ALL.len())[1] - 3., 332., 1.],
            color([32, 105, 81], 0.18),
        );
        let row_count = Shortcut::ALL.len() + FIXED_GUIDE.len();
        let active = edit
            .as_ref()
            .map(|e| e.group as usize)
            .or_else(|| hovered.and_then(group_for))
            .or_else(|| (0..row_count).find(|i| contains(row_rect(*i), pointer)))
            .unwrap_or(self.settings_design.shortcut);
        let specific = match &edit {
            Some(e) => e
                .conflict
                .as_deref()
                .or_else(|| mapping.get(e.group).get(e.slot).map(String::as_str)),
            None => hovered,
        };
        let selected_input =
            |input: &str| specific.map_or_else(|| group_for(input) == Some(active), |s| s == input);
        for (n, (name, x, y, w, h)) in keys.iter().enumerate() {
            let rect = keyboard_rect(*x, *y, *w, *h);
            let used = group_for(name);
            let selected = selected_input(name);
            rounded(
                f,
                rect,
                if selected {
                    color(INPUT_SELECTED, 1.)
                } else {
                    color([247, 255, 243], if used.is_some() { 0.65 } else { 0.2 })
                },
                3.,
                0.,
            );
            rounded(
                f,
                rect,
                color([56, 123, 91], if used.is_some() { 0.6 } else { 0.2 }),
                3.,
                0.8,
            );
            let size = if name.len() > 6 {
                8.
            } else if name.len() > 3 && rect[2] < 40. {
                9.
            } else {
                11.
            };
            let inset = ((rect[3] - size * 1.5) * 0.5).max(0.);
            f.styled_text(
                format!("keyboard_key{n}"),
                name,
                [rect[0], rect[1] + inset, rect[2], rect[3] - inset],
                size,
                if selected {
                    [248, 255, 237, 255]
                } else if used.is_some() {
                    INK
                } else {
                    [70, 105, 85, 135]
                },
                TextStyle {
                    centered: true,
                    weight: if used.is_some() {
                        Weight::BOLD
                    } else {
                        Weight::NORMAL
                    },
                    ..Default::default()
                },
            );
            if bindings::supported(name) && (mapping.owner(name).is_some() || edit.is_some()) {
                self.buttons.push(Button {
                    rect,
                    action: Action::Binding(BindingAction::Input(name.clone())),
                });
            } else if let Some(index) = used {
                self.buttons.push(Button {
                    rect,
                    action: Action::SettingsShortcut(index),
                });
            }
        }
        draw_mouse_guide(f, selected_input);
        for (rect, input) in MOUSE_AREAS {
            self.buttons.push(Button {
                rect,
                action: Action::Binding(BindingAction::Input(input.into())),
            });
        }
        for i in 0..row_count {
            let rect = row_rect(i);
            let y = rect[1];
            if i == active {
                rounded_all_corners(f, rect, control(true), 5., 0.);
                f.rect([rect[0], y + 6., 2., 14.], color(INPUT_SELECTED, 0.9));
            }
            self.buttons.push(Button {
                rect,
                action: Action::SettingsShortcut(i),
            });
            if let Some(&group) = Shortcut::ALL.get(i) {
                let inputs = mapping.get(group);
                let captions: Vec<_> = inputs
                    .iter()
                    .enumerate()
                    .map(|(slot, input)| {
                        if edit
                            .as_ref()
                            .is_some_and(|e| e.group == group && slot == e.slot)
                        {
                            "录入中"
                        } else if input == "WheelDown"
                            && group == Shortcut::Advance
                            && !self.settings.wheel_advance
                        {
                            "滚轮↓(关)"
                        } else {
                            bindings::label(input)
                        }
                    })
                    .collect();
                let widths: Vec<f32> = captions
                    .iter()
                    .map(|s| {
                        s.chars()
                            .map(|c| if c.is_ascii() { 8. } else { 13. })
                            .sum::<f32>()
                            + 8.
                    })
                    .collect();
                let scale = (180. / widths.iter().sum::<f32>().max(1.)).min(1.);
                let mut x = 943.;
                for (slot, (caption, width)) in captions.iter().zip(widths).enumerate() {
                    let w = width * scale;
                    let hit = [x, y, w, rect[3]];
                    label(
                        f,
                        &format!("shortcut_{i}_slot{slot}"),
                        caption,
                        [x + 2., y + 5., w - 2., 20.],
                        12. * scale,
                        true,
                    );
                    f.rect(
                        [x + 2., y + 21., (w - 5.).max(3.), 0.75],
                        color(INPUT_SELECTED, 0.65),
                    );
                    self.buttons.push(Button {
                        rect: hit,
                        action: Action::Binding(BindingAction::Edit(group, slot)),
                    });
                    x += w;
                }
                if inputs.is_empty() {
                    label(
                        f,
                        &format!("shortcut_empty{i}"),
                        "未绑定",
                        [945., y + 5., 100., 19.],
                        12.,
                        false,
                    );
                }
                label(
                    f,
                    &format!("shortcut_title{i}"),
                    group.title(),
                    [820., y + 4., 121., 22.],
                    13.,
                    false,
                );
                let add = [1126., y, 26., rect[3]];
                let full = inputs.len() >= bindings::LIMIT;
                label(
                    f,
                    &format!("shortcut_add{i}"),
                    if full { "5/5" } else { "＋" },
                    [1128., y + 3., 24., 22.],
                    if full { 12. } else { 16. },
                    false,
                );
                if !full {
                    self.buttons.push(Button {
                        rect: add,
                        action: Action::Binding(BindingAction::Edit(group, inputs.len())),
                    });
                }
            } else {
                let (key, title, _) = FIXED_GUIDE[i - Shortcut::ALL.len()];
                label(
                    f,
                    &format!("shortcut_key{i}"),
                    key,
                    [945., y + 5., 202., 21.],
                    12.,
                    true,
                );
                label(
                    f,
                    &format!("shortcut_title{i}"),
                    title,
                    [820., y + 4., 121., 22.],
                    13.,
                    false,
                );
            }
        }
        f.rect([127., 507., 661., 1.], color([32, 105, 81], 0.2));
        if let Some(edit) = edit {
            let old = mapping.get(edit.group).get(edit.slot);
            let mut tools = vec![("取消", BindingAction::Cancel)];
            let (title, hint) = if let Some(input) = edit.conflict.as_ref() {
                let (other, _) = mapping.owner(input).unwrap();
                let hint = if let Some(old) = old.filter(|s| other.accepts(s)) {
                    tools.push(("交换按键", BindingAction::Confirm));
                    format!(
                        "交换后，「{}」改用 {}。",
                        other.title(),
                        bindings::label(old)
                    )
                } else {
                    tools.push(("改绑到这里", BindingAction::Confirm));
                    format!("改绑后，这个键将用于「{}」。", edit.group.title())
                };
                (
                    format!("{} 已用于「{}」", bindings::label(input), other.title()),
                    hint,
                )
            } else {
                if old.is_some() {
                    tools.push(("解除绑定", BindingAction::Remove));
                }
                (
                    format!("为「{}」设置键位", edit.group.title()),
                    edit.hint.into(),
                )
            };
            label(
                f,
                "keyboard_detail_key",
                &title,
                [129., 517., 485., 29.],
                18.,
                true,
            );
            label(
                f,
                "keyboard_detail",
                &hint,
                [129., 552., 485., 28.],
                14.,
                false,
            );
            for (i, (text, action)) in tools.into_iter().enumerate() {
                let rect = [
                    740. - i as f32 * 87.,
                    534.,
                    if i == 0 { 54. } else { 81. },
                    30.,
                ];
                rounded(f, rect, control(false), 4., 0.);
                if edit.focused_tool == Some(i) {
                    rounded(f, rect, color(INPUT_SELECTED, 0.85), 4., 1.);
                }
                label(
                    f,
                    &format!("binding_tool{i}"),
                    text,
                    [rect[0] + 9., rect[1] + 4., rect[2] - 9., 24.],
                    14.,
                    true,
                );
                self.buttons.push(Button {
                    rect,
                    action: Action::Binding(action),
                });
            }
        } else {
            let (key, description) = if let Some(input) = hovered.filter(|s| group_for(s).is_none())
            {
                (
                    bindings::label(input).to_owned(),
                    "未绑定。点目标操作旁的「＋」可增加键位。",
                )
            } else if let Some(&group) = Shortcut::ALL.get(active) {
                let inputs = mapping.get(group);
                let key = hovered
                    .map(|s| bindings::label(s).to_owned())
                    .unwrap_or_else(|| {
                        inputs
                            .iter()
                            .map(|s| bindings::label(s))
                            .collect::<Vec<_>>()
                            .join(" / ")
                    });
                let note = if hovered == Some("WheelDown")
                    && group == Shortcut::Advance
                    && !self.settings.wheel_advance
                {
                    "当前已关闭滚轮向下推进，可在「阅读与操作」中开启。"
                } else {
                    GROUP_NOTES[active]
                };
                (key, note)
            } else {
                let (k, _, desc) = FIXED_GUIDE[active - Shortcut::ALL.len()];
                (k.into(), desc)
            };
            label(
                f,
                "keyboard_detail_key",
                &key,
                [129., 517., 651., 31.],
                18.,
                true,
            );
            label(
                f,
                "keyboard_detail",
                description,
                [129., 552., 651., 32.],
                14.,
                false,
            );
        }
    }
}

const GROUP_NOTES: [&str; 8] = [
    "显示本句全文，再次使用时进入下一句。",
    "隐藏对话框，再次使用时重新显示。",
    "回到上一句对话。",
    "按住时连续快进，松开后恢复正常阅读。",
    "阅读时打开暂停菜单。",
    "将当前进度写入快速存档位。",
    "回到最近一次快速存档的位置。",
    "在窗口与全屏之间切换。",
];
const FIXED_GUIDE: [(&str, &str, &str); 3] = [
    ("↑ / ↓", "选择选项或菜单", "在剧情选项和菜单之间移动选择。"),
    (
        "Tab / Shift+Tab",
        "切换设置焦点",
        "Tab 前往下一项，Shift+Tab 返回上一项。",
    ),
    (
        "← → / Home End",
        "调整设置滑块",
        "左右键调整滑块，Home / End 移到两端。",
    ),
];
fn fixed_group(input: &str) -> Option<usize> {
    Some(
        Shortcut::ALL.len()
            + match input {
                "↑" | "↓" => 0,
                "Tab" | "Shift" => 1,
                "←" | "→" | "Home" | "End" => 2,
                _ => return None,
            },
    )
}
// Approved canonical sprites, cropped in UV space without modifying artwork.
pub(super) const PORTRAITS: [(&str, [f32; 4]); 18] = [
    ("CGNG10", [306.0, 45.0, 850.0, 850.0]),
    ("CGKY10", [338.0, 37.0, 850.0, 850.0]),
    ("CGKT15B", [299.0, 53.0, 850.0, 850.0]),
    ("CGTM10", [362.0, 46.0, 850.0, 850.0]),
    ("CGFU10", [240.0, 197.0, 850.0, 850.0]),
    ("CGYK10", [302.0, 75.0, 850.0, 850.0]),
    ("CGRY10", [282.0, 74.0, 850.0, 850.0]),
    ("CGSH10", [206.0, 5.0, 850.0, 850.0]),
    ("CGMS10", [320.0, 2.0, 850.0, 850.0]),
    ("CGAK10", [296.0, 0.0, 850.0, 850.0]),
    ("CGSN10", [276.0, 0.0, 850.0, 850.0]),
    ("CGKO10", [302.0, 89.0, 850.0, 850.0]),
    ("CGME10", [300.0, 209.0, 850.0, 850.0]),
    ("CGTS10", [404.0, 83.0, 850.0, 850.0]),
    ("CGYS12", [309.0, 0.0, 850.0, 850.0]),
    ("CGKP10", [319.0, 5.0, 850.0, 850.0]),
    ("CGNY10", [328.0, 0.0, 850.0, 850.0]),
    ("CGBT10", [425.0, 192.0, 590.0, 590.0]),
];

#[cfg(test)]
mod tests {
    use super::super::tests::temporary_ui;
    use super::*;
    use winit::keyboard::{Key, NamedKey};

    #[test]
    fn mouse_guide_links_to_keyboard_actions_without_operating_the_story() {
        let (mut ui, path) = temporary_ui("system-mouse-guide");
        ui.perform(Action::Jump("hill.question".into()));
        ui.perform(Action::Open(View::Settings));
        ui.settings.no_window_animation = true;
        ui.menu.tick(1000, false);
        ui.perform(Action::SettingsTab(4));
        let before = ui.director.snapshot();
        let node = ui.engine.node().id.clone();
        for (point, shortcut, keys) in [
            ((730., 350.), 0, "左键"),
            ((772., 350.), 4, "右键"),
            ((751., 345.), 1, "中键"),
            ((751., 327.), 2, "滚轮↑"),
            ((751., 366.), 0, "滚轮↓"),
        ] {
            ui.pointer_moved(point);
            let frame = ui.frame();
            assert_eq!(
                frame
                    .text
                    .iter()
                    .find(|t| t.id == "keyboard_detail_key")
                    .unwrap()
                    .value,
                keys
            );
            ui.mouse_pressed(winit::event::MouseButton::Left);
            ui.mouse_released(winit::event::MouseButton::Left, &[]);
            assert_eq!(ui.settings_design.shortcut, shortcut);
            assert!(ui.inputs.edit.is_some());
            ui.key_pressed(&Key::Named(NamedKey::Escape));
            assert_eq!(ui.view, View::Settings);
            assert!(!ui.hidden);
            assert_eq!(ui.engine.node().id, node);
            assert_eq!(ui.director.snapshot(), before);
        }
        ui.settings.wheel_advance = false;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .find(|t| t.id == "keyboard_detail")
                .unwrap()
                .value
                .contains("已关闭")
        );
        assert!(
            frame
                .text
                .iter()
                .find(|t| t.id == "shortcut_0_slot2")
                .unwrap()
                .value
                .contains("(关)")
        );
        ui.settings.wheel_advance = true;
        let frame = ui.frame();
        assert!(
            !frame
                .text
                .iter()
                .find(|t| t.id == "keyboard_detail")
                .unwrap()
                .value
                .contains("已关闭")
        );
        std::fs::remove_dir_all(path).ok();
    }

    #[test]
    fn scene_independent_surface_and_sequential_latest_tab_transition() {
        let (mut ui, path) = temporary_ui("settings-native-surface");
        ui.perform(Action::Jump("hill.question".into()));
        ui.perform(Action::Open(View::Settings));
        ui.menu.tick(800, true);
        let first = ui.frame();
        assert!(first.quads.iter().any(|q| q.shape == 3. && q.texture == 0));
        assert!(!first.text.iter().any(|t| t.id.starts_with("display_size")));
        let mut surface = Frame::default();
        ui.settings_surface(&mut surface, [70., 55., 1140., 610.]);
        let daylight = surface.quads[1].clone();
        ui.director.state.resource = "BG021A".into();
        let mut other = Frame::default();
        ui.settings_surface(&mut other, [70., 55., 1140., 610.]);
        assert_eq!(daylight.texture, other.quads[1].texture);
        assert_eq!(daylight.tint, other.quads[1].tint);
        ui.perform(Action::SettingsTab(1));
        ui.settings_design.tick(70, true);
        let outgoing = ui.frame();
        let alpha = outgoing
            .text
            .iter()
            .find(|t| t.id == "display_mode_label")
            .unwrap()
            .color[3];
        ui.perform(Action::SettingsTab(2)); // Latest request replaces the pending page.
        let rapid = ui.frame();
        assert_eq!(
            alpha,
            rapid
                .text
                .iter()
                .find(|t| t.id == "display_mode_label")
                .unwrap()
                .color[3]
        );
        assert!(!rapid.text.iter().any(|t| t.id == "text_speed_label"));
        assert!(ui.panel.sliders.is_empty());
        ui.settings_design.tick(71, true);
        let incoming = ui.frame();
        assert!(!incoming.text.iter().any(|t| t.id == "display_mode_label"));
        assert!(
            incoming
                .text
                .iter()
                .any(|t| t.id == "audio_master_label" || t.id.starts_with("audio_label"))
        );
        assert!(ui.panel.sliders.is_empty());
        ui.settings_design.tick(260, true);
        ui.frame();
        assert!(
            ui.panel
                .sliders
                .iter()
                .any(|s| s.target == SliderTarget::Audio(crate::audio::AudioBus::Music))
        );
        if path.exists() {
            std::fs::remove_dir_all(path).unwrap();
        }
    }

    #[test]
    fn character_switch_keeps_controls_live_and_interpolates_only_the_presentation() {
        let (mut ui, path) = temporary_ui("voice-volume-interpolation");
        ui.change_setting(SettingChange::CharacterVolume(0, -0.6));
        ui.change_setting(SettingChange::CharacterVolume(1, 0.6));
        ui.change_setting(SettingChange::CharacterVolume(2, -0.1));
        ui.perform(Action::Jump("hill.question".into()));
        ui.perform(Action::Open(View::Settings));
        ui.perform(Action::SettingsTab(3));
        ui.menu.tick(1000, true);
        ui.settings_design.tick(400, true);
        let initial = ui.frame();
        let controls = ["voice_enable_label", "voice_volume_label", "voice_restore"];
        let positions: Vec<_> = controls
            .iter()
            .map(|id| initial.text.iter().find(|t| t.id == *id).unwrap().rect)
            .collect();
        let value = |frame: &Frame| {
            frame
                .text
                .iter()
                .find(|t| t.id == "character_volume_value")
                .unwrap()
                .value
                .clone()
        };
        assert_eq!(value(&initial), "40%");
        let saved = std::fs::read(&ui.settings_path).unwrap();
        ui.perform(Action::SelectVoice(1));
        let switched = ui.frame();
        assert_eq!(value(&switched), "40%");
        for (id, rect) in controls.iter().zip(&positions) {
            let text = switched.text.iter().find(|t| t.id == *id).unwrap();
            assert_eq!(&text.rect, rect);
            assert_eq!(text.color[3], 255);
        }
        assert!(
            ui.panel
                .sliders
                .iter()
                .any(|s| s.target == SliderTarget::Character(1))
        );
        ui.settings_design.tick(60, true);
        let early = ui.frame();
        assert_eq!(value(&early), "59%");
        ui.settings_design.tick(60, true);
        assert_eq!(value(&ui.frame()), "100%");
        assert!((ui.settings.audio.character_volumes[1] - 1.6).abs() < 0.001);
        assert_eq!(std::fs::read(&ui.settings_path).unwrap(), saved);
        ui.perform(Action::SelectVoice(2)); // Reverse from the value currently on screen.
        assert_eq!(value(&ui.frame()), "100%");
        ui.settings_design.tick(120, true);
        assert_eq!(value(&ui.frame()), "95%");
        assert_eq!(std::fs::read(&ui.settings_path).unwrap(), saved);
        let slider = *ui
            .panel
            .sliders
            .iter()
            .find(|s| s.target == SliderTarget::Character(2))
            .unwrap();
        ui.pointer_moved((
            slider.rect[0] + 8. + (slider.rect[2] - 16.) * 0.35,
            slider.rect[1] + 18.,
        ));
        ui.slider_pressed();
        assert_eq!(value(&ui.frame()), "70%");
        assert_eq!(std::fs::read(&ui.settings_path).unwrap(), saved);
        assert!(ui.finish_slider());
        let persisted = crate::settings::Settings::load(&ui.settings_path).unwrap();
        for (actual, expected) in persisted.audio.character_volumes[..3]
            .iter()
            .zip([0.4, 1.6, 0.7])
        {
            assert!((actual - expected).abs() < 0.001);
        }
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn selected_character_volume_scroll_and_scoped_reset_persist() {
        let (mut ui, path) = temporary_ui("settings-native-voices");
        ui.perform(Action::Jump("hill.question".into()));
        ui.perform(Action::Open(View::Pause));
        ui.perform(Action::Open(View::Settings));
        ui.settings.no_window_animation = true;
        ui.menu.tick(1000, false);
        ui.perform(Action::SettingsTab(3));
        ui.frame();
        ui.perform(Action::SelectVoice(1));
        ui.change_setting(SettingChange::CharacterVolume(1, 0.7));
        ui.change_setting(SettingChange::CharacterEnabled(1));
        ui.perform(Action::SelectVoice(0));
        ui.change_setting(SettingChange::CharacterVolume(0, -0.3));
        let saved = crate::settings::Settings::load(&ui.settings_path).unwrap();
        assert!((saved.audio.character_volumes[1] - 1.7).abs() < 0.001);
        assert!(!saved.audio.character_enabled[1]);
        assert!((saved.audio.character_volumes[0] - 0.7).abs() < 0.001);
        ui.perform(Action::RequestReset(ResetScope::Character(1)));
        ui.perform(Action::ConfirmReset);
        assert_eq!(ui.settings.audio.character_volumes[1], 1.);
        assert!(ui.settings.audio.character_enabled[1]);
        assert!((ui.settings.audio.character_volumes[0] - 0.7).abs() < 0.001);
        ui.settings_key(&Key::Named(NamedKey::PageDown));
        ui.settings_design.tick(0, false);
        let f = ui.frame();
        assert!(
            ui.buttons
                .iter()
                .any(|b| matches!(b.action, Action::SelectVoice(19)))
        );
        for t in f.text.iter().filter(|t| {
            t.id.strip_prefix("voice_select")
                .is_some_and(|suffix| suffix.parse::<usize>().is_ok())
        }) {
            assert!(t.clip.is_some());
        }
        ui.perform(Action::SelectVoice(19));
        let f = ui.frame();
        assert!(f.text.iter().any(|t| t.id == "voice_portrait_placeholder"));
        ui.perform(Action::ReturnFromSettings);
        assert_eq!(ui.view, View::Play);
        assert_eq!(ui.engine.node().id, "hill.question");
        std::fs::remove_dir_all(path).unwrap();
    }
}
