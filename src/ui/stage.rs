//! Stage-only filters and original character motion; UI is never transformed.
use super::*;
use clannad_remake::direction::{PortraitChange, PortraitMotion};

pub(super) struct Effects<'a> {
    pub filter: &'a str,
    pub tone: i32,
    pub motion: Option<&'a PortraitMotion>,
    pub change: Option<&'a PortraitChange>,
    pub now: u64,
    pub animations: &'a AnimationBank,
    pub botan: Option<&'a clannad_remake::direction::Botan>,
}

pub(super) fn draw(
    f: &mut Frame,
    resource: &str,
    portraits: &[String],
    alpha: f32,
    effects: Effects<'_>,
) {
    let start = f.quads.len();
    super::draw_stage(f, resource, portraits, alpha);
    let mut changed_start = None;
    if let Some(change) = effects.change {
        let t = if effects.now < change.started_ms {
            0.
        } else {
            ((effects.now - change.started_ms) as f32 / change.duration_ms.max(1) as f32)
                .clamp(0., 1.)
        };
        if t > 0. {
            for quad in &mut f.quads[start + 1..] {
                quad.tint[3] *= 1. - t;
                quad.bottom_tint[3] *= 1. - t;
            }
            if let Some(art) = clannad_remake::assets::portrait_art(&change.resource, resource) {
                changed_start = Some((f.quads.len(), change.resource.as_str()));
                f.image(art.sprite_rect, art.texture, alpha * t);
            }
        }
    }
    for (index, quad) in f.quads[start..].iter_mut().enumerate() {
        if effects.filter == "sepia" || effects.filter == "negative" {
            quad.shape = if effects.filter == "negative" {
                11.
            } else {
                10.
            };
        }
        if index > 0 && effects.filter != "sepia" && effects.filter != "negative" {
            quad.shape = match effects.tone {
                1 => 40.,
                2 => 41.,
                3 => 20.,
                4 => 21.,
                5 => 22.,
                6 => 23.,
                9 => 30.,
                _ => 0.,
            };
        }
        let portrait = changed_start
            .filter(|(i, _)| *i == start + index)
            .map(|(_, id)| id)
            .or_else(|| {
                index
                    .checked_sub(1)
                    .and_then(|i| portraits.get(i))
                    .map(String::as_str)
            });
        if portrait.is_some_and(|p| p.starts_with("CGBT"))
            && let Some(botan) = effects.botan
        {
            let elapsed = effects.now.saturating_sub(botan.started_ms);
            let elapsed = if botan.looping {
                elapsed % 192
            } else {
                elapsed
            };
            if let Some(frame) = effects
                .animations
                .sample("sbtact00", botan.gan_set, elapsed)
            {
                quad.rect[0] += frame.x as f32;
                quad.rect[1] += frame.y as f32 * 0.75;
            }
        }
        if portrait.is_some_and(|p| p.starts_with("CGSH") || p.starts_with("CGBT"))
            && let Some(motion) = effects.motion
        {
            let elapsed = effects.now.saturating_sub(motion.started_ms);
            if motion.motion == "spin" {
                quad.pivot = [
                    quad.rect[0] + quad.rect[2] * 0.5,
                    quad.rect[1] + quad.rect[3] * 0.5,
                ];
                quad.rotation = std::f32::consts::TAU * elapsed as f32 / 540.;
            } else if motion.motion == "rotate" {
                quad.pivot = [640., 720.];
                quad.rotation = -std::f32::consts::FRAC_PI_2
                    * (elapsed as f32 / motion.duration_ms.max(1) as f32).min(1.);
            } else if motion.motion == "lower" {
                quad.rect[1] += 270. * (elapsed as f32 / motion.duration_ms.max(1) as f32).min(1.);
            } else if motion.motion == "giant_swing" {
                quad.rect[1] += 270.;
                quad.pivot = [640., 1020.];
                quad.rotation = std::f32::consts::TAU * (elapsed as f32 / 800.);
            } else if ["fly", "bounce"].contains(&motion.motion.as_str()) {
                let time = elapsed.min(motion.duration_ms) as f32;
                let scale = (3. * (1. - time / 3000.)).max(0.);
                let (x, y) = if motion.motion == "fly" {
                    (340. * time / 1000., 40. * time / 1000.)
                } else {
                    let mut remaining = time;
                    let mut from = (0., 0.);
                    let mut position = from;
                    for (duration, to) in [
                        (700., (436., 88.)),
                        (600., (258., -332.)),
                        (500., (0., 22.)),
                        (400., (300., 176.)),
                        (300., (400., 80.)),
                        (200., (340., 40.)),
                    ] {
                        let t = (remaining / duration).clamp(0., 1.);
                        position = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
                        if remaining <= duration {
                            break;
                        }
                        remaining -= duration;
                        from = to;
                    }
                    position
                };
                quad.rect = [
                    640. - quad.rect[2] * scale * 0.5 + x,
                    360. - quad.rect[3] * scale * 0.5 + y * 0.75,
                    quad.rect[2] * scale,
                    quad.rect[3] * scale,
                ];
                quad.pivot = [640. + x, 360. + y * 0.75];
                quad.rotation = std::f32::consts::TAU * time / 100.;
            } else {
                let (set, time) = motion.gan_sample(elapsed);
                if let Some(frame) = effects.animations.sample("sshren00", set, time) {
                    quad.rect[0] += frame.x as f32;
                    quad.rect[1] += frame.y as f32 * 0.75;
                    quad.tint[3] *= frame.tr_byte as f32 / 255.;
                    quad.bottom_tint[3] *= frame.tr_byte as f32 / 255.;
                }
            }
        }
    }
}

pub(super) fn overlays(
    f: &mut Frame,
    effects: &clannad_remake::direction::StageEffects,
    now: u64,
    japanese: bool,
) {
    if let Some(title) = &effects.fantasy_title {
        let alpha = title.background_started_ms.map_or(0., |start| {
            ((now.saturating_sub(start)) as f32 / 1000.).min(1.)
        });
        f.horizontal_gradient(
            [0., 0., 1280., 720.],
            [0.98, 1., 0.98, alpha],
            [0.90, 0.97, 0.91, alpha],
        );
        let ink = (title.text_started_ms.map_or(0., |start| {
            (now.saturating_sub(start) as f32 / 800.).min(1.)
        }) * 255.) as u8;
        f.game_text(
            "fantasy.title",
            "幻想世界",
            [742., 610., 430., 65.],
            38.,
            [95, 110, 101, ink],
        );
        f.game_text(
            "fantasy.number",
            match title.number {
                1 => "I",
                2 => "II",
                3 => "III",
                4 => "IV",
                5 => "V",
                6 => "VI",
                7 => "VII",
                _ => "",
            },
            [1140., 610., 100., 65.],
            38.,
            [95, 110, 101, ink],
        );
        if let Some(start) = title.white_started_ms {
            f.rect(
                [0., 0., 1280., 720.],
                [
                    1.,
                    1.,
                    1.,
                    (now.saturating_sub(start) as f32 / 800.).min(1.),
                ],
            );
        }
    }
    let combo = &effects.combo;
    let t = now.saturating_sub(combo.started_ms) as f32;
    if combo.visible {
        if let Some(art) = clannad_remake::assets::art("CGSH30") {
            let bump = (1. - (t / 480.).clamp(0., 1.)) * 35.;
            let angle = if combo.action == "weak" { -0.2 } else { 0.35 };
            let x = 400. + bump;
            let y = 100. + combo.height as f32 * 0.75 - bump;
            f.image([x, y, 400., 400.], art.texture, 1.);
            if let Some(quad) = f.quads.last_mut() {
                quad.rotation = angle * (1. - (t / 480.).clamp(0., 1.));
                quad.pivot = [x + 200., y + 200.];
            }
        }
        if combo.counter_visible && combo.hits > 1 {
            f.game_text(
                "combo.hits",
                format!("{} HITS", combo.hits),
                [980., 54., 290., 120.],
                54.,
                [245, 225, 147, 255],
            );
        }
        if !combo.text.is_empty() && t < 500. {
            f.game_text(
                "combo.text",
                &combo.text,
                [450., 340., 440., 90.],
                38.,
                [250, 246, 235, 255],
            );
        }
    }
    if let Some(art) = combo.slide.as_deref().and_then(clannad_remake::assets::art) {
        let mut rect = art.sprite_rect;
        rect[0] += 650. * (1. - (t / 600.).min(1.));
        f.image(rect, art.texture, 1.);
    }
    if let Some(flash) = &effects.flash {
        let t = now.saturating_sub(flash.started_ms);
        if t < flash.duration_ms {
            f.rect(
                [0., 0., 1280., 720.],
                [
                    flash.color[0] as f32 / 255.,
                    flash.color[1] as f32 / 255.,
                    flash.color[2] as f32 / 255.,
                    1. - t as f32 / flash.duration_ms.max(1) as f32,
                ],
            );
        }
    }
    if let Some((started, duration)) = effects.horizontal_beam {
        let elapsed = now.saturating_sub(started);
        if elapsed < duration {
            let t = elapsed as f32 / duration.max(1) as f32;
            let x = -1280. + t * 2560.;
            f.rect([x, 196., 1280., 22.], [0.75, 0.9, 1., (1. - t) * 0.9]);
            f.rect([x, 204., 1280., 4.], [1., 1., 1., 1. - t]);
        }
    }
    if let Some((started, duration, direction)) = effects.diagonal_beam {
        let elapsed = now.saturating_sub(started);
        if elapsed < duration {
            let t = elapsed as f32 / duration.max(1) as f32;
            for side in [-1, 1] {
                if direction != 0 && side != direction {
                    continue;
                }
                f.rect(
                    [-640. + t * 1920., 350. - t * 260., 1600., 10.],
                    [0.85, 0.94, 1., 1. - t],
                );
                if let Some(q) = f.quads.last_mut() {
                    q.rotation = side as f32 * -0.38;
                    q.pivot = [640., 360.];
                }
            }
        }
    }
    if let Some(title) = &effects.transfer_student {
        let t = now.saturating_sub(title.started_ms).min(title.duration_ms) as f32
            / title.duration_ms.max(1) as f32;
        let alpha = (255. * (t * 45.).min(1.)) as u8;
        let x = 350. + (1. - t) * 160.;
        f.game_text(
            "transfer.title",
            if japanese {
                &title.japanese
            } else {
                &title.text
            },
            [x, 530., 560., 55.],
            30.,
            [245, 247, 255, alpha],
        );
        f.text.last_mut().unwrap().font = if japanese {
            FontTarget::Japanese
        } else {
            FontTarget::Game
        };
        f.text.last_mut().unwrap().style.outline = Some(([24, 36, 52, alpha], 1.2));
        f.game_text(
            "transfer.name",
            if japanese {
                "春原陽平"
            } else {
                "春原阳平"
            },
            [x + 130., 580., 700., 100.],
            64.,
            [245, 247, 255, alpha],
        );
        f.text.last_mut().unwrap().font = if japanese {
            FontTarget::Japanese
        } else {
            FontTarget::Game
        };
        f.text.last_mut().unwrap().style.outline = Some(([24, 36, 52, alpha], 1.2));
    }
}
