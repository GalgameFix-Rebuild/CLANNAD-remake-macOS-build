//! Source calendar layout rebuilt as native 16:9 paper, rules and typography.
use crate::render::Frame;
use clannad_remake::{assets, direction::Calendar};

pub(super) fn draw(frame: &mut Frame, calendar: &Calendar, now: u64, text_visible: bool) {
    let base = calendar.background_opacity(now);
    frame.rect([0., 0., 1280., 720.], [1., 1., 1., base]);
    let art = assets::art(&calendar.illustration).expect("calendar vignette");
    let height = 682.5;
    let width = height * art.size[0] / art.size[1];
    let [left, top] = [25., 20.25];
    let ink = [0.14, 0.14, 0.14, base];
    frame.rect([left - 1., top - 1., width + 2., 0.8], ink);
    frame.rect([left - 1., top + height, width + 2., 0.8], ink);
    frame.rect([left - 1., top - 1., 0.8, height + 2.], ink);
    frame.rect([left + width, top - 1., 0.8, height + 2.], ink);
    let rule_left = left + width + 20.;
    frame.rect(
        [rule_left, 662.25, 1280. - rule_left - 20., 1.],
        [0.16, 0.16, 0.16, base],
    );
    frame.rect(
        [rule_left, 666.75, 1280. - rule_left - 20., 0.7],
        if calendar.id.starts_with('B') {
            [1., 0.82, 0.73, base]
        } else {
            [0.65, 0.65, 0.65, base]
        },
    );
    // Restrained loop ornament, drawn from cubic paths rather than copying the
    // original flat UI bitmap or baking typography into generated artwork.
    if calendar.id.starts_with('B') {
        after_ornament(frame, base);
    } else {
        for path in [
            [[744., 927.], [700., 884.], [850., 837.], [965., 846.]],
            [[965., 846.], [1115., 864.], [1286., 813.], [1215., 770.]],
            [[1215., 770.], [1173., 745.], [1063., 835.], [953., 811.]],
            [[953., 811.], [849., 790.], [1015., 747.], [1090., 778.]],
            [[1090., 778.], [1194., 828.], [1264., 783.], [1232., 748.]],
            [[1232., 748.], [1181., 699.], [1084., 875.], [1026., 818.]],
            [[1026., 818.], [971., 754.], [1060., 730.], [1117., 766.]],
            [[1117., 766.], [1172., 802.], [1287., 741.], [1254., 708.]],
            [[1254., 708.], [1228., 677.], [1197., 720.], [1226., 729.]],
            [[1088., 773.], [1125., 733.], [1100., 706.], [1089., 731.]],
        ] {
            let mut previous = [path[0][0], path[0][1] * 0.75];
            for i in 0..160 {
                let t = i as f32 / 159.;
                let u = 1. - t;
                let point = |axis| {
                    u * u * u * path[0][axis]
                        + 3. * u * u * t * path[1][axis]
                        + 3. * u * t * t * path[2][axis]
                        + t * t * t * path[3][axis]
                };
                let current = [point(0), point(1) * 0.75];
                frame.rect(
                    [
                        previous[0].min(current[0]) - 0.8,
                        previous[1].min(current[1]) - 0.6,
                        (previous[0] - current[0]).abs() + 1.6,
                        (previous[1] - current[1]).abs() + 1.2,
                    ],
                    [0.73, 0.73, 0.73, base * 0.75],
                );
                previous = current;
            }
        }
    }
    if text_visible {
        frame.game_text(
            "calendar.wordmark",
            "C L A N N A D",
            [1078., 676., 182., 34.],
            21.,
            [58, 58, 58, (255. * base) as u8],
        );
    }
    let illustration = calendar.illustration_opacity(now);
    frame.image([left, top, width, height], art.texture, illustration);
    if text_visible && calendar.parts_started_ms.is_some() {
        let x = 794. + calendar.date_offset(now);
        frame.game_text(
            "calendar.date.shadow",
            &calendar.label,
            [x + 2., 604., 480., 70.],
            40.,
            [197, 197, 197, 255],
        );
        frame.game_text(
            "calendar.date",
            &calendar.label,
            [x, 601.5, 480., 70.],
            40.,
            [124, 124, 124, 255],
        );
    }
}

// SCLBB00 has peach flowers and leaves, distinct from SCLAB00's gray loops.
fn after_ornament(frame: &mut Frame, alpha: f32) {
    let tint = [1., 0.82, 0.73, alpha * 0.9];
    for path in [
        [[744., 842.], [845., 958.], [1106., 949.], [1240., 747.]],
        [[900., 920.], [1075., 891.], [1110., 787.], [1274., 732.]],
        [[970., 934.], [1117., 896.], [1170., 846.], [1250., 774.]],
    ] {
        let mut previous = [path[0][0], path[0][1] * 0.75];
        for i in 1..=100 {
            let t = i as f32 / 100.;
            let u = 1. - t;
            let value = |axis: usize| {
                u * u * u * path[0][axis]
                    + 3. * u * u * t * path[1][axis]
                    + 3. * u * t * t * path[2][axis]
                    + t * t * t * path[3][axis]
            };
            let current = [value(0), value(1) * 0.75];
            stroke(frame, previous, current, 1.6, tint);
            previous = current;
        }
    }
    for (a, b, width) in [
        ([978., 903.], [901., 915.], 6.),
        ([1000., 884.], [936., 884.], 6.),
        ([1060., 873.], [991., 855.], 7.),
        ([1085., 860.], [1134., 814.], 7.),
        ([1120., 823.], [1169., 754.], 8.),
        ([1141., 790.], [1218., 755.], 7.),
        ([1143., 848.], [1178., 778.], 7.),
        ([1176., 850.], [1250., 776.], 7.),
        ([1169., 878.], [1084., 896.], 8.),
        ([1126., 900.], [1053., 938.], 7.),
    ] {
        leaf(frame, [a[0], a[1] * 0.75], [b[0], b[1] * 0.75], width, tint);
    }
    for (center, radius, petals) in [
        ([730., 840.], 16., 8),
        ([895., 859.], 12., 8),
        ([863., 922.], 16., 8),
        ([1202., 860.], 58., 9),
    ] {
        let start = [center[0], center[1] * 0.75];
        for i in 0..petals {
            let angle = i as f32 * std::f32::consts::TAU / petals as f32 + 0.12;
            let end = [
                center[0] + radius * angle.cos(),
                (center[1] + radius * angle.sin()) * 0.75,
            ];
            leaf(
                frame,
                start,
                end,
                if radius > 30. { 5.5 } else { 1.7 },
                tint,
            );
        }
    }
}
fn stroke(frame: &mut Frame, a: [f32; 2], b: [f32; 2], width: f32, tint: [f32; 4]) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    frame.rect([a[0], a[1] - width / 2., dx.hypot(dy), width], tint);
    let q = frame.quads.last_mut().unwrap();
    q.rotation = dy.atan2(dx);
    q.pivot = a;
}
fn leaf(frame: &mut Frame, a: [f32; 2], b: [f32; 2], width: f32, tint: [f32; 4]) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let length = dx.hypot(dy);
    let angle = dy.atan2(dx);
    for i in 0..48 {
        let t = (i as f32 + 0.5) / 48.;
        let half = width * (std::f32::consts::PI * t).sin().powf(1.25);
        frame.rect(
            [
                a[0] + length * i as f32 / 48.,
                a[1] - half,
                length / 48. + 0.3,
                half * 2.,
            ],
            tint,
        );
        let q = frame.quads.last_mut().unwrap();
        q.rotation = angle;
        q.pivot = a;
    }
}
