//! Native presentation for the settings design, sharing the real preferences and audio paths.
use super::settings::{SETTINGS_TABS, SettingChange};
use super::settings_input::{ResetScope, SLIDER_END_INSET, SliderHit, SliderTarget};
use super::{Action, Button, Frame, Rect, Ui, View, contains};
use crate::audio::{PreviewMix, VOICE_CHARACTERS};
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
fn line(f: &mut Frame, a: [f32; 2], b: [f32; 2], tint: [f32; 4]) {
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

fn tab_icon(f: &mut Frame, index: usize, x: f32, y: f32, ink: [f32; 4]) {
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

const TAB_RAIL: Rect = [110., 174., 1060., 46.];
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
const MOUSE_WHEEL_DOWN: usize = 11;
const MOUSE_AREAS: [(Rect, usize); 5] = [
    ([710., 333., 34., 54.], 0),
    ([758., 333., 34., 54.], 4),
    ([742., 342., 19., 17.], 1),
    ([742., 327., 19., 15.], 2),
    ([742., 359., 19., 14.], MOUSE_WHEEL_DOWN),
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
fn draw_mouse_guide(f: &mut Frame, active: usize) {
    let [x, y] = mouse_reference_point([131., 187.]);
    f.rect([x, y, 149. * 0.7, 218. * 0.7], color(INPUT_SELECTED, 1.));
    let shell = f.quads.last_mut().unwrap();
    shell.shape = match active {
        0 => 6.,
        4 => 7.,
        _ => 5.,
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
    let wheel_selected = matches!(active, 1 | 2 | MOUSE_WHEEL_DOWN);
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
    fn snap(&mut self, value: f32) {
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
        if !self.initialized {
            return;
        }
        self.elapsed = if animated {
            self.elapsed.saturating_add(delta).min(Self::DURATION)
        } else {
            Self::DURATION
        };
        let t = self.elapsed as f32 / Self::DURATION as f32;
        let amount = t * t * (3. - 2. * t);
        self.value = self.from + (self.target - self.from) * amount;
        if self.elapsed == Self::DURATION {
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
    pub display_mode_selection: ValueMotion,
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
            display_mode_selection: ValueMotion::default(),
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
        self.shortcut = index.min(SHORTCUTS.len() - 1);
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
        self.display_mode_selection.tick(delta, animated);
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
            && self.font_dropdown.is_none()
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
        f.image([961., 105., 141., 33.], TITLE_WORDMARK_TEXTURE, 0.64);
        let tint = color([36, 75, 64], 0.85);
        line(f, [125., 111.], [113., 123.], tint);
        line(f, [113., 123.], [125., 135.], tint);
        self.buttons.push(Button {
            rect: [100., 97., 40., 48.],
            action: Action::Back,
        });
        line(f, [1141., 111.], [1155., 125.], tint);
        line(f, [1155., 111.], [1141., 125.], tint);
        self.buttons.push(Button {
            rect: [1128., 97., 40., 40.],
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
        let center = motion.center();
        let width = 152. * (1. + 0.13 * stretch);
        let height = 41. * (1. - 0.13 * stretch);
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
            let divider = x - 7.5;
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
            SliderTarget::FontColor(..) => (displayed.round() as u32).to_string(),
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
        let rect = [337., 626., 204., 34.];
        let hover = contains(rect, self.menu.local_point(false, self.cursor));
        f.text(
            "settings_page_reset",
            "↶  恢复本页默认",
            [345., 633., 195., 28.],
            16.,
            if hover { ACCENT } else { MUTED },
        );
        self.buttons.push(Button {
            rect,
            action: Action::RequestReset(ResetScope::Page(self.settings_tab)),
        });
        let rect = [948., 623., 212., 40.];
        let hover = contains(rect, self.menu.local_point(false, self.cursor));
        rounded(
            f,
            rect,
            color(if hover { [29, 96, 74] } else { [36, 111, 87] }, 1.),
            18.,
            0.,
        );
        let white = color([246, 252, 236], 1.);
        line(f, [964., 639.], [964., 652.], white);
        line(f, [964., 639.], [975., 645.5], white);
        line(f, [975., 645.5], [964., 652.], white);
        let title = if self.previous == View::Title {
            "返回标题"
        } else {
            "返回游戏"
        };
        f.styled_text(
            "settings_return",
            title,
            [986., 634., 115., 30.],
            18.,
            [246, 252, 236, 255],
            TextStyle {
                weight: Weight::SEMIBOLD,
                ..Default::default()
            },
        );
        f.text(
            "settings_return_key",
            "Esc",
            [1113., 637., 40., 23.],
            13.,
            [232, 243, 215, 190],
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
            [120., 235., 320., 35.],
            24.,
            true,
        );
        label(
            f,
            "keyboard_hint",
            "悬停或点击键盘、鼠标查看功能",
            [450., 242., 340., 26.],
            14.,
            false,
        );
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
        let mut active = self.settings_design.shortcut;
        for (name, x, y, w, h) in &keys {
            let rect = keyboard_rect(*x, *y, *w, *h);
            if contains(rect, pointer) {
                if let Some(index) = key_mapping(name) {
                    active = index;
                }
            }
        }
        for (rect, shortcut) in MOUSE_AREAS {
            if contains(rect, pointer) {
                active = shortcut;
            }
        }
        for i in 0..SHORTCUTS.len() {
            if contains([817., 274. + i as f32 * 21., 330., 21.], pointer) {
                active = i;
            }
        }
        for (n, (name, x, y, w, h)) in keys.iter().enumerate() {
            let rect = keyboard_rect(*x, *y, *w, *h);
            let used = key_mapping(name);
            let selected = used == Some(active) || active == 10 && name == "←";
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
            if let Some(index) = used {
                self.buttons.push(Button {
                    rect,
                    action: Action::SettingsShortcut(index),
                });
            }
        }
        draw_mouse_guide(f, active);
        for (rect, shortcut) in MOUSE_AREAS {
            self.buttons.push(Button {
                rect,
                action: Action::SettingsShortcut(shortcut),
            });
        }
        for (i, (key, title, _)) in SHORTCUTS.iter().enumerate() {
            let rect = [817., 274. + i as f32 * 21., 330., 21.];
            if i == active {
                f.rect(rect, control(true));
            }
            label(
                f,
                &format!("shortcut_key{i}"),
                key,
                [824., rect[1] + 5., 139., 24.],
                12.,
                true,
            );
            label(
                f,
                &format!("shortcut_title{i}"),
                if i == MOUSE_WHEEL_DOWN && !self.settings.wheel_advance {
                    "推进对话（已关闭）"
                } else {
                    title
                },
                [966., rect[1] + 4., 182., 25.],
                14.,
                false,
            );
            self.buttons.push(Button {
                rect,
                action: Action::SettingsShortcut(i),
            });
        }
        label(
            f,
            "keyboard_detail_key",
            SHORTCUTS[active].0,
            [120., 493., 190., 25.],
            14.,
            true,
        );
        label(
            f,
            "keyboard_detail",
            if active == MOUSE_WHEEL_DOWN && !self.settings.wheel_advance {
                "当前已关闭滚轮向下推进，可在「阅读与操作」中开启。"
            } else {
                SHORTCUTS[active].2
            },
            [303., 493., 485., 35.],
            13.,
            false,
        );
        f.rect([120., 537., 1025., 1.], color([32, 105, 81], 0.22));
        label(
            f,
            "reduce_cpu_label",
            "节能模式",
            [120., 552., 270., 30.],
            18.,
            true,
        );
        label(
            f,
            "reduce_cpu_note",
            "降低资源占用，动画帧率降至 30 帧。",
            [120., 582., 285., 28.],
            13.,
            false,
        );
        self.settings_toggle(
            f,
            "reduce_cpu",
            420.,
            551.,
            self.settings.reduce_cpu,
            SettingChange::ReduceCpu,
        );
        label(
            f,
            "keep_audio_alive_label",
            "保持音频设备唤醒",
            [560., 552., 290., 30.],
            18.,
            true,
        );
        label(
            f,
            "keep_audio_alive_note",
            "声音启动有延迟或杂音时可尝试开启。",
            [560., 582., 300., 28.],
            13.,
            false,
        );
        self.settings_toggle(
            f,
            "keep_audio_alive",
            870.,
            551.,
            self.settings.audio.keep_device_alive,
            SettingChange::KeepDeviceAlive,
        );
        self.button(
            f,
            "settings_reset",
            "恢复全部设置…",
            [996., 552., 150., 40.],
            Action::RequestReset(ResetScope::All),
            true,
            false,
        );
        f.text.last_mut().unwrap().size = 15.;
    }
}

const SHORTCUTS: [(&str, &str, &str); 12] = [
    (
        "Enter / 左键",
        "推进对话 / 确认",
        "回车或左键可推进对话，也可确认菜单和剧情选项。",
    ),
    (
        "Space / H / 中键",
        "隐藏 / 显示对话框",
        "阅读时，空格、H 或鼠标中键可隐藏或显示对话框。",
    ),
    (
        "← / 退格 / 滚轮↑",
        "回看上一句",
        "阅读时，←、退格或上滚可回看上一句对话。",
    ),
    ("Ctrl", "按住快进", "按住 Ctrl 快进，松开后恢复正常阅读。"),
    (
        "Esc / 右键",
        "暂停菜单 / 返回",
        "阅读时打开暂停菜单，在其他界面返回。",
    ),
    ("F5", "快速存档", "阅读时保存到快速存档位置。"),
    ("F9", "读取快速存档", "读取最近一次快速存档。"),
    ("F11", "切换全屏", "在窗口与全屏显示之间切换。"),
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
    (
        "滚轮↓",
        "推进对话",
        "阅读时下滚推进对话，可在「阅读与操作」中开关。",
    ),
];
fn key_mapping(key: &str) -> Option<usize> {
    Some(match key {
        "Enter" => 0,
        "Space" | "H" => 1,
        "←" | "Backspace" => 2,
        "Ctrl" => 3,
        "Esc" => 4,
        "F5" => 5,
        "F9" => 6,
        "F11" => 7,
        "↑" | "↓" => 8,
        "Tab" | "Shift" => 9,
        "→" | "Home" | "End" => 10,
        _ => return None,
    })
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
            ((730., 350.), 0, "Enter / 左键"),
            ((772., 350.), 4, "Esc / 右键"),
            ((751., 345.), 1, "Space / H / 中键"),
            ((751., 327.), 2, "← / 退格 / 滚轮↑"),
            ((751., 366.), 11, "滚轮↓"),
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
            ui.mouse_released(winit::event::MouseButton::Left);
            assert_eq!(ui.settings_design.shortcut, shortcut);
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
                .find(|t| t.id == "shortcut_title11")
                .unwrap()
                .value
                .contains("已关闭")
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
