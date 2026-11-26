//! Full-screen episode 22 excerpt synchronized to the ending script's master clock.
use crate::{
    fonts::FontTarget,
    render::{Frame, TV_ENDING_TEXTURE, TextStyle},
};
use clannad_remake::{direction::StageEffects, movies::TV_FILM};

pub(super) fn draw(f: &mut Frame, effects: &StageEffects, now: u64) {
    let Some(start) = effects.true_credits else {
        return;
    };
    let picture = TV_FILM.picture_at(now.saturating_sub(start));
    let screen = [0., 0., 1280., 720.];
    f.image(screen, TV_ENDING_TEXTURE + picture, 1.);
    let alpha = skip_fade(effects, now);
    if alpha > 0. {
        f.rect(screen, [1., 1., 1., alpha]);
    }
}

fn skip_fade(effects: &StageEffects, now: u64) -> f32 {
    effects
        .true_credits_skip_fade
        .map_or(0., |(start, duration)| {
            (now.saturating_sub(start) as f32 / duration.max(1) as f32).min(1.)
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CaptionStyle {
    Dialogue,
    TopLyric,
    BottomLyric,
}

// Relative to the first frame of the excerpt, across both movie parts.
const CAPTIONS: &[(u64, u64, CaptionStyle, &str)] = {
    use CaptionStyle::*;
    &[
        (2740, 7420, Dialogue, "团子 团子 团子 团子"),
        (7420, 12110, Dialogue, "团子 团子大家族"),
        (12230, 17100, Dialogue, "团子 团子 团子 团子"),
        (17100, 20820, Dialogue, "团子大家族"),
        (22960, 29450, Dialogue, "如果小镇也像人一样有自己的意识和心"),
        (
            30050,
            36760,
            Dialogue,
            "然后也有希望让住在这里的人都获得幸福的想法的话…",
        ),
        (
            37520,
            41150,
            Dialogue,
            "那么这样的奇迹说不定就是这个小镇所引发的",
        ),
        (41240, 58810, TopLyric, "远方的稻穗之海 随着风儿轻轻摇摆"),
        (43070, 46500, Dialogue, "但这应该也不是什么奇迹吧"),
        (47550, 50450, Dialogue, "热爱小镇的人们住在小镇里"),
        (50630, 53690, Dialogue, "热爱人们的小镇爱着所有的人"),
        (54750, 58840, Dialogue, "这是随处可见的理所当然的事情"),
        (60330, 78170, TopLyric, "扬起风帆 我们启程前往回忆的深处"),
        (
            60450,
            65280,
            Dialogue,
            "我们爱着这个小镇 同时被这个小镇所抚育着",
        ),
        (66900, 69300, Dialogue, "小镇就是个大家族吗"),
        (70150, 73190, Dialogue, "是的 就是团子大家族"),
        (74010, 75020, Dialogue, "说的是啊"),
        (77000, 79250, Dialogue, "我觉得我也终于明白了"),
        (79550, 93530, BottomLyric, "曾经的一幕幕悲伤"),
        (93620, 100350, BottomLyric, "依然历历在目？ 或是早已淡忘？"),
        (
            121550,
            130860,
            BottomLyric,
            "那只小手不知何时有了能超越我们的坚强",
        ),
        (
            131200,
            140680,
            BottomLyric,
            "穿过满是葡萄的长廊 告别充满泪水的时光",
        ),
        (
            140760,
            150070,
            BottomLyric,
            "即使不再牵着那只小手 我们也会沿着这条道路前行",
        ),
        (
            150490,
            160180,
            BottomLyric,
            "总有一天 会成为一段最珍贵的回忆",
        ),
        (161180, 178710, BottomLyric, "季节变迁 那曾经刺骨的寒风"),
        (180370, 197170, BottomLyric, "已在春天的歌声中 沉入梦乡"),
        (
            198690,
            207920,
            BottomLyric,
            "那只小手不知何时有了能超越我们的坚强",
        ),
        (
            208230,
            217580,
            BottomLyric,
            "满是泪水的脸颊 又会映出多灿烂的笑容",
        ),
        (
            217900,
            227090,
            BottomLyric,
            "即使不再牵着那只小手 我们也会沿着这条道路前行",
        ),
        (
            227500,
            236950,
            BottomLyric,
            "然后在那一天 成为了属于我们的回忆",
        ),
        (237030, 246450, BottomLyric, "那只小手不知何时已将我们超越"),
        (
            246700,
            259260,
            BottomLyric,
            "在随后的日子 我们迎来了崭新的季节",
        ),
    ]
};

pub(super) fn draw_subtitles(f: &mut Frame, effects: &StageEffects, now: u64) {
    let Some(start) = effects.true_credits else {
        return;
    };
    if !f.text_mode.languages().contains(&FontTarget::Game) {
        return;
    }
    let elapsed = now.saturating_sub(start);
    let visibility = 1. - skip_fade(effects, now);
    for &(from, until, style, value) in CAPTIONS {
        if !(from..until).contains(&elapsed) {
            continue;
        }
        let opacity = visibility
            * match style {
                CaptionStyle::Dialogue => 1.,
                _ => ((elapsed - from).min(until - elapsed) as f32 / 200.).min(1.),
            };
        let top = style == CaptionStyle::TopLyric;
        let size = if top { 29. } else { 33. };
        let y = if top { 18. } else { 720. - 24. - size * 1.5 };
        // Keep the backing close to the Chinese line, including half-width spaces.
        let ems: f32 = value
            .chars()
            .map(|c| if c.is_ascii() { 0.55 } else { 1. })
            .sum();
        let width = (ems * size + 28.).min(1184.);
        let rect = [(1280. - width) / 2., y, width, size * 1.5];
        let [r, g, b] = f.fonts.text_color(FontTarget::Game).unwrap_or([255; 3]);
        let light_text = 299 * r as u32 + 587 * g as u32 + 114 * b as u32 >= 128000;
        let backing = if light_text { 0. } else { 1. };
        f.rect(rect, [backing, backing, backing, 0.68 * opacity]);
        f.styled_text(
            if top {
                "tv.subtitles.top"
            } else {
                "tv.subtitles.bottom"
            },
            value,
            rect,
            size,
            [r, g, b, (255. * opacity) as u8],
            TextStyle {
                centered: true,
                ..Default::default()
            },
        );
        f.text.last_mut().unwrap().font = FontTarget::Game;
    }
}
