//! The title and the collection share one grove throughout the paper transition.
use super::settings_design::{color, line, rounded_all_corners};
use super::*;
use crate::{
    fonts::TITLE_MENU_FACE,
    render::{TITLE_BACKGROUND_TEXTURE, TITLE_WORDMARK_TEXTURE, scene_texture},
};
use winit::keyboard::{Key, NamedKey};

pub(super) const SERIF: &str = "Noto Serif CJK SC";
pub(super) const ROMAN: &str = "EB Garamond";
pub(super) const GREEN: [u8; 3] = [38, 72, 62];
pub(super) const MUTED_GREEN: [u8; 3] = [85, 108, 93];
const EDGE: f32 = 716.8;
const ROW_HEIGHT: f32 = 68.;
const ROW_TOP: f32 = 324.;
const ENTRIES: [(View, &str, &str, &str); 5] = [
    (View::MusicRoom, "音乐鉴赏", "Music Room", "BG303"),
    (View::CgGallery, "CG 鉴赏", "CG Gallery", "FGKT01A"),
    (View::Timeline, "剧情时间线", "Timeline", "nagisa-a"),
    (View::Credits, "制作人员", "Staff", "uphill"),
    (View::Achievements, "本地成就", "Achievements", "grove"),
];

fn row(index: usize) -> Rect {
    [782., ROW_TOP + index as f32 * ROW_HEIGHT, 432., ROW_HEIGHT]
}

#[derive(Default)]
pub(super) struct State {
    pub progress: f32,
    focus: Option<usize>,
    scenery: [f32; ENTRIES.len()],
}

pub(super) fn label(
    f: &mut Frame,
    id: &str,
    value: &str,
    rect: Rect,
    size: f32,
    face: &'static str,
    rgb: [u8; 3],
    alpha: f32,
) {
    f.text(
        id,
        value,
        rect,
        size,
        [rgb[0], rgb[1], rgb[2], (alpha * 255.) as u8],
    );
    f.text.last_mut().unwrap().set_fixed_font(face);
}
pub(super) fn cover(f: &mut Frame, resource: &str, rect: Rect, anchor: f32, alpha: f32) {
    if alpha <= 0. {
        return;
    }
    let (texture, size) = match resource {
        "grove" => (TITLE_BACKGROUND_TEXTURE, [1672., 941.]),
        "uphill" => (scene_texture(Scene::Uphill), [1672., 941.]),
        "nagisa-a" => (scene_texture(Scene::NagisaA), [1672., 941.]),
        id => {
            let art = clannad_remake::assets::art(id).expect("catalog background");
            (art.texture, art.size)
        }
    };
    let scale = (rect[2] / size[0]).max(rect[3] / size[1]);
    let w = rect[2] / (scale * size[0]);
    let h = rect[3] / (scale * size[1]);
    f.image(rect, texture, alpha);
    f.quads.last_mut().unwrap().uv = [(1. - w) * anchor, (1. - h) * 0.5, w, h];
}
pub(super) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Ui {
    pub(super) fn collection_view_changed(&mut self, before: View) {
        if before == View::MusicRoom {
            self.leave_music_room();
        }
        match self.view {
            View::Extras => {
                if before == View::Title {
                    self.extras = State::default();
                    if self.settings.no_window_animation {
                        self.extras.progress = 1.;
                    }
                } else {
                    self.extras.progress = 1.;
                    self.extras.focus = ENTRIES.iter().position(|entry| entry.0 == before);
                }
            }
            View::MusicRoom => self.enter_music_room(),
            View::CgGallery => self.cg_gallery.enter(!self.settings.no_window_animation),
            View::Title if before == View::Extras => {
                self.focus_title_view(View::Extras);
                if self.settings.no_window_animation {
                    self.extras.progress = 0.;
                }
            }
            _ => self.extras.progress = 0.,
        }
    }
    pub(super) fn tick_collection(&mut self, elapsed: u64) {
        if self.view == View::CgGallery {
            self.cg_gallery.tick(elapsed, !self.settings.no_window_animation);
            return;
        }
        if self.view == View::MusicRoom {
            self.tick_music_room(elapsed);
            return;
        }
        let opening = self.view == View::Extras;
        if !opening && !(self.view == View::Title && self.extras.progress > 0.) {
            return;
        }
        let step = if self.settings.no_window_animation {
            1.
        } else {
            elapsed as f32 / if opening { 600. } else { 350. }
        };
        self.extras.progress =
            (self.extras.progress + if opening { step } else { -step }).clamp(0., 1.);
        for (i, alpha) in self.extras.scenery.iter_mut().enumerate() {
            let target = f32::from(opening && self.extras.focus == Some(i));
            let delta = if self.settings.no_window_animation {
                1.
            } else {
                elapsed as f32 / 550.
            };
            *alpha += (target - *alpha).clamp(-delta, delta);
        }
    }
    pub(super) fn collection_pointer(&mut self, pointer: (f32, f32)) {
        if self.view == View::Extras && self.extras.progress >= 1. {
            self.extras.focus = (0..ENTRIES.len()).find(|&index| contains(row(index), pointer));
        } else if self.view == View::MusicRoom {
            self.music_drag(pointer);
        }
    }
    pub(super) fn collection_key(&mut self, key: &Key) -> Option<Signal> {
        if self.view == View::CgGallery {
            return self.gallery_key(key);
        }
        if self.view == View::MusicRoom {
            return self.music_key(key);
        }
        if self.view == View::Achievements {
            return self.achievement_key(key);
        }
        if self.view == View::Title && self.extras.progress > 0. {
            return Some(Signal::None);
        }
        if self.view != View::Extras {
            return None;
        }
        if self.extras.progress < 1. && !matches!(key, Key::Named(NamedKey::Escape)) {
            return Some(Signal::None);
        }
        match key {
            Key::Named(NamedKey::ArrowDown | NamedKey::ArrowUp) => {
                let up = matches!(key, Key::Named(NamedKey::ArrowUp));
                let len = ENTRIES.len();
                self.extras.focus = Some(match (self.extras.focus, up) {
                    (None, false) => 0,
                    (None, true) => len - 1,
                    (Some(i), false) => (i + 1) % len,
                    (Some(i), true) => (i + len - 1) % len,
                });
                Some(Signal::None)
            }
            Key::Named(NamedKey::Space | NamedKey::Enter) => {
                Some(self.perform(Action::Open(ENTRIES[self.extras.focus.unwrap_or(0)].0)))
            }
            _ => None,
        }
    }
    pub(super) fn draw_extras(&mut self, f: &mut Frame) {
        let t = self.extras.progress;
        let opening = self.view == View::Extras;
        let pan = smooth(t);
        let edge = 1280. - (1280. - EDGE) * pan;
        self.draw_title_background(f);
        for q in &mut f.quads {
            q.rect[0] -= 0.35 * (1280. - edge);
        }
        for (i, &(_, _, _, resource)) in ENTRIES.iter().enumerate() {
            cover(
                f,
                resource,
                [0., 0., edge, 720.],
                0.5,
                self.extras.scenery[i] * pan,
            );
        }
        f.vertical_gradient(
            [0., 525., edge, 195.],
            color([21, 57, 52], 0.),
            color([21, 57, 52], 0.55 * pan),
        );
        f.image([53., 642., 163., 37.], TITLE_WORDMARK_TEXTURE, pan);
        let logo = f.quads.last_mut().unwrap();
        logo.overlay_tint = color([251, 248, 231], 1.);
        logo.bottom_overlay_tint = logo.overlay_tint;
        if t < 1. {
            let chrome = if opening {
                1. - smooth(t / 0.25)
            } else {
                1. - smooth(t / 0.47)
            };
            let choice = if opening {
                1. - smooth((t - 0.1) / 0.25)
            } else {
                chrome
            };
            self.title_layers(f, chrome, choice, false);
        }
        let x = edge - EDGE;
        f.horizontal_gradient(
            [edge, 0., 1280. - EDGE, 720.],
            color([228, 234, 216], 1.),
            color([250, 249, 239], 1.),
        );
        f.rect([edge, 0., 4., 720.], color([66, 91, 73], 1.));
        f.rect([edge + 5., 0., 1., 720.], color([181, 157, 105], 1.));
        f.rect([782. + x, 0., 21., 36.], color([112, 136, 118], 1.));
        let ink = if opening {
            smooth((t - 0.58) / 0.42)
        } else {
            smooth((t - 0.72) / 0.28)
        };
        if ink <= 0. {
            return;
        }
        let dx = x + 9. * (1. - ink);
        label(
            f,
            "extras.back",
            "←  返回标题",
            [1128. + x, 38., 132., 40.],
            16.,
            SERIF,
            MUTED_GREEN,
            ink,
        );
        label(
            f,
            "extras.heading",
            "Extras",
            [781. + dx, 141., 450., 142.],
            99.,
            TITLE_MENU_FACE,
            GREEN,
            ink,
        );
        label(
            f,
            "extras.cn",
            "特别收录",
            [785. + dx, 280., 170., 48.],
            24.,
            SERIF,
            GREEN,
            ink,
        );
        f.rect([902. + dx, 302., 45., 1.], color([155, 129, 76], ink));
        for (i, (view, cn, en, _)) in ENTRIES.into_iter().enumerate() {
            let r = row(i);
            let y = r[1] - 4.;
            let tint = color(MUTED_GREEN, ink);
            f.rect([r[0] + dx, r[1], r[2], 1.], color([197, 207, 185], ink));
            if i == 0 {
                for diameter in [31., 12., 3.] {
                    rounded_all_corners(
                        f,
                        [
                            802. + dx - diameter / 2.,
                            y + 39. - diameter / 2.,
                            diameter,
                            diameter,
                        ],
                        tint,
                        diameter / 2.,
                        1.4,
                    );
                }
            } else if view == View::CgGallery {
                let x = 786. + dx;
                f.rect([x, y+27., 32., 1.], tint);
                f.rect([x, y+27., 1., 23.], tint);
                f.rect([x, y+50., 32., 1.], tint);
                f.rect([x+32., y+27., 1., 24.], tint);
                line(f, [x+3.,y+46.], [x+13.,y+36.], tint);
                line(f, [x+13.,y+36.], [x+22.,y+45.], tint);
            } else if view == View::Timeline {
                let x = 786. + dx;
                line(f, [x + 4., y + 44.], [x + 28., y + 44.], tint);
                line(f, [x + 12., y + 44.], [x + 22., y + 32.], tint);
                line(f, [x + 22., y + 32.], [x + 28., y + 32.], tint);
                for (cx, cy) in [(2., 44.), (30., 44.), (30., 32.)] {
                    rounded_all_corners(f, [x + cx - 2., y + cy - 2., 4., 4.], tint, 2., 1.2);
                }
            } else if view == View::Achievements {
                achievements::icon(f, "light", [785. + dx, y + 22., 34., 34.], tint);
            } else {
                for side in [0., 1.] {
                    let left = 786. + dx + side * 15.;
                    for (a, b) in [
                        ([left, y + 27.], [left + 15., y + 28.]),
                        ([left, y + 46.], [left + 15., y + 47.]),
                        ([left, y + 27.], [left, y + 46.]),
                        ([left + 15., y + 28.], [left + 15., y + 47.]),
                    ] {
                        line(f, a, b, tint);
                    }
                }
            }
            let tx = 843. + dx + 4. * self.extras.scenery[i];
            label(
                f,
                &format!("extras.cn{i}"),
                cn,
                [tx, y + 8., 300., 41.],
                25.,
                SERIF,
                GREEN,
                ink,
            );
            label(
                f,
                &format!("extras.en{i}"),
                en,
                [tx, y + 45., 300., 27.],
                18.,
                ROMAN,
                MUTED_GREEN,
                ink,
            );
            line(f, [1200. + dx, y + 34.], [1205. + dx, y + 39.], tint);
            line(f, [1205. + dx, y + 39.], [1200. + dx, y + 44.], tint);
            if opening && t >= 1. {
                self.buttons.push(Button {
                    rect: r,
                    action: Action::Open(view),
                });
            }
        }
        f.rect([782. + dx, ROW_TOP + ENTRIES.len() as f32 * ROW_HEIGHT, 432., 1.], color([197, 207, 185], ink));
        if opening && t >= 1. {
            self.buttons.push(Button {
                rect: [1112., 25., 149., 55.],
                action: Action::Back,
            });
        }
    }
}
