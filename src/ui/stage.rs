//! Stage-only filters and original character motion; UI is never transformed.
use super::*;
use clannad_remake::direction::{PortraitChange, PortraitMotion};

pub(super) struct Effects<'a> {
    pub composition: Option<&'a clannad_remake::direction::Composition>,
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
    let album = clannad_remake::captions::album_cover(resource);
    if let Some(cover) = album {
        let (left, right) = if cover.pale_backdrop {
            ([0.97, 0.99, 1.0, alpha], [0.88, 0.96, 0.99, alpha])
        } else if cover.blue_backdrop {
            ([0.20, 0.33, 0.44, alpha], [0.53, 0.72, 0.78, alpha])
        } else {
            ([0.89, 0.89, 0.95, alpha], [0.99, 0.90, 0.93, alpha])
        };
        // This matte sits behind the shared transparent case, outside the
        // ordinary background/portrait indexing and character-tone effects.
        f.horizontal_gradient([0., 0., 1280., 720.], left, right);
    }
    let start = f.quads.len();
    let facial = effects.motion.and_then(|motion| {
        motion.facial_resource(
            effects.animations,
            effects.now.saturating_sub(motion.started_ms),
        )
    });
    let variants: Vec<_> = portraits
        .iter()
        .map(|id| {
            if id == "CGSH23" {
                facial.unwrap_or(id).to_owned()
            } else {
                id.clone()
            }
        })
        .collect();
    let composition = effects.composition;
    let custom =
        composition.is_some_and(|c| !c.portraits.is_empty() || c.background_overlay.is_some());
    let overlay = composition.and_then(|c| c.background_overlay.as_ref());
    if custom {
        super::draw_stage(f, resource, &[], alpha);
        if let Some(layer) = overlay {
            super::draw_stage(f, &layer.resource, &[], alpha * layer.alpha as f32 / 255.);
        }
        for id in &variants {
            if let Some(art) = clannad_remake::assets::portrait_art(id, resource) {
                let placement =
                    composition.and_then(|c| c.portraits.iter().find(|p| p.resource == *id));
                f.story_image(
                    id,
                    art.texture,
                    art.sprite_rect,
                    alpha * placement.map_or(1., |p| p.alpha as f32 / 255.),
                    id.starts_with("CG"),
                );
                f.quads.last_mut().unwrap().rect[0] += placement.map_or(0., |p| p.x as f32);
            } else if ["KURO", "SIRO", "AKA"].contains(&id.as_str()) {
                let placement=composition.and_then(|c|c.portraits.iter().find(|p|p.resource==*id));
                let start=f.quads.len();
                super::draw_stage(f,id,&[],alpha*placement.map_or(1.,|p|p.alpha as f32/255.));
                for q in &mut f.quads[start..] {q.rect[0]+=placement.map_or(0.,|p|p.x as f32);}
            }
        }
    } else {
        super::draw_stage(f, resource, &variants, alpha);
    }
    let portrait_start = 1 + usize::from(overlay.is_some());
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
                f.story_image(
                    &change.resource,
                    art.texture,
                    art.sprite_rect,
                    alpha * t,
                    change.resource.starts_with("CG"),
                );
            }
        }
    }
    let darkness = effects.filter.strip_prefix("dark:")
        .and_then(|s|s.parse::<u8>().ok()).unwrap_or(0);
    for (index, quad) in f.quads[start..].iter_mut().enumerate() {
        for channel in 0..3 {
            quad.tint[channel] *= 1. - darkness as f32 / 255.;
            quad.bottom_tint[channel] *= 1. - darkness as f32 / 255.;
        }
        if effects.filter == "sepia" || effects.filter == "negative" {
            quad.shape = if effects.filter == "negative" {
                11.
            } else {
                10.
            };
        }
        if index >= portrait_start && effects.filter != "sepia" && effects.filter != "negative" {
            quad.shape = match effects.tone {
                1 => 40.,
                2 => 41.,
                3 => 20.,
                4 => 21.,
                5 => 22.,
                6 => 23.,
                7 => 24.,
                9 => 30.,
                10 => 42.,
                _ => 0.,
            };
        }
        let portrait = changed_start
            .filter(|(i, _)| *i == start + index)
            .map(|(_, id)| id)
            .or_else(|| {
                index
                    .checked_sub(portrait_start)
                    .and_then(|i| portraits.get(i))
                    .map(String::as_str)
            });
        if portrait.is_some_and(|p| p.starts_with("CGBT"))
            && let Some(botan) = effects.botan
        {
            let elapsed = effects.now.saturating_sub(botan.started_ms);
            let elapsed = if botan.looping {
                // The new hop set includes a 500 ms ground pause (756 ms
                // total). Retain the existing timing of earlier loop sets.
                let period = if botan.gan_set == 2 {
                    effects.animations.animations["sbtact00"].sets[2].duration_ms
                } else {
                    192
                };
                elapsed % period.max(1)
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
    if let Some(cover) = album
        && f.original_pack.is_none()
    {
        draw_album_title(f, resource, cover, alpha);
    }
}

fn draw_album_title(
    f: &mut Frame,
    resource: &str,
    cover: &clannad_remake::captions::AlbumCover,
    alpha: f32,
) {
    if cover.baked_text {
        return;
    }
    let mode = f.text_mode;
    let lines: Vec<(FontTarget, f32, f32)> = if mode.bilingual() {
        let primary = mode.primary();
        let secondary = if primary == FontTarget::Japanese { FontTarget::Game } else { FontTarget::Japanese };
        vec![(primary, 71., 28.), (secondary, 112., 23.)]
    } else {
        vec![(mode.primary(), 84., 32.)]
    };
    for (font, y, preferred) in lines {
        let (title, prefix) = if font == FontTarget::Japanese {
            (cover.japanese.as_str(), cover.red_prefix_japanese.as_str())
        } else {
            (cover.chinese.as_str(), cover.red_prefix_chinese.as_str())
        };
        let units = |text: &str| -> f32 {
            text.chars().map(|c| if c.is_ascii_whitespace() { 0.34 } else if c.is_ascii() { 0.62 } else { 1. }).sum()
        };
        let size = preferred.min(590. / units(title).max(1.));
        let purple = [99, 87, 162, (255. * alpha) as u8];
        let style = TextStyle::default();
        let id = format!("album.{resource}.{}", font.index());
        if prefix.is_empty() {
            f.styled_text(id, title, [340., y, 660., 49.], size, purple,
                TextStyle { centered: true, ..style });
            f.text.last_mut().unwrap().font = font;
        } else {
            let left = 670. - units(title) * size * 0.5;
            let prefix_width = units(prefix) * size;
            f.styled_text(format!("{id}.prefix"), prefix, [left, y, prefix_width + 20., 49.], size,
                [192, 65, 91, (255. * alpha) as u8], style);
            f.text.last_mut().unwrap().font = font;
            f.styled_text(format!("{id}.suffix"), title.strip_prefix(prefix).unwrap_or(title),
                [left + prefix_width, y, 1010. - left - prefix_width, 49.], size, purple, style);
            f.text.last_mut().unwrap().font = font;
        }
    }
    f.styled_text(format!("album.{resource}.artist"), "Yusuke Yoshino",
        [753., 163., 247., 36.], 23., [64, 137, 182, (255. * alpha) as u8],
        TextStyle { right_aligned: true, ..Default::default() });
    f.text.last_mut().unwrap().font = FontTarget::Ui;
}

pub(super) fn overlays(
    f: &mut Frame,
    effects: &clannad_remake::direction::StageEffects,
    flags: &std::collections::HashMap<String, i32>,
    now: u64,
    japanese: bool,
) {
    if let Some(movie) = &effects.movie {
        let frames = clannad_remake::movies::frames(&movie.resource);
        let index = clannad_remake::movies::frame_index(&movie.resource, now.saturating_sub(movie.started_ms));
        f.rect([0., 0., 1280., 720.], [0., 0., 0., 1.]);
        if let Some((texture, _)) = frames.get(index.min(frames.len().saturating_sub(1))) {
            f.image([160., 0., 960., 720.], *texture, 1.);
        }
        if let Some((start, duration)) = effects.movie_fade_to_white {
            f.rect([0., 0., 1280., 720.], [1., 1., 1., (now.saturating_sub(start) as f32 / duration.max(1) as f32).min(1.)]);
        }
    }
    super::true_credits::draw(f, effects, now);
    let start_layers = (f.quads.len(), f.text.len());
    if let Some(start) = effects.route_credits {
        let elapsed = now.saturating_sub(start);
        let white = (elapsed as f32 / 20000.).min(1.);
        if clannad_remake::credits::misae_prelude(flags) && elapsed < 10000 {
            // Native text is composited after the quads, so apply both source fades.
            let alpha = (1. - elapsed as f32 / 10000.) * (1. - white);
            super::draw_native_caption(f, "FGMS15", alpha, 360.);
        }
        f.rect([0., 0., 1280., 720.], [1., 1., 1., white]);
        let roll = clannad_remake::credits::SchoolRoll::from_flags(flags);
        let (y, fade) = roll.scroll(elapsed);
        for (i, sheet) in roll.sheets.iter().enumerate() {
            if let Some(art) = clannad_remake::assets::art(sheet) {
                let (x, w) = if f.original_pack.is_some() {
                    (0., 1280.)
                } else {
                    (160., 960.)
                };
                f.image([x, y + i as f32 * 1500., w, 1500.], art.texture, 1.);
            }
        }
        f.rect([0., 0., 1280., 720.], [1., 1., 1., fade]);
        if elapsed >= 137000 {
            let opacity = if elapsed < 142000 {
                (elapsed - 137000) as f32 / 5000.
            } else {
                1. - elapsed.saturating_sub(144000) as f32 / 5000.
            };
            f.game_text(
                "route-credits.copyright",
                "© VisualArt's / Key",
                [860., 660., 360., 40.],
                18.,
                [75, 75, 75, (255. * opacity.clamp(0., 1.)) as u8],
            );
        }
    }
    for c in &effects.graphic_captions {
        if matches!(c.resource.as_str(), "NAGISA_EC" | "NAGISA_EC_INTRO") {
            super::after_captions::draw(f, &c.resource, c.started_ms, c.clearing_ms, now);
            continue;
        }
        if clannad_remake::captions::get(&c.resource).is_some() {
            let elapsed = now.saturating_sub(c.started_ms) as f32;
            let alpha = if let Some(duration) = c.clearing_ms {
                1. - (elapsed / duration.max(1) as f32).min(1.)
            } else {
                // SPAPA10 GAN0 is invisible for1700ms, then reveals over2310ms.
                let delay = match c.resource.as_str() { "SPAPA10" => 1700, "SZZD00" => 500, "SZZD10" => 1800, _ => 0 };
                ((elapsed - delay as f32).max(0.) / c.duration_ms.saturating_sub(delay).max(1) as f32).min(1.)
            };
            if let Some((prefix, suffix, first)) = match c.resource.as_str() {
                "SZZD20_3" => Some(("SZZD20_3", "SZZD20_4", true)),
                "SZZD20_4" => Some(("SZZD20_3", "SZZD20_4", false)),
                "SZZD20_6" => Some(("SZZD20_6", "SZZD20_7", true)),
                "SZZD20_7" => Some(("SZZD20_6", "SZZD20_7", false)), _ => None,
            } {
                draw_memory_split(f, prefix, suffix, first, alpha, c.y * 0.75);
            } else { super::draw_native_caption(f, &c.resource, alpha, c.y * 0.75); }
            continue;
        }
        if c.resource == "KOTOMI_CARD" {
            let text = if japanese {
                "みんなよりことみへ\n前よりいい音♪"
            } else {
                "大家送给琴美\n声音比以前更动听♪"
            };
            f.game_text(
                "kotomi-gift-card",
                text,
                [650., 325., 510., 150.],
                28.,
                [86, 60, 100, 255],
            );
            continue;
        }
        let resource = if japanese {
            c.resource.clone()
        } else {
            format!("{}_ZH", c.resource)
        };
        if let Some(art) = clannad_remake::assets::art(&resource) {
            let elapsed = now.saturating_sub(c.started_ms) as f32;
            let alpha = if let Some(ms) = c.clearing_ms {
                1. - (elapsed / ms.max(1) as f32).min(1.)
            } else {
                (elapsed / c.duration_ms.max(1) as f32).min(1.)
            };
            let [w, h] = [art.size[0] * 0.75, art.size[1] * 0.75];
            // The source canvas is1280x960. Keep letter glyphs proportional,
            // map their centres into1280x720, and retain the original spread across x.
            f.image(
                [c.x - w * 0.5, c.y * 0.75 - h * 0.5, w, h],
                art.texture,
                alpha,
            );
        }
    }
    if let Some(start) = effects.light_gain {
        let elapsed = now.saturating_sub(start) as f32;
        if let Some(art) =
            clannad_remake::assets::art(effects.light_gain_resource.as_deref().unwrap_or("SHGET00"))
        {
            f.image(
                [0., 0., 1280., 720.],
                art.texture,
                (elapsed / 1500.).min(1.),
            );
        }
        let t = ((elapsed - 1500.) / 4200.).clamp(0., 1.);
        for i in 0..8 {
            let phase = i as f32 * 2.39996;
            let spread = if i == 0 { 0. } else { 42. + i as f32 * 7. };
            let x = 640. + phase.cos() * spread * (1. - t);
            let y = -75. + 585. * t + phase.sin() * spread * (1. - t);
            f.glow([x - 24., y - 24., 48., 48.], [0.86, 0.97, 1., t], false);
        }
        f.glow([550., 420., 180., 180.], [0.90, 0.98, 1., t], false);
        let white = ((elapsed - 4579.) / 1121.).clamp(0., 1.);
        f.rect([0., 0., 1280., 720.], [1., 1., 1., white]);
    }
    if let Some(started) = effects.light_release {
        let elapsed = now.saturating_sub(started) as f32;
        let opacity = if elapsed < 1300. {
            elapsed / 1300.
        } else {
            1. - (elapsed - 1300.) / 1800.
        };
        f.rect([0., 0., 1280., 720.], [1., 1., 1., opacity.clamp(0., 1.)]);
    }
    if let Some(started) = effects.baseball_credits {
        draw_baseball_credits(f, now.saturating_sub(started), japanese);
    }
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
                8 => "VIII",
                9 => "IX",
                10 => "X",
                11 => "XI",
                12 => "XII",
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
        f.story_image(art.resource, art.texture, art.sprite_rect, 1., true);
        f.quads.last_mut().unwrap().rect[0] += 650. * (1. - (t / 600.).min(1.));
    }
    if let Some((started, duration, reverse)) = effects.additive_white {
        let alpha = (now.saturating_sub(started) as f32 / duration.max(1) as f32).min(1.);
        let alpha = if reverse { 1. - alpha } else { alpha };
        f.rect([0., 0., 1280., 720.], [1., 1., 1., alpha]);
        f.quads.last_mut().unwrap().additive = true;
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
    if let Some(title) = &effects.fuko_teaser {
        let elapsed = now.saturating_sub(title.started_ms);
        let t = (elapsed as f32 / title.duration_ms.max(1) as f32).min(1.);
        f.rect([230., 286., 820., 154.], [0.03, 0.06, 0.08, 0.68]);
        f.game_text(
            "fuko.teaser.title",
            if japanese {
                &title.japanese
            } else {
                &title.text
            },
            [280., 307., 760., 56.],
            34.,
            [255, 255, 255, 255],
        );
        f.game_text(
            "fuko.teaser.soon",
            "…COMING SOON!!",
            [320. + 350. * t, 376., 500., 50.],
            30.,
            [255, 255, 255, 255],
        );
    }
    if let Some(start) = effects.death_title {
        // Source seen9074 #Z01: word groups settle at 0/260/520 ms.
        let elapsed = now.saturating_sub(start);
        for (i, word) in ["You", "Are", "Dead!"].iter().enumerate() {
            let begins = i as u64 * 260;
            if elapsed < begins {
                continue;
            }
            let t = ((elapsed - begins) as f32 / 200.).min(1.);
            let shake = if elapsed - begins < 70 {
                5. * ((elapsed - begins) as f32 * 0.3).sin()
            } else {
                0.
            };
            f.game_text(
                &format!("death.word.{i}"),
                *word,
                [
                    385. + i as f32 * 170. + (1. - t) * 140.,
                    315. + shake,
                    180.,
                    80.,
                ],
                48.,
                [250, 250, 250, 255],
            );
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
    if f.quads.len() != start_layers.0 || f.text.len() != start_layers.1 {
        f.pillarbox_stage(start_layers);
    }
}

/// Source seen9999 #Z02: native widescreen layout of the original result roll.
fn draw_baseball_credits(f: &mut Frame, elapsed: u64, japanese: bool) {
    let sky = clannad_remake::assets::art("BG080");
    if let Some(sky) = sky {
        f.image([0., 0., 1280., 720.], sky.texture, 1.);
    }
    f.rect([0., 0., 1280., 720.], [0.93, 0.97, 1., 0.55]);
    let members = [
        (
            "CGSH10",
            "春原 阳平",
            "春原 陽平",
            "捕手",
            "0.000",
            "4   0   0   0   1   0",
            "",
        ),
        (
            "CGKY11",
            "藤林 杏",
            "藤林 杏",
            "游击手",
            "0.750",
            "4   3   0   0   0   0",
            "",
        ),
        (
            "CGMS10E",
            "相乐 美佐枝",
            "相楽 美佐枝",
            "三垒手",
            "0.750",
            "4   3   0   0   1   0",
            "",
        ),
        (
            "CGNG10",
            "古河 渚",
            "古河 渚",
            "投手",
            "0.333",
            "3   1   0   0   0   2",
            "自责分 4   防御率 5.68   投球 6⅓",
        ),
        (
            "CGTM10",
            "坂上 智代",
            "坂上 智代",
            "中外野手",
            "0.500",
            "4   2   4   0   0   0",
            "",
        ),
        (
            "CGYS13A",
            "芳野 祐介",
            "芳野 祐介",
            "左外野手",
            "0.500",
            "4   2   1   0   0   0",
            "",
        ),
        (
            "CGME12",
            "春原 芽衣",
            "春原 芽衣",
            "二垒手",
            "0.750",
            "4   3   0   0   0   0",
            "",
        ),
        (
            "CGFU12",
            "伊吹 风子",
            "伊吹 風子",
            "右外野手",
            "0.667",
            "3   2   0   0   1   1",
            "",
        ),
        (
            "CGAK23A",
            "古河 秋生",
            "古河 秋生",
            "投手",
            "0.000",
            "1   0   0   1   0   0",
            "自责分 0   防御率 0.00   投球 1⅔",
        ),
    ];
    if elapsed < 21000 {
        f.game_text(
            "baseball.open",
            if japanese {
                "古河ベイカーズ"
            } else {
                "古河烘焙师"
            },
            [690., 270., 550., 70.],
            42.,
            [36, 68, 75, 255],
        );
        f.game_text(
            "baseball.date",
            "4.29",
            [695., 350., 450., 60.],
            30.,
            [67, 92, 99, 255],
        );
        return;
    }
    let scroll_time = elapsed - 21000;
    let index = ((scroll_time / 11000) as usize).min(members.len() - 1);
    let (resource, cn, jp, position, average, stats, pitching) = members[index];
    let phase = scroll_time.saturating_sub(index as u64 * 11000).min(11000) as f32;
    let opacity = (phase / 1500.).min((11000. - phase) / 1200.).clamp(0., 1.);
    if let Some(art) = clannad_remake::assets::art(resource) {
        f.story_image(resource, art.texture, art.sprite_rect, opacity, true);
        f.quads.last_mut().unwrap().rect[0] -= 280. + 180. * (1. - (phase / 3500.).clamp(0., 1.));
    }
    f.rect([610., 78., 630., 185.], [0.02, 0.18, 0.14, 0.93]);
    let score_rows = [
        ("TEAM", ["1", "2", "3", "4", "5", "6", "7", "8", "R"]),
        (
            "Smells Like Teen Spirit",
            ["0", "0", "0", "1", "1", "2", "1", "0", "5"],
        ),
        (
            if japanese {
                "古河ベイカーズ"
            } else {
                "古河烘焙师"
            },
            ["4", "0", "0", "0", "0", "1", "0", "1x", "6"],
        ),
    ];
    for (i, (team, cells)) in score_rows.iter().enumerate() {
        let y = 96. + i as f32 * 51.;
        f.game_text(
            format!("baseball.team.{i}"),
            *team,
            [630., y, 270., 46.],
            20.,
            [240, 250, 245, 255],
        );
        for (col, cell) in cells.iter().enumerate() {
            f.game_text(
                format!("baseball.score.{i}.{col}"),
                *cell,
                [908. + col as f32 * 35., y, 34., 46.],
                23.,
                [240, 250, 245, 255],
            );
        }
    }
    let y = 346. - phase / 11000. * 70.;
    f.game_text(
        "baseball.name",
        if japanese { jp } else { cn },
        [650., y, 570., 65.],
        40.,
        [29, 55, 75, 255],
    );
    f.game_text(
        "baseball.position",
        position,
        [653., y + 70., 550., 42.],
        25.,
        [63, 87, 99, 255],
    );
    f.game_text(
        "baseball.avg",
        format!("{}  {average}", if japanese { "打率" } else { "打击率" }),
        [653., y + 126., 560., 48.],
        29.,
        [29, 55, 75, 255],
    );
    f.game_text(
        "baseball.stat.heading",
        if japanese {
            "打席 安打 打点 四球 失策 三振"
        } else {
            "打席 安打 打点 四坏 失误 三振"
        },
        [653., y + 187., 560., 40.],
        23.,
        [63, 87, 99, 255],
    );
    f.game_text(
        "baseball.stat",
        stats,
        [665., y + 229., 560., 48.],
        28.,
        [29, 55, 75, 255],
    );
    f.game_text(
        "baseball.pitching",
        pitching,
        [653., y + 286., 580., 43.],
        22.,
        [63, 87, 99, 255],
    );
    if elapsed >= 120000 {
        let white = ((elapsed - 120000) as f32 / 5000.).min(1.);
        f.rect([0., 0., 1280., 720.], [1., 1., 1., white]);
        if elapsed >= 125000 {
            f.game_text(
                "baseball.end",
                "CLANNAD",
                [450., 295., 650., 100.],
                60.,
                [56, 76, 91, 255],
            );
            f.game_text(
                "baseball.key",
                "Key",
                [595., 430., 300., 60.],
                32.,
                [81, 99, 112, 255],
            );
        }
    }
}

#[cfg(test)]
mod april30_tests {
    use super::*;

    #[test]
    fn april30_facial_frames_reach_the_actual_stage_quads() {
        let bank = AnimationBank::embedded().unwrap();
        let motion = PortraitMotion {
            motion: "facial2".into(),
            started_ms: 1000,
            duration_ms: 384,
        };
        let portraits = vec!["CGSH23".into()];
        for (elapsed, id) in [
            (0, "CGSH23"),
            (96, "CGSH23F1"),
            (192, "CGSH23F2"),
            (288, "CGSH23F3"),
        ] {
            let mut frame = Frame::default();
            draw(
                &mut frame,
                "BG016",
                &portraits,
                1.,
                Effects {
                    composition: None,
                    filter: "none",
                    tone: 0,
                    motion: Some(&motion),
                    change: None,
                    now: 1000 + elapsed,
                    animations: &bank,
                    botan: None,
                },
            );
            let art = clannad_remake::assets::art(id).unwrap();
            assert_eq!(frame.quads.len(), 2);
            assert_eq!(frame.quads[1].texture, art.texture);
            let body = bank.sample("sshren00", 4, elapsed).unwrap();
            assert_eq!(frame.quads[1].rect[0], art.sprite_rect[0] + body.x as f32);
        }
    }
}

#[cfg(test)]
mod may_tests {
    use super::*;
    use clannad_remake::direction::{Movie, StageEffects};
    #[test]
    fn school_credits_follow_session_flags_and_fade_the_localized_misae_card() {
        use crate::fonts::TextMode;
        let effects = StageEffects { route_credits: Some(100), ..Default::default() };
        for (anarchy, kotomi, variant) in [(0, 0, 3), (0, 1, 2), (1, 0, 1), (1, 1, 1)] {
            let flags = [("@アナキーエンドロール".into(), anarchy), ("@ことみエンドロール".into(), kotomi)].into();
            let mut frame = Frame::default();
            overlays(&mut frame, &effects, &flags, 60100, false);
            for sheet in 0..3 {
                let art = clannad_remake::assets::art(&format!("SR_NAME{variant}_{sheet}")).unwrap();
                assert!(frame.quads.iter().any(|q| q.texture == art.texture));
            }
            assert!(frame.text.is_empty());
        }

        let flags = [("@美佐枝エンドロール".into(), 1)].into();
        let caption = clannad_remake::captions::get("FGMS15").unwrap();
        for (mode, expected) in [
            (TextMode::Chinese, vec![caption.chinese.as_str()]),
            (TextMode::Japanese, vec![caption.japanese.as_str()]),
            (TextMode::BilingualChinese, vec![caption.chinese.as_str(), caption.japanese.as_str()]),
        ] {
            for (elapsed, opacity) in [(0, 255), (5000, 95), (10000, 0), (20000, 0)] {
                let mut frame = Frame { text_mode: mode, ..Default::default() };
                overlays(&mut frame, &effects, &flags, 100 + elapsed, mode == TextMode::Japanese);
                if opacity == 0 {
                    assert!(frame.text.is_empty());
                } else {
                    assert_eq!(frame.text.iter().map(|t| t.value.as_str()).collect::<Vec<_>>(), expected);
                    assert!(frame.text.iter().all(|t| t.color[3] == opacity));
                }
            }
        }
    }

    #[test]
    fn may01_02_cinematics_use_source_cadence_ratio_credits_and_new_hand_art() {
        let mut effects = StageEffects::default();
        effects.movie = Some(Movie {
            resource: "OP00".into(),
            started_ms: 100,
            duration_ms: 152818,
        });
        for (elapsed, index) in [(0, 0), (1001, 30), (152818, 4565)] {
            let mut frame = Frame::default();
            overlays(&mut frame, &effects, &Default::default(), 100 + elapsed, false);
            let quad = frame
                .quads
                .iter()
                .find(|q| q.texture == clannad_remake::assets::OP00_FRAMES[index].0)
                .unwrap();
            assert_eq!(quad.rect, [160., 0., 960., 720.]);
            let image =
                image::load_from_memory(clannad_remake::assets::OP00_FRAMES[index].1).unwrap();
            assert_eq!((image.width(), image.height()), (960, 720));
        }
        effects.movie = None;
        effects.route_credits = Some(100);
        for (elapsed, alpha) in [(0, 0.), (10000, 0.5), (20000, 1.)] {
            let mut frame = Frame::default();
            overlays(&mut frame, &effects, &Default::default(), 100 + elapsed, false);
            assert_eq!(frame.quads[0].tint[3], alpha);
        }
        let mut frame = Frame::default();
        overlays(&mut frame, &effects, &Default::default(), 45100, false);
        for i in 0..3 {
            let art = clannad_remake::assets::art(&format!("SR_NAME3_{i}")).unwrap();
            assert!(frame.quads.iter().any(|q| q.texture == art.texture));
        }
        effects.route_credits = None;
        effects.light_gain = Some(100);
        let mut frame = Frame::default();
        overlays(&mut frame, &effects, &Default::default(), 3100, false);
        let hand = clannad_remake::assets::art("SHGET00").unwrap();
        assert!(frame.quads.iter().any(|q| q.texture == hand.texture));
        assert!(frame.quads.len() > 8);
    }
}

#[cfg(test)]
mod may03_tests {
    use super::*;
    #[test]
    fn may03_looping_botan_hop_retains_source_ground_pause() {
        let bank = AnimationBank::embedded().unwrap();
        assert_eq!(bank.animations["sbtact00"].sets[2].duration_ms, 756);
        let botan = clannad_remake::direction::Botan {
            resource: "CGBT11".into(),
            gan_set: 2,
            looping: true,
            started_ms: 0,
        };
        let rect = |now| {
            let mut frame = Frame::default();
            draw(
                &mut frame,
                "BG039",
                &["CGBT11".into()],
                1.,
                Effects {
                    composition: None,
                    filter: "none",
                    tone: 0,
                    motion: None,
                    change: None,
                    now,
                    animations: &bank,
                    botan: Some(&botan),
                },
            );
            frame.quads[1].rect
        };
        assert_eq!(rect(100), rect(856));
        assert!(rect(100)[1] < rect(0)[1]);
        assert_eq!(rect(300), rect(700));
        assert_eq!(rect(700), rect(0));
    }
}

#[cfg(test)]
mod may04_06_tests {
    use super::*;
    #[test]
    fn may04_06_fantasy_ix_teaser_and_opaque_foreground_render() {
        let mut e = clannad_remake::direction::StageEffects::default();
        e.fantasy_title = Some(clannad_remake::direction::FantasyTitle {
            number: 9,
            started_ms: 0,
            white_out: false,
            background_started_ms: Some(0),
            text_started_ms: Some(0),
            white_started_ms: None,
        });
        let mut frame = Frame::default();
        overlays(&mut frame, &e, &Default::default(), 2000, false);
        assert!(frame.text.iter().any(|t| t.value == "IX"));
        e.fantasy_title = None;
        e.fuko_teaser=Some(serde_json::from_value(serde_json::json!({"text":"最终海星使·风子","japanese":"ファイナルヒトデ使い・風子","started_ms":100,"duration_ms":640})).unwrap());
        let mut a = Frame::default();
        let mut b = Frame::default();
        overlays(&mut a, &e, &Default::default(), 100, false);
        overlays(&mut b, &e, &Default::default(), 740, true);
        assert!(a.text.iter().any(|t| t.value == "最终海星使·风子"));
        assert!(
            b.text
                .iter()
                .any(|t| t.value == "ファイナルヒトデ使い・風子")
        );
        let x = |f: &Frame| {
            f.text
                .iter()
                .find(|t| t.id == "fuko.teaser.soon")
                .unwrap()
                .rect[0]
        };
        assert_eq!(x(&b) - x(&a), 350.);
        let bank = AnimationBank::embedded().unwrap();
        for resource in ["FGKY03A", "FGKY03C"] {
            let mut frame = Frame::default();
            draw(
                &mut frame,
                "BG035",
                &[resource.into()],
                1.,
                Effects {
                    composition: None,
                    filter: "none",
                    tone: 0,
                    motion: None,
                    change: None,
                    now: 0,
                    animations: &bank,
                    botan: None,
                },
            );
            let art = clannad_remake::assets::art(resource).unwrap();
            assert!(
                frame
                    .quads
                    .iter()
                    .any(|q| q.texture == art.texture && q.rect == [0., 0., 1280., 720.])
            );
        }
    }
}

#[cfg(test)]
mod may12_tests {
    use super::*;
    #[test]
    fn may12_white_overlay_uses_addition_in_both_directions() {
        for (reverse, expected) in [(false, 0.25), (true, 0.75)] {
            let effects = clannad_remake::direction::StageEffects {
                additive_white: Some((1000, 3000, reverse)),
                ..Default::default()
            };
            let mut frame = Frame::default();
            overlays(&mut frame, &effects, &Default::default(), 1750, false);
            let q = frame.quads.last().unwrap();
            assert!(q.additive);
            assert_eq!(q.rect, [0., 0., 1280., 720.]);
            assert!((q.tint[3] - expected).abs() < 0.001);
        }
        let mut frame = Frame::default();
        overlays(&mut frame, &Default::default(), &Default::default(), 1750, false);
        assert!(frame.quads.is_empty());
    }
}

#[cfg(test)]
mod may16_tests {
    use super::*;
    use clannad_remake::direction::Director;
    #[test]
    fn may16_composition_reaches_actual_quads_after_restore() {
        let bank = AnimationBank::embedded().unwrap();
        let base = Director::embedded().unwrap();
        for id in [
            "chapter31.ryou.02109530",
            "chapter31.ryou.02111200",
            "chapter31.ryou.02112970",
        ] {
            let mut d = base.clone();
            d.seek(id).unwrap();
            let saved = d.snapshot();
            d.restore(saved, id).unwrap();
            let c = &d.state.effects.composition;
            let mut f = Frame::default();
            draw(
                &mut f,
                &d.state.resource,
                &d.state.portraits,
                1.,
                Effects {
                    composition: Some(c),
                    filter: &d.state.filter_mode,
                    tone: 0,
                    motion: None,
                    change: None,
                    now: d.now_ms,
                    animations: &bank,
                    botan: None,
                },
            );
            if let Some(overlay) = &c.background_overlay {
                assert!((f.quads[1].tint[3] - overlay.alpha as f32 / 255.).abs() < 0.001, "{id}: overlay={} actual={:?}",overlay.alpha,f.quads.iter().map(|q|(q.texture,q.tint[3])).collect::<Vec<_>>());
            }
            for (i, p) in c.portraits.iter().enumerate() {
                let art = clannad_remake::assets::art(&p.resource).unwrap();
                let q = &f.quads[1 + i];
                assert_eq!(q.rect[0], art.sprite_rect[0] + p.x as f32);
                assert!((q.tint[3] - p.alpha as f32 / 255.).abs() < 0.001);
            }
        }
    }
}

// Both delayed source halves are laid out as one localized line.
fn draw_memory_split(f: &mut Frame, prefix: &str, suffix: &str, first: bool, alpha: f32, center_y: f32) {
    let a = clannad_remake::captions::get(prefix).unwrap();
    let b = clannad_remake::captions::get(suffix).unwrap();
    let lines = if f.text_mode.bilingual() {
        vec![(&a.chinese, &b.chinese, FontTarget::Game, center_y - 56., 28.), (&a.japanese, &b.japanese, FontTarget::Japanese, center_y - 8., 24.)]
    } else if f.text_mode.primary() == FontTarget::Japanese {
        vec![(&a.japanese, &b.japanese, FontTarget::Japanese, center_y - 26., 28.)]
    } else { vec![(&a.chinese, &b.chinese, FontTarget::Game, center_y - 26., 28.)] };
    for (i, (a, b, font, y, size)) in lines.into_iter().enumerate() {
        let aw = a.chars().count() as f32 * size; let bw = b.chars().count() as f32 * size;
        let left = 640. - (aw + bw) / 2.;
        let (text, x, width) = if first { (a, left, aw) } else { (b, left + aw, bw) };
        f.styled_text(format!("memory.{prefix}.{first}.{i}"), text, [x,y,width,52.], size, [0,0,0,(255.*alpha)as u8], TextStyle { centered: true, ..Default::default() });
        f.text.last_mut().unwrap().font = font;
    }
}
