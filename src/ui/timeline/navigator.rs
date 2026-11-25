//! The navigator uses the atlas date axis at every zoom. Its vertical axis follows
//! the active layout (route rows, compact stops or full scene cards).
use super::*;
use image::{Rgba, RgbaImage};
use std::sync::LazyLock;

const WIDTH: u32 = 408;
const HEIGHT: u32 = 104;
static COMPACT_EXTENT: LazyLock<f32> =
    LazyLock::new(|| MAP.stops.iter().map(|p| p.y.abs()).fold(0., f32::max) + 100.);
fn extent(mode: usize) -> f32 {
    if mode == 1 {
        *COMPACT_EXTENT
    } else {
        MAP.height / 2.
    }
}
fn y_fraction(y: f32, mode: usize) -> f32 {
    0.5 + 0.5 * (y / 450.).asinh() / (extent(mode) / 450.).asinh()
}
fn world_y(y: f32, mode: usize) -> f32 {
    450. * ((2. * y - 1.) * (extent(mode) / 450.).asinh()).sinh()
}
fn x_fraction(x: f32) -> f32 {
    MAP.project(x, 0., false) / MAP.width
}
fn rows() -> f32 {
    MAP.directory[0].len().max(MAP.directory[1].len()) as f32
}

pub(crate) fn texture(mode: usize) -> RgbaImage {
    let mut image = RgbaImage::new(WIDTH, HEIGHT);
    let mut mark = |route: usize, left: f32, right: f32, y: f32| {
        let x = (x_fraction(left) * WIDTH as f32).clamp(0., WIDTH as f32 - 1.) as u32;
        let end = (x_fraction(right) * WIDTH as f32)
            .ceil()
            .clamp(0., WIDTH as f32) as u32;
        let [r, g, b] = MAP.routes[route].ink;
        let cy = (y * HEIGHT as f32) as u32;
        for row in cy.saturating_sub(1)..(cy + 2).min(HEIGHT) {
            for col in x..end.max((x + 2).min(WIDTH)) {
                image.put_pixel(col, row, Rgba([r, g, b, 220]));
            }
        }
    };
    match mode {
        0 => {
            for routes in &MAP.directory {
                for (row, &id) in routes.iter().enumerate() {
                    for &(a, b) in &MAP.routes[id].spans {
                        mark(
                            id,
                            MAP.points[a].x,
                            MAP.points[b].x + 111.,
                            (row as f32 + 0.5) / rows(),
                        );
                    }
                }
            }
        }
        1 => {
            for p in &MAP.stops {
                mark(
                    MAP.route_ids[p.nodes[0]],
                    p.x - 111.,
                    p.x + 111.,
                    y_fraction(p.y, mode),
                );
            }
        }
        _ => {
            for (p, &r) in MAP.points.iter().zip(&MAP.route_ids) {
                mark(r, p.x - 111., p.x + 111., y_fraction(p.y, mode));
            }
        }
    }
    image
}

impl Timeline {
    pub(super) fn mini_mode(&self) -> usize {
        if self.zoom < 0.085 {
            0
        } else if self.zoom < 0.64 {
            1
        } else {
            2
        }
    }
    pub(super) fn mini_visible(&self) -> bool {
        !self.library
            && (self.zoom > self.min_zoom() + 1e-8
                || self.x < self.left() - 1.
                || self.x + MAP.width * self.zoom > 1281.)
    }
    pub(super) fn mini_panel(&self) -> Rect {
        [1038., self.bottom() - 139., 222., 79.]
    }
    pub(super) fn mini_plot(&self) -> Rect {
        [1047., self.bottom() - 119., 204., 52.]
    }
    fn mini_vertical_window(&self) -> (f32, f32) {
        if self.mini_mode() == 0 {
            let full = rows() * self.directory_row();
            (
                self.directory_offset / full,
                (self.directory_offset + (self.bottom() - 175.).min(self.directory_height()))
                    / full,
            )
        } else {
            (
                y_fraction((104. - self.y) / self.zoom, self.mini_mode()),
                y_fraction((self.bottom() - self.y) / self.zoom, self.mini_mode()),
            )
        }
    }
    pub(super) fn mini_frame(&self) -> Rect {
        fn interval(lo: f32, hi: f32, size: f32, min: f32) -> (f32, f32) {
            let (a, b) = (lo.clamp(0., 1.) * size, hi.clamp(0., 1.) * size);
            let len = (b - a).clamp(min, size);
            (((a + b - len) / 2.).clamp(0., size - len), len)
        }
        let [x, y, w, h] = self.mini_plot();
        let (a, width) = interval(
            x_fraction(self.world_at(self.left())),
            x_fraction(self.world_at(1280.)),
            w,
            7.,
        );
        let (top, bottom) = self.mini_vertical_window();
        let (b, height) = interval(top, bottom, h, 6.);
        [x + a, y + b, width, height]
    }
    fn mini_center(&self) -> (f32, f32) {
        let (cx, cy) = self.center();
        let mode = self.mini_mode();
        let fy = if mode == 0 {
            let (a, b) = self.mini_vertical_window();
            (a + b) / 2.
        } else {
            y_fraction((cy - self.y) / self.zoom, mode)
        };
        (x_fraction(self.world_at(cx)), fy)
    }
    pub(super) fn mini_move(&mut self, p: (f32, f32)) {
        let [x, y, w, h] = self.mini_plot();
        let (dx, dy) = self.mini_drag.unwrap_or_default();
        self.mini_go(((p.0 - x) / w + dx, (p.1 - y) / h + dy));
    }
    fn mini_go(&mut self, (fx, fy): (f32, f32)) {
        let wx = MAP.project(fx.clamp(0., 1.) * MAP.width, 0., true);
        let fy = fy.clamp(0., 1.);
        let (cx, cy) = self.center();
        self.anchor = None;
        self.x = cx - MAP.project(wx, self.zoom, false) * self.zoom;
        self.book(wx >= MAP.boundary);
        if self.mini_mode() == 0 {
            self.directory_offset = fy * rows() * self.directory_row()
                - (self.bottom() - 175.).min(self.directory_height()) / 2.;
            self.scroll_directory(0.);
        } else {
            self.y = cy - world_y(fy, self.mini_mode()) * self.zoom;
            self.recover_empty((cx, cy));
        }
    }
    pub(super) fn mini_press(&mut self, p: (f32, f32)) -> bool {
        self.mini_focus = self.mini_visible() && contains(self.mini_panel(), p);
        if !self.mini_focus {
            return false;
        }
        self.last_click = None;
        self.dragged = true;
        if contains(self.mini_plot(), p) {
            let [x, y, w, h] = self.mini_plot();
            if contains(self.mini_frame(), p) {
                let (cx, cy) = self.mini_center();
                self.mini_drag = Some((cx - (p.0 - x) / w, cy - (p.1 - y) / h));
            } else {
                self.mini_drag = Some((0., 0.));
                self.mini_move(p);
            }
        }
        true
    }
    pub(super) fn mini_key(&mut self, key: &Key) -> bool {
        if !self.mini_focus || !self.mini_visible() {
            return false;
        }
        let (cx, cy) = self.mini_center();
        let [_, _, w, h] = self.mini_plot();
        let [_, _, vw, vh] = self.mini_frame();
        let p = match key {
            Key::Named(NamedKey::ArrowLeft) => (cx - vw / w / 2., cy),
            Key::Named(NamedKey::ArrowRight) => (cx + vw / w / 2., cy),
            Key::Named(NamedKey::ArrowUp) => (cx, cy - vh / h / 2.),
            Key::Named(NamedKey::ArrowDown) => (cx, cy + vh / h / 2.),
            Key::Named(NamedKey::Enter | NamedKey::Space) => return true,
            _ => return false,
        };
        self.mini_go(p);
        true
    }
}
