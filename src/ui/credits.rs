//! The title-screen staff album. All layout values use the game's 1280 × 720 viewport.
use super::settings_design::{color, line};
use super::{Action, Button, Frame, Rect, Ui, contains};
use crate::fonts::{DEFAULT_FAMILY, TITLE_MENU_FACE};
use crate::render::{
    STAFF_ALBUM_TEXTURE, STAFF_DEDICATION_TEXTURE, STAFF_ORNAMENTS_TEXTURE, TITLE_WORDMARK_TEXTURE,
    Text, scene_texture,
};
use clannad_remake::story::Scene;
use std::f32::consts::TAU;

const COVER: Rect = [58., 63., 512., 594.];
const PHOTO: Rect = [58., 63., 512., 288.];
const FIELD: Rect = [58., 351., 512., 306.];
const BACK: Rect = [1028., 597., 146., 44.];
const SERIF: &str = "Noto Serif CJK SC";
const GARAMOND: &str = "EB Garamond";
const STAFF_NAME_SIZE: f32 = 16.9;
const INK: [u8; 4] = [35, 62, 55, 255];
const GOLD: [u8; 4] = [117, 91, 53, 255];
const CREAM: [u8; 4] = [247, 239, 219, 255];

#[derive(Default)]
pub(super) struct State {
    elapsed_ms: u64,
    drift: [f32; 2],
    back_hover: f32,
}

impl State {
    pub(super) fn tick(&mut self, delta: u64, cursor: (f32, f32), animate: bool) {
        self.elapsed_ms = self.elapsed_ms.saturating_add(delta);
        let target = if animate && contains(COVER, cursor) {
            [
                16. * ((cursor.0 - COVER[0]) / COVER[2] - 0.5),
                10. * ((cursor.1 - COVER[1]) / COVER[3] - 0.5),
            ]
        } else {
            [0.; 2]
        };
        let blend = if animate {
            1. - (-(delta as f32) / 110.).exp()
        } else {
            1.
        };
        for (offset, to) in self.drift.iter_mut().zip(target) {
            *offset += (to - *offset) * blend;
        }
        self.back_hover += (f32::from(contains(BACK, cursor)) - self.back_hover) * blend;
    }
}

fn entrance(ms: u64, delay: u64, duration: f32) -> f32 {
    let t = (ms.saturating_sub(delay) as f32 / duration).min(1.);
    1. - (1. - t).powi(3)
}

fn cycle(ms: u64, period: u64) -> f32 {
    (1. - (TAU * (ms % period) as f32 / period as f32).cos()) * 0.5
}

fn label<'a>(
    f: &'a mut Frame,
    value: &'static str,
    x: f32,
    center_y: f32,
    size: f32,
    face: &'static str,
    ink: [u8; 4],
) -> &'a mut Text {
    f.text(
        format!("staff_{value}"),
        value,
        [x, center_y - size * 0.75, 1223. - x, size * 1.8],
        size,
        ink,
    );
    let text = f.text.last_mut().unwrap();
    text.set_fixed_font(face);
    text
}

// Crop an ornament to the cover field and adjust its atlas coordinates together.
fn cover_circle(f: &mut Frame, center: [f32; 2], diameter: f32, atlas_x: f32, alpha: f32) {
    let left = center[0] - diameter / 2.;
    let top = center[1] - diameter / 2.;
    let x = left.max(FIELD[0]);
    let y = top.max(FIELD[1]);
    let w = (left + diameter).min(FIELD[0] + FIELD[2]) - x;
    let h = (top + diameter).min(FIELD[1] + FIELD[3]) - y;
    f.image([x, y, w, h], STAFF_ORNAMENTS_TEXTURE, alpha);
    let px = 512. / diameter;
    f.quads.last_mut().unwrap().uv = [
        (atlas_x + (x - left) * px) / 1032.,
        (2. + (y - top) * px) / 576.,
        w * px / 1032.,
        h * px / 576.,
    ];
}

fn petals(f: &mut Frame, ms: u64) {
    // Stagger both the fall and the flip so there is no collective loop boundary.
    for (start, period, offset, width) in [
        (0.14, 11000, 3000, 7.),
        (0.28, 8500, 6100, 10.8),
        (0.39, 13000, 2000, 5.1),
        (0.51, 9600, 5400, 8.7),
        (0.67, 12000, 10100, 6.1),
        (0.78, 8000, 1100, 11.8),
        (0.91, 10500, 4700, 7.7),
        (1.03, 12800, 8600, 9.2),
    ] {
        let t = ((ms % period + offset) % period) as f32 / period as f32;
        let x = PHOTO[0] + PHOTO[2] * (start - 0.14 * t + 0.018 * (t * TAU * 2.).sin());
        let y = PHOTO[1] + PHOTO[3] * (-0.05 + t * 1.1);
        // The entire rotated petal stays inside the photograph.
        let edge = (x - PHOTO[0])
            .min(PHOTO[0] + PHOTO[2] - x)
            .min(y - PHOTO[1])
            .min(PHOTO[1] + PHOTO[3] - y);
        let alpha = ((edge - width * 0.55) / 6.).clamp(0., 1.)
            * (t / 0.12).min(1.)
            * ((1. - t) / 0.24).min(1.)
            * 0.95;
        if alpha <= 0. {
            continue;
        }
        let turn = (t * TAU * 2.).cos();
        let height = width * (0.25 + 0.36 * turn.abs());
        f.image(
            [x - width * 0.5, y - height * 0.5, width, height],
            STAFF_ORNAMENTS_TEXTURE,
            alpha,
        );
        let q = f.quads.last_mut().unwrap();
        q.uv = [2. / 1032., 515. / 576., 96. / 1032., 60. / 576.];
        q.rotation = 0.22 + turn * 0.85;
        q.pivot = [x, y];
    }
}

impl Ui {
    pub(super) fn draw_title_credits(&mut self, f: &mut Frame) {
        let animate = !self.settings.no_window_animation;
        let ms = if animate {
            self.credits.elapsed_ms
        } else {
            4000
        };
        f.rect([0., 0., 1280., 720.], color([20, 51, 45], 0.27));
        f.quads.last_mut().unwrap().fixed_in_menu = true;
        f.image([0., 28., 1280., 720.], STAFF_ALBUM_TEXTURE, 1.);
        f.image(PHOTO, scene_texture(Scene::Uphill), 1.);
        if animate {
            petals(f, ms);
        }

        let sun = entrance(ms, 70, 1050.);
        let ring = entrance(ms, 100, 980.);
        let sun_idle = if animate {
            cycle(ms.saturating_sub(1120), 12000)
        } else {
            0.
        };
        let ring_idle = if animate {
            cycle(ms.saturating_sub(1080), 16000)
        } else {
            0.
        };
        let [dx, dy] = self.credits.drift;
        cover_circle(
            f,
            [
                493. + dx - 44. * (1. - sun) + 6.6 * sun_idle,
                511. + dy + 64. * (1. - sun) - 8.8 * sun_idle,
            ],
            246.,
            2.,
            0.12 + 0.88 * sun,
        );
        cover_circle(
            f,
            [
                486. - 0.65 * dx - 20. * (1. - ring) - 6.8 * ring_idle,
                510. - 0.65 * dy + 34. * (1. - ring) + 7.5 * ring_idle,
            ],
            343. * (0.94 + 0.06 * ring + 0.025 * ring_idle),
            518.,
            ring,
        );

        label(f, "Staff", 101., 438., 105., TITLE_MENU_FACE, CREAM)
            .style
            .tracking = -0.035;
        label(f, "制作人员", 103., 506., 17., SERIF, CREAM)
            .style
            .tracking = 0.25;
        f.image([101., 602., 103., 23.6], TITLE_WORDMARK_TEXTURE, 1.);
        let mark = f.quads.last_mut().unwrap();
        mark.overlay_tint = color([235, 228, 205], 1.);
        mark.bottom_overlay_tint = mark.overlay_tint;

        label(f, "原作", 628., 156., 16.3, SERIF, GOLD)
            .style
            .tracking = 0.12;
        label(f, "Key", 681., 149., 67.5, GARAMOND, INK)
            .style
            .tracking = -0.04;
        for (heading, y) in [("原作主创", 229.), ("简体中文翻译", 524.)] {
            let t = label(f, heading, 628., y, 19.2, SERIF, INK);
            t.style.weight = glyphon::Weight::SEMIBOLD;
            t.style.tracking = 0.03;
        }
        for (role, people, y) in [
            ("剧本", "麻枝 准、魁、涼元悠一", 228.),
            ("原作原画", "樋上いたる", 265.),
            ("音乐", "折戸伸治、戸越まごめ、麻枝 准", 303.),
            ("翻译指导", "toku（澄空）", 588.),
        ] {
            label(
                f,
                role,
                773.,
                y + 1.,
                13.7,
                DEFAULT_FAMILY,
                [111, 97, 79, 255],
            );
            label(f, people, 845., y, STAFF_NAME_SIZE, SERIF, INK);
        }
        label(
            f,
            "翻译",
            773.,
            524.,
            13.7,
            DEFAULT_FAMILY,
            [111, 97, 79, 255],
        );
        for (name, x, y) in [
            ("澄空", 845., 523.),
            ("同话", 891., 523.),
            ("sanpaji", 936., 523.),
            ("Miya", 1008., 523.),
            ("滨北诚司", 845., 551.),
            ("suzutan", 924., 551.),
            ("Mirau", 1002., 551.),
        ] {
            label(f, name, x, y, STAFF_NAME_SIZE, SERIF, INK);
        }

        let rule = entrance(ms, 90, 680.);
        f.horizontal_gradient(
            [628., 342., 533. * rule, 1.],
            color([186, 163, 123], 1.),
            color([217, 201, 169], 0.15),
        );
        f.rect([628., 481., 533., 1.], color([172, 146, 106], 1.));
        label(f, "重制制作", 628., 390., 16.3, SERIF, GOLD)
            .style
            .tracking = 0.12;
        // Garamond's lowercase letters need a larger size to match the other staff names.
        let name = label(f, "murongxin", 718., 390., 26., GARAMOND, INK);
        name.style.italic = true;
        name.style.tracking = -0.025;
        let reveal = entrance(ms, 260, 610.);
        if reveal < 1. {
            name.clip = Some([
                name.rect[0] - 2.,
                name.rect[1],
                5. * name.size * reveal,
                name.rect[3],
            ]);
        }
        for (work, x) in [
            ("程序与界面设计", 628.),
            ("美术重绘", 750.),
            ("剧情演出适配", 832.),
        ] {
            label(f, work, x, 439., 14., DEFAULT_FAMILY, [88, 104, 91, 255]);
        }
        for x in [738., 819.] {
            f.rect([x, 429., 1., 19.], color([135, 148, 132], 0.45));
        }

        if ms > 460 {
            // This map follows each pen stroke, including the two dots written last.
            let progress = ((ms - 460) as f32 / 3220.).min(1.);
            f.image([932.6, 420.6, 216.5, 35.6], STAFF_DEDICATION_TEXTURE, 1.);
            let ink = f.quads.last_mut().unwrap();
            ink.shape = 15.;
            ink.tint = color([128, 89, 88], 1.);
            ink.bottom_tint = ink.tint;
            ink.overlay_tint[0] = progress;
            ink.bottom_overlay_tint = ink.overlay_tint;
        }

        let hover = self.credits.back_hover;
        let center_y = BACK[1] + BACK[3] / 2.;
        let arrow_x = BACK[0] + 13. - if animate { 3. * hover } else { 0. };
        let gold = color([153, 124, 79], 1.);
        f.horizontal_gradient(
            [arrow_x, center_y, 19., 1.],
            gold,
            color([198, 173, 130], 1.),
        );
        line(f, [arrow_x, center_y], [arrow_x + 4., center_y - 4.], gold);
        line(f, [arrow_x, center_y], [arrow_x + 4., center_y + 4.], gold);

        let text_x = BACK[0] + 43.;
        let ink = std::array::from_fn(|i| {
            (GOLD[i] as f32 * (1. - hover) + INK[i] as f32 * hover).round() as u8
        });
        label(f, "返回特别收录", text_x, center_y, 15., SERIF, ink)
            .style
            .tracking = 0.075;
        if hover > 0.001 {
            let width = 90. * hover;
            f.rect(
                [text_x + 90. - width, center_y + 12., width, 1.],
                color([173, 144, 98], hover),
            );
        }
        self.buttons.push(Button {
            rect: BACK,
            action: Action::Back,
        });
    }
}
