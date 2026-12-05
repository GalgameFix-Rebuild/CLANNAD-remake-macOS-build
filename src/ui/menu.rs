//! Scene-aware menu surfaces and a reversible, presentation-only drawer clock.
use super::*;
use crate::render::{Quad, Text};
use clannad_remake::{asset_data::AssetData, assets::decode_image};
use glyphon::Weight;
use std::collections::HashMap;
use winit::keyboard::{Key, NamedKey};

pub(super) fn is_menu(view: View) -> bool {
    !matches!(view, View::Play | View::Title | View::Extras | View::MusicRoom | View::CgGallery | View::Achievements | View::Timeline)
}
const PANEL: Rect = [26., 30., 330., 660.];
const SHEET: Rect = [70., 55., 1140., 610.];
const ROWS: [f32; 6] = [218., 286., 341., 396., 471., 526.];

#[derive(Clone, Copy, Debug)]
pub(super) struct Palette {
    pub dark: bool,
    pub paper: [f32; 3],
    pub ink: [u8; 4],
}
impl Palette {
    fn from_rgb(pixels: impl Iterator<Item = [u8; 3]>) -> Self {
        let mut values = Vec::new();
        let mut sum = [0f32; 3];
        for rgb in pixels {
            let linear = rgb.map(|v| {
                let c = v as f32 / 255.;
                if c <= 0.04045 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            });
            values.push(linear[0] * 0.2126 + linear[1] * 0.7152 + linear[2] * 0.0722);
            for i in 0..3 {
                sum[i] += rgb[i] as f32;
            }
        }
        if values.is_empty() {
            return Self::from_rgb(std::iter::once([0, 0, 0]));
        }
        values.sort_by(f32::total_cmp);
        let count = values.len() as f32;
        let dark =
            values[values.len() / 2] * 0.65 + values.iter().sum::<f32>() / count * 0.35 < 0.18;
        Self {
            dark,
            paper: sum.map(|v| {
                if dark {
                    (v / count * 0.28 + 5.) / 255.
                } else {
                    (v / count * 0.08 + 230.) / 255.
                }
            }),
            ink: if dark {
                [255, 255, 255, 255]
            } else {
                [12, 22, 32, 255]
            },
        }
    }
    fn tint(self, alpha: f32) -> [f32; 4] {
        // Artwork and blend targets are sRGB; tint uniforms are linear RGB.
        let linear = self.paper.map(|c| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        });
        [linear[0], linear[1], linear[2], alpha]
    }
    fn line(self, alpha: f32) -> [f32; 4] {
        if self.dark {
            [0.70, 0.82, 0.91, alpha]
        } else {
            [0.34, 0.47, 0.57, alpha]
        }
    }
    fn foreground(self, alpha: f32) -> [f32; 4] {
        let rgb = [self.ink[0], self.ink[1], self.ink[2]].map(|v| {
            let c = v as f32 / 255.;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        });
        [rgb[0], rgb[1], rgb[2], alpha]
    }
    fn selected(self, alpha: f32) -> [f32; 4] {
        if self.dark {
            [0.035, 0.10, 0.16, alpha * 0.94]
        } else {
            [0.40, 0.61, 0.76, alpha * 0.65]
        }
    }
}

#[derive(Clone)]
struct Layer {
    quads: Vec<Quad>,
    text: Vec<Text>,
    overlay: Option<(usize, usize)>,
    pause: bool,
    stationary: Option<(usize, usize)>,
}
#[derive(Clone, Copy)]
struct SurfaceTransform {
    center: [f32; 2],
    dx: f32,
    scale: f32,
}
impl SurfaceTransform {
    fn point(self, point: [f32; 2]) -> [f32; 2] {
        [
            self.center[0] + (point[0] - self.center[0]) * self.scale + self.dx,
            self.center[1] + (point[1] - self.center[1]) * self.scale,
        ]
    }
    fn rect(self, rect: Rect) -> Rect {
        let [x, y] = self.point([rect[0], rect[1]]);
        [x, y, rect[2] * self.scale, rect[3] * self.scale]
    }
    fn inverse_point(self, point: (f32, f32)) -> (f32, f32) {
        (
            self.center[0] + (point.0 - self.center[0] - self.dx) / self.scale,
            self.center[1] + (point.1 - self.center[1]) / self.scale,
        )
    }
}
struct SurfaceMotion {
    amount: f32,
    target: f32,
    from: f32,
    elapsed: f32,
    scale: f32,
    from_scale: f32,
}
impl Default for SurfaceMotion {
    fn default() -> Self {
        Self {
            amount: 0.,
            target: 0.,
            from: 0.,
            elapsed: 0.,
            scale: 1.,
            from_scale: 1.,
        }
    }
}
impl SurfaceMotion {
    fn change(&mut self, visible: bool, animate: bool, pause: bool) {
        let target = if visible { 1. } else { 0. };
        if target != self.target {
            self.from = self.amount;
            self.target = target;
            self.elapsed = 0.;
            if visible && self.amount == 0. {
                self.scale = if pause { 0.94 } else { 0.92 };
            }
            self.from_scale = self.scale;
        }
        if !animate {
            self.amount = target;
            self.scale = 1.;
        }
    }
    /// Return unused time so the next surface can start in the same frame.
    fn tick(&mut self, delta: f32, animate: bool, pause: bool) -> f32 {
        if !animate {
            self.amount = self.target;
            self.scale = 1.;
            return delta;
        }
        if self.amount == self.target && (self.target == 0. || self.scale == 1.) {
            return delta;
        }
        let entering = self.target > 0.;
        let duration = if entering {
            if pause { 340. } else { 300. }
        } else {
            320.
        };
        let used = delta.min((duration - self.elapsed).max(0.));
        self.elapsed += used;
        if entering {
            let t = (self.elapsed / duration).min(1.);
            let ease = 1. - (1. - t).powi(3);
            self.amount = self.from + (self.target - self.from) * ease;
            self.scale = self.from_scale + (1. - self.from_scale) * ease;
        } else {
            let shrink = (self.elapsed / 110.).min(1.);
            self.scale = self.from_scale + (0.94 - self.from_scale) * (1. - (1. - shrink).powi(3));
            let t = ((self.elapsed - 110.) / 210.).clamp(0., 1.);
            self.amount = self.from * (1. - t * t * (3. - 2. * t));
        }
        delta - used
    }
    fn hidden(&self) -> bool {
        self.amount == 0. && self.target == 0.
    }
}
pub(super) struct MenuState {
    pub amount: f32,
    target: f32,
    from: f32,
    elapsed: f32,
    duration: f32,
    view: View,
    drawer: SurfaceMotion,
    sheet: SurfaceMotion,
    drawer_layer: Option<Layer>,
    sheet_layer: Option<Layer>,
    pub(super) palette: Palette,
    themes: HashMap<usize, Palette>,
    pub selection: usize,
    pub keyboard: bool,
    selection_y: f32,
    emphasis: [f32; 6],
    stationary_start: Option<(usize, usize)>,
}
impl Default for MenuState {
    fn default() -> Self {
        Self {
            amount: 0.,
            target: 0.,
            from: 0.,
            elapsed: 0.,
            duration: 0.,
            view: View::Title,
            drawer: SurfaceMotion::default(),
            sheet: SurfaceMotion::default(),
            drawer_layer: None,
            sheet_layer: None,
            palette: Palette::from_rgb(std::iter::once([235, 242, 248])),
            themes: HashMap::new(),
            selection: 0,
            keyboard: false,
            selection_y: ROWS[0],
            emphasis: [1., 0., 0., 0., 0., 0.],
            stationary_start: None,
        }
    }
}
impl MenuState {
    pub fn needs_sync(&self, view: View) -> bool {
        self.view != view
    }
    pub fn closing(&self) -> bool {
        self.target == 0. && self.amount > 0.
    }
    pub fn change(&mut self, view: View, animate: bool) {
        let target = if is_menu(view) { 1. } else { 0. };
        let fresh_pause = view == View::Pause && self.target == 0. && self.amount == 0.;
        self.view = view;
        self.drawer.change(view == View::Pause, animate, true);
        self.sheet
            .change(is_menu(view) && view != View::Pause, animate, false);
        if matches!(view, View::Title | View::Extras | View::MusicRoom | View::CgGallery | View::Achievements | View::Timeline) {
            self.amount = 0.;
            self.target = 0.;
            self.drawer = SurfaceMotion::default();
            self.sheet = SurfaceMotion::default();
            self.drawer_layer = None;
            self.sheet_layer = None;
            return;
        }
        if target != self.target {
            self.from = self.amount;
            self.target = target;
            self.elapsed = 0.;
            self.duration = if target > 0. { 440. } else { 320. };
        }
        if !animate {
            self.amount = target;
        }
        if fresh_pause {
            self.selection = 0;
            self.keyboard = false;
            self.selection_y = ROWS[0];
            self.emphasis = [1., 0., 0., 0., 0., 0.];
        }
    }
    fn select(&mut self, index: usize) -> bool {
        if self.selection == index {
            return false;
        }
        self.selection = index;
        true
    }
    pub fn tick(&mut self, delta: u64, animate: bool) -> bool {
        let closing = self.closing();
        // Complete the departure before revealing the destination. On reversal,
        // the visible surface keeps its current position and scale.
        if self.view == View::Pause {
            let remaining = self.sheet.tick(delta as f32, animate, false);
            if self.sheet.hidden() {
                self.drawer.tick(remaining, animate, true);
            }
        } else if is_menu(self.view) {
            let remaining = self.drawer.tick(delta as f32, animate, true);
            if self.drawer.hidden() {
                self.sheet.tick(remaining, animate, false);
            }
        } else {
            self.drawer.tick(delta as f32, animate, true);
            self.sheet.tick(delta as f32, animate, false);
        }
        if self.drawer.hidden() {
            self.drawer_layer = None;
        }
        if self.sheet.hidden() {
            self.sheet_layer = None;
        }
        let blend = if animate {
            1. - (-(delta as f32) / 65.).exp()
        } else {
            1.
        };
        let y = ROWS[self.selection];
        self.selection_y += (y - self.selection_y) * blend;
        if (y - self.selection_y).abs() < 0.05 {
            self.selection_y = y;
        }
        for (index, emphasis) in self.emphasis.iter_mut().enumerate() {
            let target = if index == self.selection { 1. } else { 0. };
            *emphasis += (target - *emphasis) * blend;
            if (*emphasis - target).abs() < 0.001 {
                *emphasis = target;
            }
        }
        if !animate {
            self.amount = self.target;
        } else if self.amount != self.target {
            self.elapsed += delta as f32;
            let t = (self.elapsed / self.duration.max(1.)).min(1.);
            let ease = if self.target > self.from {
                1. - (1. - t).powi(3)
            } else {
                t * t * (3. - 2. * t)
            };
            self.amount = self.from + (self.target - self.from) * ease;
        }
        closing && !self.closing()
    }
    pub fn offset(&self, pause: bool) -> f32 {
        if pause {
            -(PANEL[0] + PANEL[2] + 20.) * (1. - self.drawer.amount)
        } else {
            24. * (1. - self.sheet.amount)
        }
    }
    fn transform(&self, pause: bool) -> SurfaceTransform {
        let motion = if pause { &self.drawer } else { &self.sheet };
        let [x, y, w, h] = if pause { PANEL } else { SHEET };
        SurfaceTransform {
            center: [x + w * 0.5, y + h * 0.5],
            dx: self.offset(pause),
            scale: motion.scale,
        }
    }
    pub fn local_point(&self, pause: bool, point: (f32, f32)) -> (f32, f32) {
        self.transform(pause).inverse_point(point)
    }
    pub fn local_rect(&self, pause: bool, rect: Rect) -> Rect {
        let transform = self.transform(pause);
        let (x, y) = transform.inverse_point((rect[0], rect[1]));
        [x, y, rect[2] / transform.scale, rect[3] / transform.scale]
    }
    pub fn pointer_ready(&self) -> bool {
        !is_menu(self.view)
            || if self.view == View::Pause {
                self.sheet.hidden()
            } else {
                self.drawer.hidden()
            }
    }
    fn palette(&mut self, texture: usize, bytes: Option<AssetData>, fallback: [u8; 3]) -> Palette {
        if let Some(bytes) = bytes {
            *self.themes.entry(texture).or_insert_with(|| {
                decode_image(bytes)
                    .map(|im| {
                        Palette::from_rgb(
                            im.resize_exact(64, 36, image::imageops::FilterType::Triangle)
                                .to_rgb8()
                                .pixels()
                                .map(|p| p.0),
                        )
                    })
                    .unwrap_or_else(|error| {
                        if matches!(bytes, AssetData::External { .. }) {
                            eprintln!("artwork texture {texture}: {error:#}");
                        }
                        Palette::from_rgb(std::iter::once(fallback))
                    })
            })
        } else {
            Palette::from_rgb(std::iter::once(fallback))
        }
    }
}

fn source(ui: &Ui) -> (usize, Option<AssetData>, [f32; 2], [u8; 3]) {
    if ui.title_background() {
        let art = ui.title_art();
        return (art.texture, Some(art.bytes), art.size, [230, 240, 235]);
    }
    let resource = ui
        .director
        .state
        .transition
        .as_ref()
        .filter(|t| t.progress(ui.director.now_ms) < 0.5)
        .map_or(ui.director.state.resource.as_str(), |t| t.from.as_str());
    if let Some(art) = clannad_remake::assets::art(resource) {
        return (art.texture, Some(art.bytes), art.size, [128, 128, 128]);
    }
    if resource == "AKA" {
        return (0, None, [1280., 720.], [255, 0, 0]);
    }
    let scene = resource_scene(resource);
    let bytes: Option<AssetData> = match scene {
        Scene::Hill => Some(AssetData::Embedded(include_bytes!("../../assets/art/hill.png"))),
        Scene::Snow => Some(AssetData::Embedded(include_bytes!("../../assets/art/opening-v3/snow.png"))),
        Scene::Road => Some(AssetData::Embedded(include_bytes!("../../assets/art/opening-v3/road.png"))),
        Scene::Gate => Some(AssetData::Embedded(include_bytes!("../../assets/art/opening-v3/gate.png"))),
        Scene::Sky => Some(AssetData::Embedded(include_bytes!("../../assets/art/opening-v3/sky.png"))),
        Scene::NagisaA => Some(AssetData::Embedded(include_bytes!("../../assets/art/opening-v3/nagisa-a.png"))),
        Scene::NagisaB => Some(AssetData::Embedded(include_bytes!("../../assets/art/opening-v3/nagisa-b.png"))),
        Scene::NagisaC => Some(AssetData::Embedded(include_bytes!("../../assets/art/opening-v3/nagisa-c.png"))),
        Scene::NagisaD => Some(AssetData::Embedded(include_bytes!("../../assets/art/opening-v3/nagisa-d.png"))),
        Scene::NagisaE => Some(AssetData::Embedded(include_bytes!("../../assets/art/opening-v4/nagisa-e.png"))),
        Scene::Uphill => Some(AssetData::Embedded(include_bytes!("../../assets/art/opening-v4/uphill.png"))),
        _ => None,
    };
    (
        crate::render::scene_texture(scene),
        bytes,
        [1280., 720.],
        if scene == Scene::White {
            [255; 3]
        } else {
            [0; 3]
        },
    )
}
fn cover(size: [f32; 2], rect: Rect) -> Rect {
    let scale = (rect[2] / size[0]).max(rect[3] / size[1]);
    let w = rect[2] / (size[0] * scale);
    let h = rect[3] / (size[1] * scale);
    [(1. - w) * 0.5, (1. - h) * 0.5, w, h]
}
fn rounded(f: &mut Frame, rect: Rect, tint: [f32; 4], border: f32) {
    f.rect(rect, tint);
    f.quads.last_mut().unwrap().rounding = [30., border];
}
fn line(f: &mut Frame, a: [f32; 2], b: [f32; 2], color: [f32; 4]) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    f.rect([a[0], a[1], dx.hypot(dy), 1.7], color);
    let q = f.quads.last_mut().unwrap();
    q.rotation = dy.atan2(dx);
    q.pivot = a;
}
fn icon(f: &mut Frame, index: usize, x: f32, y: f32, color: [f32; 4]) {
    let paths: &[&[[f32; 2]]] = match index {
        0 => &[&[[3., 1.], [13., 8.], [3., 15.], [3., 1.]]],
        1 => &[
            &[
                [3., 0.],
                [13., 0.],
                [13., 17.],
                [8., 13.],
                [3., 17.],
                [3., 0.],
            ],
            &[[6., 4.], [10., 4.]],
        ],
        2 => &[
            &[
                [0., 3.],
                [6., 3.],
                [9., 6.],
                [16., 6.],
                [16., 16.],
                [0., 16.],
                [0., 3.],
            ],
            &[[0., 9.], [16., 9.]],
        ],
        3 => &[
            &[
                [1., 5.],
                [5., 1.],
                [12., 1.],
                [16., 5.],
                [16., 12.],
                [12., 16.],
                [5., 16.],
                [1., 12.],
            ],
            &[[0., 0.], [0., 6.], [6., 6.]],
            &[[8., 4.], [8., 9.], [12., 11.]],
        ],
        4 => &[
            &[[0., 4.], [16., 4.]],
            &[[0., 13.], [16., 13.]],
            &[[5., 1.], [5., 7.]],
            &[[11., 10.], [11., 16.]],
        ],
        _ => &[
            &[[7., 0.], [1., 0.], [1., 17.], [7., 17.]],
            &[[7., 8.], [17., 8.]],
            &[[12., 3.], [17., 8.], [12., 13.]],
        ],
    };
    for path in paths {
        for pair in path.windows(2) {
            line(
                f,
                [x + pair[0][0], y + pair[0][1]],
                [x + pair[1][0], y + pair[1][1]],
                color,
            );
        }
    }
}

impl Ui {
    pub(super) fn menu_control(&self, selected: bool) -> [f32; 4] {
        if matches!(self.view, View::Settings | View::Fonts) {
            return super::settings_design::control(selected);
        }
        if self.menu.palette.dark {
            [0.025, 0.055, 0.08, if selected { 0.92 } else { 0.55 }]
        } else {
            [0.58, 0.70, 0.80, if selected { 0.28 } else { 0.12 }]
        }
    }
    pub(super) fn menu_accent(&self, alpha: f32) -> [f32; 4] {
        if matches!(self.view, View::Settings | View::Fonts) {
            return super::settings_design::color([11, 101, 83], alpha);
        }
        self.menu.palette.line(alpha)
    }
    pub(super) fn menu_scene_is_dark(&mut self) -> bool {
        let (texture, bytes, _, fallback) = source(self);
        self.menu.palette(texture, bytes, fallback).dark
    }
    pub(super) fn menu_view_changed(&mut self) {
        if matches!(self.view, View::TitleConfirm | View::QuitConfirm) {
            self.menu.stationary_start = None;
            self.open_navigation_confirmation();
        }
        if self.view == View::Credits {
            self.credits = super::credits::State::default();
        }
        if matches!(self.view, View::History | View::Credits) {
            self.menu.stationary_start = None;
        }
        if matches!(self.view, View::Save | View::Load) {
            self.open_archive();
        }
        self.menu
            .change(self.view, !self.settings.no_window_animation);
        if self.menu.closing() {
            self.audio.pause_scene_audio();
        }
    }
    pub(super) fn menu_scene_art(&self) -> (usize, Rect) {
        let (texture, _, size, _) = source(self);
        (texture, cover(size, [0., 0., 1280., 720.]))
    }

    pub(super) fn menu_surface(&mut self, f: &mut Frame, rect: Rect) {
        self.menu.stationary_start = None;
        if matches!(self.view, View::Settings | View::Fonts) {
            self.settings_surface(f, rect);
            return;
        }
        let (texture, bytes, size, fallback) = source(self);
        let palette = self.menu.palette(texture, bytes, fallback);
        self.menu.palette = palette;
        rounded(
            f,
            [rect[0] + 2., rect[1] + 8., rect[2], rect[3]],
            [0.02, 0.06, 0.10, 0.12],
            0.,
        );
        if bytes.is_some() {
            f.image(rect, texture, 1.);
            let q = f.quads.last_mut().unwrap();
            q.uv = cover(size, rect);
            q.rounding = [30., 0.];
        } else {
            rounded(
                f,
                rect,
                [
                    fallback[0] as f32 / 255.,
                    fallback[1] as f32 / 255.,
                    fallback[2] as f32 / 255.,
                    1.,
                ],
                0.,
            );
        }
        let pause = self.view == View::Pause;
        let (a, b) = match (palette.dark, pause) {
            (true, true) => (0.50, 0.20),
            (false, true) => (0.78, 0.48),
            (true, false) => (0.85, 0.74),
            (false, false) => (0.90, 0.80),
        };
        // Keep the artwork/veil balance fixed throughout the transition. Both
        // belong to one surface, so only its final opacity should be animated.
        let background = f.quads.last_mut().unwrap();
        background.overlay_tint = palette.tint(a);
        background.bottom_overlay_tint = palette.tint(b);
        rounded(f, rect, palette.line(0.72), 1.2);
        rounded(
            f,
            [rect[0] + 1.5, rect[1] + 1.5, rect[2] - 3., rect[3] - 3.],
            [0.89, 0.96, 1., if palette.dark { 0.12 } else { 0.35 }],
            0.7,
        );
    }
    pub(super) fn pause_menu(&mut self, f: &mut Frame) {
        // The backdrop stays fixed while the drawer moves. Its controls take hit priority.
        self.buttons.push(Button {
            rect: self
                .menu
                .local_rect(true, [0., 0., crate::render::W, crate::render::H]),
            action: Action::Back,
        });
        self.menu_surface(f, PANEL);
        let p = self.menu.palette;
        f.image(
            [55., 63., 86., 20.],
            crate::render::TITLE_WORDMARK_TEXTURE,
            0.8,
        );
        if p.dark {
            f.quads.last_mut().unwrap().shape = 11.;
        }
        line(f, [310., 65.], [320., 75.], p.foreground(0.85));
        line(f, [320., 65.], [310., 75.], p.foreground(0.85));
        self.buttons.push(Button {
            rect: [298., 54., 34., 34.],
            action: Action::Back,
        });
        f.text(
            "panel_heading",
            "暂停片刻",
            [59., 112., 270., 55.],
            32.,
            p.ink,
        );
        let selected_y = self.menu.selection_y;
        f.rect([48., selected_y, 286., 53.], p.selected(1.));
        f.rect([48., selected_y, 3., 53.], p.foreground(0.95));
        f.rect([51., selected_y + 52., 283., 1.], p.foreground(0.28));
        for (i, label) in [
            "继续阅读",
            "保存故事",
            "读取存档",
            "历史记录",
            "环境设置",
            "返回标题",
        ]
        .into_iter()
        .enumerate()
        {
            let rect = [48., ROWS[i], 286., 53.];
            let emphasis = self.menu.emphasis[i];
            let inset = 6. * emphasis;
            icon(
                f,
                i,
                65. + inset,
                ROWS[i] + 18.,
                p.foreground(0.88 + 0.12 * emphasis),
            );
            line(
                f,
                [312., ROWS[i] + 22.],
                [317., ROWS[i] + 27.],
                p.foreground(emphasis),
            );
            line(
                f,
                [317., ROWS[i] + 27.],
                [312., ROWS[i] + 32.],
                p.foreground(emphasis),
            );
            f.text(
                format!("pause{i}"),
                label,
                [94. + inset, ROWS[i] + 9., 210., 40.],
                if i < 4 { 24. } else { 23. },
                p.ink,
            );
            self.buttons.push(Button {
                rect,
                action: pause_action(i),
            });
        }
        f.rect([48., 455., 286., 1.], p.line(0.22));
        self.menu.stationary_start = Some((f.quads.len(), f.text.len()));
        self.pause_scene_details(f);
    }
    fn pause_scene_details(&self, f: &mut Frame) {
        let p = self.menu.palette;
        // Soft local veils protect corner metadata on mixed-light scenes.
        f.glow([830., -60., 550., 300.], p.tint(0.82), false);
        f.quads.last_mut().unwrap().additive = false;
        f.glow([850., 520., 530., 250.], p.tint(0.7), false);
        f.quads.last_mut().unwrap().additive = false;
        let (date, chapter) = self.director.state.date.split_once('·').map_or(
            (self.director.state.date.as_str(), ""),
            |(date, chapter)| (date.trim(), chapter.trim()),
        );
        for (id, value, y, size) in [
            ("pause_scene_date", date, 48., 30.),
            ("pause_scene_chapter", chapter, 100., 22.),
        ] {
            if value.is_empty() {
                continue;
            }
            f.text(id, value, [810., y, 420., 92.], size, p.ink);
            f.text.last_mut().unwrap().style.right_aligned = true;
        }
        f.image(
            [986., 596., 244., 244. * 110. / 480.],
            crate::render::TITLE_WORDMARK_TEXTURE,
            0.95,
        );
        f.image(
            [1086., 660., 144., 28.],
            crate::render::TITLE_RUBY_TEXTURE,
            0.9,
        );
    }
    pub(super) fn pause_pointer_moved(&mut self, pointer: (f32, f32)) {
        if self.view != View::Pause || !self.menu.pointer_ready() {
            return;
        }
        let local = self.menu.local_point(true, pointer);
        if let Some(index) = ROWS
            .iter()
            .position(|y| contains([48., *y, 286., 53.], local))
        {
            if self.menu.select(index) {
                self.audio.play_menu_hover();
            }
        }
    }
    pub(super) fn pause_key(&mut self, key: &Key) -> Option<Signal> {
        if self.view != View::Pause {
            return None;
        }
        match key {
            Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown | NamedKey::Tab) => {
                self.menu.keyboard = true;
                let index = (self.menu.selection
                    + if matches!(key, Key::Named(NamedKey::ArrowUp)) {
                        5
                    } else {
                        1
                    })
                    % 6;
                if self.menu.select(index) {
                    self.audio.play_menu_hover();
                }
                Some(Signal::None)
            }
            Key::Named(NamedKey::Enter | NamedKey::Space) => {
                Some(self.perform(pause_action(self.menu.selection)))
            }
            _ => None,
        }
    }
    pub(super) fn menu_finish_frame(&mut self, f: &mut Frame, start: (usize, usize)) {
        let active = is_menu(self.view);
        if active {
            let p = self.menu.palette;
            let overlay = f.overlay_start.map(|(q, t)| (q - start.0, t - start.1));
            let overlay_text = f.overlay_start.map(|(_, t)| t).unwrap_or(usize::MAX);
            for (index, text) in f.text[start.1..].iter_mut().enumerate() {
                if matches!(
                    self.view,
                    View::Save
                        | View::Load
                        | View::Continue
                        | View::Credits
                        | View::History
                        | View::TitleConfirm
                        | View::QuitConfirm
                ) || text.id.starts_with("confirm_")
                    || (self.panel.reset.is_some() && start.1 + index >= overlay_text)
                {
                    // The archive and confirmation panels supply their own colors.
                    continue;
                }
                // Preserve language/font-setting samples and their user controls.
                if text.id.contains("preview") || text.id.contains("sample") {
                    continue;
                }
                if text.font != FontTarget::Ui {
                    if text.id.starts_with("slot_") {
                        let alpha = text.color[3];
                        text.color = p.ink;
                        text.color[3] = alpha;
                    }
                    continue;
                }
                if matches!(self.view, View::Settings | View::Fonts) {
                    let [r, g, b, alpha] = text.color;
                    let rgb = match [r, g, b] {
                        [35, 51, 57] => super::settings_design::INK,
                        [95, 109, 108] => super::settings_design::MUTED,
                        [151, 65, 84] => super::settings_design::ACCENT,
                        _ => text.color,
                    };
                    text.color = [rgb[0], rgb[1], rgb[2], alpha];
                    continue;
                }
                if start.1 + index < overlay_text && !text.id.starts_with("calendar_thumbnail") {
                    let alpha = text.color[3];
                    text.color = p.ink;
                    text.color[3] = alpha;
                }
                text.style.outline = None;
                // UI preferences resolve face, custom colors and optional decoration.
                // With no custom color, the scene-derived ink remains the default.
                text.style.shadow = None;
                text.style.weight = Weight::SEMIBOLD;
            }
            let layer = Layer {
                quads: f.quads.split_off(start.0),
                text: f.text.split_off(start.1),
                overlay,
                pause: self.view == View::Pause,
                stationary: self
                    .menu
                    .stationary_start
                    .map(|(q, t)| (q - start.0, t - start.1)),
            };
            f.overlay_start = None;
            if layer.pause {
                self.menu.drawer_layer = Some(layer);
            } else {
                self.menu.sheet_layer = Some(layer);
            }
        } else if !self.menu.closing() {
            return;
        }
        // The destination waits for the outgoing surface to finish. Keep the
        // same stacking while either clock is being reversed.
        let mut painted = false;
        for (layer, motion, current) in [
            (
                &self.menu.drawer_layer,
                &self.menu.drawer,
                self.view == View::Pause,
            ),
            (
                &self.menu.sheet_layer,
                &self.menu.sheet,
                active && self.view != View::Pause,
            ),
        ] {
            if let Some(layer) = layer.as_ref().filter(|_| !motion.hidden()) {
                if painted {
                    f.menu_underlay_end = Some((f.quads.len(), f.text.len()));
                }
                layer.paint(f, motion.amount, self.menu.transform(layer.pause), !current);
                painted = true;
            }
        }
        let transform = self.menu.transform(self.view == View::Pause);
        for b in &mut self.buttons {
            b.rect = transform.rect(b.rect);
        }
        for s in &mut self.panel.sliders {
            s.rect = transform.rect(s.rect);
        }
        if let Some(dragging) = &mut self.panel.dragging {
            if let Some(slider) = self
                .panel
                .sliders
                .iter()
                .find(|s| s.target == dragging.target)
            {
                dragging.rect = slider.rect;
            }
        }
        if !active {
            self.buttons.clear();
            self.panel.sliders.clear();
        }
    }
}
impl Layer {
    fn paint(&self, f: &mut Frame, amount: f32, transform: SurfaceTransform, outgoing: bool) {
        let start = (f.quads.len(), f.text.len());
        if let Some((q, t)) = self.overlay {
            f.overlay_start = Some((start.0 + q, start.1 + t));
        }
        let stationary = self.stationary.unwrap_or((usize::MAX, usize::MAX));
        let alpha = if self.pause {
            0.65 + 0.35 * amount
        } else {
            amount
        };
        for (index, original) in self.quads.iter().enumerate() {
            let mut q = original.clone();
            let fixed = original.fixed_in_menu || index >= stationary.0;
            let opacity = if fixed { amount } else { alpha };
            if !fixed {
                q.rect = transform.rect(q.rect);
                q.pivot = transform.point(q.pivot);
                q.rounding = q.rounding.map(|value| value * transform.scale);
            }
            q.tint[3] *= opacity;
            q.bottom_tint[3] *= opacity;
            f.quads.push(q);
        }
        for (index, original) in self.text.iter().enumerate() {
            let mut t = original.clone();
            let fixed = index >= stationary.1;
            let opacity = if fixed { amount } else { alpha };
            if !fixed {
                let [x, y] = transform.point([t.rect[0], t.rect[1]]);
                t.rect[0] = x;
                t.rect[1] = y;
                t.presentation_scale *= transform.scale;
                t.clip = t.clip.map(|rect| transform.rect(rect));
            }
            t.color[3] = (t.color[3] as f32 * opacity) as u8;
            if let Some((color, _)) = &mut t.style.shadow {
                color[3] = (color[3] as f32 * opacity) as u8;
            }
            if let Some((color, _)) = &mut t.style.outline {
                color[3] = (color[3] as f32 * opacity) as u8;
            }
            if outgoing {
                t.id = format!(
                    "menu_outgoing_{}:{}",
                    if self.pause { "drawer" } else { "sheet" },
                    t.id
                );
            }
            f.text.push(t);
        }
    }
}

fn pause_action(index: usize) -> Action {
    match index {
        0 => Action::Back,
        1 => Action::Open(View::Save),
        2 => Action::Open(View::Load),
        3 => Action::Open(View::History),
        4 => Action::Open(View::Settings),
        _ => Action::Open(View::TitleConfirm),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_keyboard_and_closing_animation_preserve_story_state() {
        let (mut ui, path) = super::super::tests::temporary_ui("pause-menu");
        ui.perform(Action::Jump("hill.question".into()));
        ui.perform(Action::Open(View::Pause));
        ui.menu.tick(440, true);
        ui.frame();
        let before = ui.director.snapshot();
        ui.pointer_moved((900., 360.));
        ui.mouse_released(winit::event::MouseButton::Left, &[]);
        assert_eq!(ui.view, View::Play);
        assert!(ui.menu.closing());
        ui.update();
        ui.perform(Action::Advance);
        assert_eq!(ui.director.snapshot(), before);
        ui.escape();
        assert_eq!(ui.view, View::Pause);
        ui.menu_key(&Key::Named(NamedKey::ArrowDown));
        ui.menu_key(&Key::Named(NamedKey::Enter));
        assert_eq!(ui.view, View::Save);
        ui.perform(Action::Back);
        assert_eq!(ui.view, View::Pause);
        std::fs::remove_dir_all(path).ok();
    }
    #[test]
    fn night_menu_uses_original_background_and_clean_bold_white_type() {
        let (mut ui, path) = super::super::tests::temporary_ui("night-menu");
        ui.perform(Action::Jump("hill.question".into()));
        ui.director.state.resource = "BG031N".into();
        ui.perform(Action::Open(View::Pause));
        ui.menu.tick(440, true);
        let frame = ui.frame();
        let heading = frame
            .text
            .iter()
            .find(|text| text.id == "panel_heading")
            .unwrap();
        assert_eq!(heading.color, [255; 4]);
        assert!(heading.style.outline.is_none());
        assert_eq!(heading.style.weight, Weight::SEMIBOLD);
        let (stage_end, _, _) = frame.frost.unwrap();
        let texture = clannad_remake::assets::art("BG031N").unwrap().texture;
        assert!(
            frame.quads[stage_end..]
                .iter()
                .any(|q| q.texture == texture && q.rounding[0] > 0.)
        );
        std::fs::remove_dir_all(path).ok();
    }
    #[test]
    fn original_night_scene_selects_white_without_dark_outlines() {
        let image =
            image::load_from_memory(include_bytes!("../../assets/art/chapter-one/BG031N.png"))
                .unwrap()
                .resize_exact(64, 36, image::imageops::FilterType::Triangle)
                .to_rgb8();
        let p = Palette::from_rgb(image.pixels().map(|p| p.0));
        assert!(p.dark);
        assert_eq!(p.ink, [255, 255, 255, 255]);
        assert!(p.paper.iter().all(|c| *c < 0.15));
        assert!(!Palette::from_rgb(std::iter::once([220, 230, 240])).dark);
    }
    #[test]
    fn drawer_reverses_from_current_position_and_disables_motion_immediately() {
        let mut menu = MenuState::default();
        menu.change(View::Pause, true);
        menu.tick(160, true);
        let position = menu.amount;
        assert!(position > 0. && position < 1.);
        menu.change(View::Play, true);
        assert_eq!(menu.amount, position);
        menu.tick(90, true);
        assert!(menu.amount < position);
        let position = menu.amount;
        menu.change(View::Pause, true);
        assert_eq!(menu.amount, position);
        menu.tick(440, true);
        assert_eq!(menu.amount, 1.);
        menu.change(View::Play, false);
        assert_eq!(menu.amount, 0.);
        assert!(!menu.closing());
    }
    #[test]
    fn pointer_selection_survives_gaps_and_hover_transition_is_continuous() {
        let (mut ui, path) = super::super::tests::temporary_ui("pause-hover");
        ui.perform(Action::Jump("hill.question".into()));
        ui.perform(Action::Open(View::Pause));
        ui.menu.tick(440, true);
        ui.pointer_moved((150., 365.));
        assert_eq!(ui.menu.selection, 2);
        let start = ui.menu.selection_y;
        ui.menu.tick(32, true);
        assert!(ui.menu.selection_y > start && ui.menu.selection_y < ROWS[2]);
        let intermediate = ui.menu.selection_y;
        ui.pointer_moved((150., 395.)); // Gap before History.
        assert_eq!(ui.menu.selection, 2);
        ui.pointer_moved((900., 400.));
        assert_eq!(ui.menu.selection, 2);
        ui.pointer_moved((150., 310.));
        assert_eq!(ui.menu.selection_y, intermediate);
        assert!(!ui.menu.select(1)); // No repeated focus sound on the same row.
        ui.menu.tick(500, false);
        assert_eq!(ui.menu.selection_y, ROWS[1]);
        ui.perform(Action::Open(View::Save));
        ui.perform(Action::Back);
        assert_eq!(ui.menu.selection, 1);
        std::fs::remove_dir_all(path).ok();
    }
    #[test]
    fn pause_corner_metadata_fades_in_place_and_disappears_with_menu() {
        let (mut ui, path) = super::super::tests::temporary_ui("pause-corners");
        ui.perform(Action::Jump("hill.question".into()));
        ui.director.state.date = "4月15日 · 第二章 · 章节名称".into();
        ui.perform(Action::Open(View::Pause));
        ui.menu.tick(140, true);
        let opening = ui.frame();
        let chapter = opening
            .text
            .iter()
            .find(|t| t.id == "pause_scene_chapter")
            .unwrap();
        assert_eq!(chapter.value, "第二章 · 章节名称");
        assert!(chapter.style.right_aligned);
        assert_eq!(chapter.rect[0], 810.);
        ui.perform(Action::Back);
        ui.menu.tick(180, true); // Fade follows the initial 110 ms shrink.
        let closing = ui.frame();
        let fading = closing
            .text
            .iter()
            .find(|t| t.id.ends_with(&chapter.id))
            .unwrap();
        assert_eq!(fading.rect, chapter.rect);
        assert!(fading.color[3] < chapter.color[3]);
        ui.menu.tick(500, true);
        assert!(
            !ui.frame()
                .text
                .iter()
                .any(|t| t.id.starts_with("pause_scene_"))
        );
        std::fs::remove_dir_all(path).ok();
    }

    #[test]
    fn pause_subpages_shrink_then_depart_before_the_next_surface_grows() {
        let (mut ui, path) = super::super::tests::temporary_ui("menu-subpages");
        ui.perform(Action::Jump("hill.question".into()));
        ui.perform(Action::Open(View::Pause));
        ui.menu.tick(440, true);
        ui.frame();
        let story = ui.director.snapshot();
        for view in [
            View::Save,
            View::Load,
            View::History,
            View::Settings,
            View::TitleConfirm,
        ] {
            ui.perform(Action::Open(view));
            ui.menu.tick(80, true);
            let shrinking = ui.frame();
            assert_eq!(ui.menu.drawer.amount, 1.); // Shrink before travelling.
            assert!(ui.menu.drawer.scale < 1. && ui.menu.drawer.scale > 0.94);
            assert_eq!(ui.menu.sheet.amount, 0.);
            assert!(!ui.menu.pointer_ready());
            assert_eq!(
                shrinking
                    .text
                    .iter()
                    .find(|t| t.id == "panel_heading")
                    .unwrap()
                    .color[3],
                0
            );
            assert_eq!(shrinking.frost.unwrap().2, 1.);
            ui.menu.tick(200, true);
            ui.frame();
            assert!(ui.menu.drawer.amount < 1. && ui.menu.drawer.amount > 0.);
            assert_eq!(ui.menu.sheet.amount, 0.);
            ui.menu.tick(120, true);
            let growing = ui.frame();
            assert!(ui.menu.drawer.hidden());
            assert!(ui.menu.sheet.scale > 0.92 && ui.menu.sheet.scale < 1.);
            let heading = growing
                .text
                .iter()
                .find(|t| t.id == "panel_heading")
                .unwrap();
            assert!(heading.color[3] > 0 && heading.color[3] < 255);
            assert_eq!(heading.presentation_scale, ui.menu.sheet.scale);
            assert!(
                !growing
                    .text
                    .iter()
                    .any(|t| t.id.starts_with("menu_outgoing_drawer:"))
            );
            let ids: std::collections::HashSet<_> = growing.text.iter().map(|t| &t.id).collect();
            assert_eq!(ids.len(), growing.text.len());
            // Pointer regions and text use the very same surface transform.
            let back = ui
                .buttons
                .iter()
                .find(|b| matches!(b.action, Action::Back | Action::ReturnFromSettings | Action::CloseHistory))
                .unwrap();
            let local = ui.menu.local_rect(false, back.rect);
            let screen = ui.menu.transform(false).rect(local);
            for (a, b) in screen.into_iter().zip(back.rect) {
                assert!((a - b).abs() < 0.01);
            }
            let poses = (
                ui.menu.drawer.amount,
                ui.menu.drawer.scale,
                ui.menu.sheet.amount,
                ui.menu.sheet.scale,
            );
            ui.perform(Action::Back);
            assert_eq!(
                (
                    ui.menu.drawer.amount,
                    ui.menu.drawer.scale,
                    ui.menu.sheet.amount,
                    ui.menu.sheet.scale
                ),
                poses
            );
            for _ in 0..45 {
                ui.menu.tick(16, true);
                ui.frame();
                assert!(ui.menu.drawer.amount == 0. || ui.menu.sheet.amount == 0.);
                assert_eq!(ui.menu.amount, 1.);
            }
            assert_eq!(ui.menu.drawer.amount, 1.);
            assert_eq!(ui.menu.drawer.scale, 1.);
            assert!(ui.menu.sheet.hidden());
            assert_eq!(ui.director.snapshot(), story);
        }
        // Reversing during the shrink also restores scale, even before sliding begins.
        ui.perform(Action::Open(View::Save));
        ui.menu.tick(70, true);
        let scale = ui.menu.drawer.scale;
        ui.perform(Action::Back);
        ui.menu.tick(40, true);
        assert!(ui.menu.drawer.scale > scale && ui.menu.drawer.scale < 1.);
        assert_eq!(ui.menu.sheet.amount, 0.);
        ui.menu.tick(440, true);
        assert_eq!(ui.menu.drawer.scale, 1.);
        ui.settings.no_window_animation = true;
        ui.perform(Action::Open(View::Settings));
        assert_eq!(ui.menu.offset(false), 0.);
        assert_eq!(ui.menu.sheet.scale, 1.);
        assert!(ui.frame().menu_underlay_end.is_none());
        ui.perform(Action::Back);
        assert_eq!(ui.menu.offset(true), 0.);
        assert_eq!(ui.menu.drawer.scale, 1.);
        assert!(ui.frame().menu_underlay_end.is_none());
        std::fs::remove_dir_all(path).ok();
    }
    #[test]
    fn mouse_navigation_keeps_surface_colors_stable_and_drawer_exit_monotonic() {
        let (mut ui, path) = super::super::tests::temporary_ui("menu-mouse-fade");
        ui.perform(Action::Jump("hill.question".into()));
        ui.perform(Action::Open(View::Pause));
        ui.menu.tick(440, true);
        for resource in ["BG031", "BG031N"] {
            ui.director.state.resource = resource.into();
            for view in [
                View::Save,
                View::Load,
                View::History,
                View::Settings,
                View::TitleConfirm,
            ] {
                let paused = ui.frame();
                let original = paused
                    .quads
                    .iter()
                    .find(|q| q.rect == PANEL && q.overlay_tint[3] > 0.)
                    .unwrap();
                let button = ui
                    .buttons
                    .iter()
                    .find(|b| matches!(b.action, Action::Open(target) if target == view))
                    .unwrap();
                ui.pointer_moved((button.rect[0] + 40., button.rect[1] + 20.));
                ui.mouse_released(winit::event::MouseButton::Left, &[]);
                assert_eq!(ui.view, view);
                let mut previous_right = PANEL[0] + PANEL[2];
                let mut previous_alpha = 1.;
                let mut disappeared = false;
                for _ in 0..35 {
                    ui.menu.tick(16, true);
                    let frame = ui.frame();
                    assert_eq!(frame.frost.unwrap().2, 1.);
                    let drawer = frame
                        .quads
                        .iter()
                        .find(|q| q.rect[2] <= PANEL[2] && q.overlay_tint[3] > 0.);
                    if let Some(drawer) = drawer {
                        assert!(!disappeared, "drawer reappeared in {view:?}");
                        assert!(
                            drawer.rect[0] + drawer.rect[2] <= previous_right + 0.01,
                            "drawer reversed in {view:?}"
                        );
                        assert!(drawer.tint[3] <= previous_alpha);
                        // Fading must never thin the veil and expose the raw scene.
                        assert_eq!(drawer.overlay_tint, original.overlay_tint);
                        assert_eq!(drawer.bottom_overlay_tint, original.bottom_overlay_tint);
                        previous_right = drawer.rect[0] + drawer.rect[2];
                        previous_alpha = drawer.tint[3];
                    } else {
                        disappeared = true;
                    }
                }
                assert!(disappeared);
                ui.perform(Action::Back);
                ui.menu.tick(700, true);
            }
        }
        std::fs::remove_dir_all(path).ok();
    }
    #[test]
    fn pause_and_subpages_share_the_persisted_ui_font_selection() {
        let (mut ui, path) = super::super::tests::temporary_ui("menu-ui-font");
        ui.set_available_fonts(vec!["Noto Serif CJK SC".into()]);
        ui.perform(Action::SelectFont(
            FontTarget::Ui,
            "Noto Serif CJK SC".into(),
        ));
        ui.perform(Action::Jump("hill.question".into()));
        ui.perform(Action::Open(View::Pause));
        ui.menu.tick(440, true);
        for view in [View::Pause, View::Settings, View::Save, View::History] {
            if view != ui.view {
                ui.perform(Action::Open(view));
            }
            let frame = ui.frame();
            let heading = frame.text.iter().find(|t| t.id == "panel_heading").unwrap();
            assert_eq!(heading.font, FontTarget::Ui);
            assert_eq!(frame.fonts.family(heading.font), "Noto Serif CJK SC");
        }
        let mut restored = Ui::new(path.clone()).unwrap();
        restored.perform(Action::Jump("hill.question".into()));
        restored.perform(Action::Open(View::Pause));
        let frame = restored.frame();
        assert_eq!(frame.fonts.family(FontTarget::Ui), "Noto Serif CJK SC");
        restored.set_available_fonts(vec!["Noto Serif CJK SC".into()]);
        restored.perform(Action::SelectFont(FontTarget::Ui, DEFAULT_FAMILY.into()));
        assert_eq!(
            restored.frame().fonts.family(FontTarget::Ui),
            DEFAULT_FAMILY
        );
        std::fs::remove_dir_all(path).ok();
    }
}
