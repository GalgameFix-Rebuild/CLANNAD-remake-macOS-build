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
            if let Some(art) = clannad_remake::assets::art(&change.resource) {
                changed_start = Some((f.quads.len(), change.resource.as_str()));
                f.image(art.sprite_rect, art.texture, alpha * t);
            }
        }
    }
    for (index, quad) in f.quads[start..].iter_mut().enumerate() {
        if effects.filter == "sepia" {
            quad.shape = 10.;
        }
        if index > 0 && effects.filter != "sepia" {
            quad.shape = match effects.tone {
                3 => 20.,
                4 => 21.,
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
        if portrait.is_some_and(|p| p.starts_with("CGSH"))
            && let Some(motion) = effects.motion
        {
            let elapsed = effects.now.saturating_sub(motion.started_ms);
            if motion.motion == "rotate" {
                quad.pivot = [640., 720.];
                quad.rotation = -std::f32::consts::FRAC_PI_2
                    * (elapsed as f32 / motion.duration_ms.max(1) as f32).min(1.);
            } else if let Some(frame) = effects.animations.sample(
                "sshren00",
                if motion.motion == "drag" { 1 } else { 0 },
                elapsed,
            ) {
                quad.rect[0] += frame.x as f32;
                quad.rect[1] += frame.y as f32 * 0.75;
                quad.tint[3] *= frame.tr_byte as f32 / 255.;
                quad.bottom_tint[3] *= frame.tr_byte as f32 / 255.;
            }
        }
    }
}
