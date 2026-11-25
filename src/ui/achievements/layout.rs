use super::*;
use crate::render::{ACHIEVEMENT_ICONS_TEXTURE, TITLE_WORDMARK_TEXTURE};
use crate::ui::{
    extras::{ROMAN, SERIF, cover, label, smooth},
    settings_design::{color, rounded_all_corners},
};

const INK: [u8; 3] = [40, 75, 64];
const MUTED: [u8; 3] = [99, 118, 107];
const PAPER: [u8; 3] = [248, 251, 246];
const RULE: [u8; 3] = [216, 226, 215];
const LEAF: [u8; 3] = [70, 115, 91];
const LIGHT: [u8; 3] = [245, 246, 195];
const DIARY: Rect = [35., 99., 234., 558.];
pub(super) const LIST: Rect = [290., 242., 566., 384.];
const ROW: f32 = 64.;
const NOTICE_WIDTH: f32 = 100.;
const NOTICE_HEIGHT: f32 = 40.;
const NOTICE_DISTANCE: f32 = 244.;
const DETAIL: Rect = [876., 99., 368., 558.];
const ICONS: [&str; 15] = [
    "light", "flower", "star", "music", "ribbon", "leaf", "cup", "cat", "home", "book", "bread",
    "comet", "lock", "check", "eye",
];

pub(in crate::ui) fn icon(f: &mut Frame, name: &str, rect: Rect, tint: [f32; 4]) {
    let index = ICONS
        .iter()
        .position(|&icon| icon == name)
        .expect("reviewed icon");
    f.image(rect, ACHIEVEMENT_ICONS_TEXTURE, tint[3]);
    let quad = f.quads.last_mut().unwrap();
    quad.uv = [(index % 4) as f32 / 4., (index / 4) as f32 / 4., 0.25, 0.25];
    quad.tint = tint;
    quad.bottom_tint = tint;
}

fn text(f: &mut Frame, id: &str, value: &str, rect: Rect, size: f32, rgb: [u8; 3]) {
    f.text(id, value, rect, size, [rgb[0], rgb[1], rgb[2], 255]);
}

fn title(f: &mut Frame, id: &str, value: &str, rect: Rect, size: f32, rgb: [u8; 3]) {
    label(f, id, value, rect, size, SERIF, rgb, 1.);
}

fn rule(f: &mut Frame, x: f32, y: f32, width: f32) {
    f.rect([x, y, width, 1.], color(RULE, 1.));
}

fn meter(f: &mut Frame, rect: Rect, count: usize, total: usize, track: [u8; 3], fill: [u8; 3]) {
    f.rect(rect, color(track, 1.));
    let [x, y, w, h] = rect;
    f.rect(
        [x, y, w * count.min(total) as f32 / total as f32, h],
        color(fill, 1.),
    );
}

fn disc(f: &mut Frame, cx: f32, cy: f32, radius: f32, tint: [f32; 4], border: f32) {
    rounded_all_corners(
        f,
        [cx - radius, cy - radius, radius * 2., radius * 2.],
        tint,
        radius,
        border,
    );
}

fn visible_title<'a>(state: &State, item: &'a Definition) -> &'a str {
    if state.secret(item) {
        "尚未揭晓的故事"
    } else {
        &item.title
    }
}

fn progress_value(state: &State, item: &Definition, light: usize) -> usize {
    if item.id == COMPLETION {
        state.count() - usize::from(state.is_unlocked(COMPLETION))
    } else if state.is_unlocked(item.id) {
        light.max(item.target.unwrap_or(0))
    } else {
        light
    }
}

fn status_icon(f: &mut Frame, unlocked: bool, rect: Rect) {
    let alpha = if unlocked { 1. } else { 0.69 };
    icon(
        f,
        if unlocked { "check" } else { "lock" },
        rect,
        color([109, 131, 99], alpha),
    );
}

fn image(f: &mut Frame, item: &Definition, rect: Rect) {
    if let Some(resource) = &item.image {
        cover(f, resource, rect, item.anchor.unwrap_or(0.5), 1.);
    }
}

fn journey(f: &mut Frame, state: &State) {
    let count = state.count();
    cover(f, "grove", DIARY, 0.48, 1.);
    f.vertical_gradient(DIARY, color([25, 62, 50], 0.76), color([32, 66, 55], 1.));
    text(
        f,
        "ach.journey.label",
        "光的足迹",
        [60., 126., 185., 25.],
        15.,
        [209, 222, 195],
    );
    title(
        f,
        "ach.journey.title",
        "把相遇\n留在这里。",
        [59., 166., 190., 109.],
        33.,
        [239, 244, 223],
    );

    for (index, item) in CATALOG.iter().enumerate() {
        let x = 51. + (13 + index * 37 % 77) as f32 * 2.07;
        let y = 277. + (10 + index * 29 % 78) as f32 * 1.90;
        if state.is_unlocked(item.id) {
            let radius = if index % 4 == 3 { 5.5 } else { 4.0 };
            disc(f, x, y, radius * 2.5, color(LIGHT, 0.09), 0.);
            disc(f, x, y, radius * 1.55, color(LIGHT, 0.24), 0.);
            disc(f, x, y, radius, color(LIGHT, 1.), 0.);
        } else {
            disc(f, x, y, 4.2, color([179, 203, 161], 0.33), 1.);
        }
    }

    text(
        f,
        "ach.total",
        "成就收集",
        [60., 472., 102., 29.],
        15.,
        [203, 217, 194],
    );
    label(
        f,
        "ach.total.number",
        &format!("{count} / {}", CATALOG.len()),
        [160., 458., 101., 49.],
        31.,
        ROMAN,
        [245, 246, 230],
        1.,
    );
    meter(
        f,
        [60., 509., 184., 3.],
        count,
        CATALOG.len(),
        [73, 103, 82],
        [214, 223, 172],
    );
    let copy = if count == 0 {
        "从第一场相遇，开始收集故事。"
    } else if count == CATALOG.len() {
        "所有相遇，都已成为珍贵的回忆。"
    } else {
        "还有一些故事，等着与你相遇。"
    };
    text(
        f,
        "ach.total.note",
        copy,
        [60., 525., 184., 55.],
        14.,
        [203, 217, 194],
    );
    f.rect([60., 589., 184., 1.], color([128, 157, 126], 0.53));
    icon(
        f,
        "light",
        [61., 606., 25., 25.],
        color([192, 210, 161], 1.),
    );
    text(
        f,
        "ach.journey.foot",
        "每一个完成的故事\n都会留下自己的光。",
        [96., 601., 150., 51.],
        14.,
        [203, 217, 194],
    );
}

fn control(
    f: &mut Frame,
    buttons: &mut Vec<Button>,
    pointer: (f32, f32),
    id: &str,
    caption: &str,
    rect: Rect,
    active: bool,
    action: Action,
) {
    if active || contains(rect, pointer) {
        rounded_all_corners(
            f,
            rect,
            color(
                if active {
                    [227, 235, 221]
                } else {
                    [237, 242, 232]
                },
                1.,
            ),
            3.,
            0.,
        );
    }
    text(
        f,
        id,
        caption,
        [rect[0] + 8., rect[1] + 4., rect[2] - 12., rect[3] - 4.],
        15.,
        INK,
    );
    buttons.push(Button { rect, action });
}

fn list(
    f: &mut Frame,
    buttons: &mut Vec<Button>,
    state: &State,
    light: usize,
    pointer: (f32, f32),
) {
    title(
        f,
        "ach.list.title",
        "故事中的纪念",
        [290., 119., 308., 36.],
        23.,
        INK,
    );
    let total = state.category_items().count();
    let unlocked = state
        .category_items()
        .filter(|item| state.is_unlocked(item.id))
        .count();
    text(
        f,
        "ach.list.count",
        &format!("{unlocked} / {total} 已解锁"),
        [737., 126., 125., 25.],
        15.,
        MUTED,
    );
    rule(f, 290., 192., 566.);
    let mut x = 290.;
    for (index, ((category, name), width)) in CATEGORIES
        .into_iter()
        .zip([67., 83., 111., 67., 114.])
        .enumerate()
    {
        let selected = state.browser.category == category;
        let target = [x, 155., width, 37.];
        if selected || contains(target, pointer) {
            f.rect(
                [x, 189., width - 12., 3.],
                color(LEAF, if selected { 1. } else { 0.42 }),
            );
        }
        text(
            f,
            &format!("ach.category.{index}"),
            name,
            [x + 5., 163., width - 3., 27.],
            16.,
            if selected { INK } else { MUTED },
        );
        buttons.push(Button {
            rect: target,
            action: Action::Achievement(Control::Category(category)),
        });
        x += width;
    }
    for (index, (filter, label)) in [
        (Filter::All, "全部"),
        (Filter::Unlocked, "已解锁"),
        (Filter::Locked, "未解锁"),
    ]
    .into_iter()
    .enumerate()
    {
        control(
            f,
            buttons,
            pointer,
            &format!("ach.filter.{index}"),
            label,
            [290. + index as f32 * 76., 201., 72., 34.],
            state.browser.filter == filter,
            Action::Achievement(Control::Filter(filter)),
        );
    }
    control(
        f,
        buttons,
        pointer,
        "ach.sort",
        if state.browser.recent {
            "最近解锁  ﹀"
        } else {
            "故事顺序  ﹀"
        },
        [723., 201., 133., 34.],
        state.browser.recent,
        Action::Achievement(Control::Sort),
    );
    let rows = state.visible();
    if rows.is_empty() {
        icon(f, "light", [552., 351., 40., 40.], color(MUTED, 1.));
        title(
            f,
            "ach.empty",
            "这里还没有留下足迹",
            [472., 412., 255., 35.],
            20.,
            MUTED,
        );
        control(
            f,
            buttons,
            pointer,
            "ach.clear_filters",
            "查看全部成就",
            [507., 462., 138., 35.],
            false,
            Action::Achievement(Control::ClearFilters),
        );
    }
    for (index, item) in rows
        .iter()
        .skip(state.browser.top)
        .take(VISIBLE_ROWS)
        .enumerate()
    {
        let y = LIST[1] + index as f32 * ROW;
        let rect = [LIST[0], y, LIST[2] - 12., ROW];
        let unlocked = state.is_unlocked(item.id);
        let secret = state.secret(item);
        let selected = state.browser.selected == Some(item.id);
        if selected || contains(rect, pointer) {
            f.rect(
                rect,
                color(
                    if selected {
                        [232, 239, 226]
                    } else {
                        [237, 243, 232]
                    },
                    1.,
                ),
            );
        }
        if selected {
            f.rect([LIST[0], y + 7., 3., ROW - 14.], color([110, 140, 99], 1.));
        }
        rule(f, LIST[0], y + ROW - 1., LIST[2] - 12.);
        if unlocked && item.image.is_some() {
            f.rect([302., y + 8., 50., 48.], color([157, 175, 139], 1.));
            image(f, item, [303., y + 9., 48., 46.]);
        } else {
            disc(f, 327., y + 32., 24., color([233, 238, 227], 1.), 0.);
            disc(f, 327., y + 32., 24., color([202, 215, 198], 1.), 1.);
            if secret {
                label(
                    f,
                    &format!("ach.unknown.{}", item.id),
                    "?",
                    [319., y + 14., 24., 39.],
                    27.,
                    ROMAN,
                    MUTED,
                    1.,
                );
            } else {
                icon(
                    f,
                    &item.icon,
                    [314., y + 19., 26., 26.],
                    color([107, 129, 103], 1.),
                );
            }
        }
        title(
            f,
            &format!("ach.row.{}", item.id),
            visible_title(state, item),
            [368., y + 7., 403., 29.],
            18.,
            if unlocked { INK } else { [83, 102, 84] },
        );
        let caption = if secret {
            "隐藏成就".into()
        } else if let Some(target) = item.target.filter(|_| !unlocked) {
            format!(
                "{}　{} / {target}",
                item.person,
                progress_value(state, item, light).min(target)
            )
        } else {
            item.person.clone()
        };
        text(
            f,
            &format!("ach.row.{}.caption", item.id),
            &caption,
            [369., y + 35., 396., 24.],
            14.,
            MUTED,
        );
        status_icon(f, unlocked, [808., y + 22., 20., 20.]);
        buttons.push(Button {
            rect,
            action: Action::Achievement(Control::Pick(item.id)),
        });
    }
    if rows.len() > VISIBLE_ROWS {
        let track = LIST[3] - 8.;
        let height = track * VISIBLE_ROWS as f32 / rows.len() as f32;
        let top = (track - height) * state.browser.top as f32 / (rows.len() - VISIBLE_ROWS) as f32;
        f.rect([851., LIST[1] + 4., 3., track], color([231, 239, 230], 1.));
        rounded_all_corners(
            f,
            [851., LIST[1] + 4. + top, 3., height],
            color([188, 205, 185], 1.),
            1.5,
            0.,
        );
    }
    rule(f, 290., 630., 566.);
    icon(f, "lock", [292., 635., 16., 16.], color(MUTED, 1.));
    text(
        f,
        "ach.list.foot",
        "隐藏成就会在解锁后展现完整内容。",
        [315., 634., 532., 23.],
        13.,
        MUTED,
    );
}

fn details(
    f: &mut Frame,
    buttons: &mut Vec<Button>,
    state: &State,
    light: usize,
    pointer: (f32, f32),
) {
    f.vertical_gradient(
        DETAIL,
        color([242, 246, 237], 1.),
        color([248, 250, 243], 1.),
    );
    f.rect([DETAIL[0], DETAIL[1], 1., DETAIL[3]], color(RULE, 1.));
    let Some(item) = state.selected() else { return };
    let unlocked = state.is_unlocked(item.id);
    let secret = state.secret(item);
    let print = [907., 125., 306., 197.];
    let inside = [914., 132., 292., 183.];
    f.rect([909., 128., 307., 197.], color([49, 67, 44], 0.10));
    f.rect(print, [1.; 4]);
    if unlocked && item.image.is_some() {
        image(f, item, inside);
        if contains(print, pointer) {
            f.rect([914., 281., 292., 34.], color([35, 73, 59], 0.86));
            text(
                f,
                "ach.memory.open",
                "查看纪念画面",
                [1011., 287., 160., 23.],
                15.,
                [248, 251, 243],
            );
        }
        buttons.push(Button {
            rect: print,
            action: Action::Achievement(Control::Memory),
        });
    } else {
        cover(f, "grove", inside, 0.5, 1.);
        f.vertical_gradient(inside, color([53, 84, 66], 0.50), color([56, 81, 59], 0.73));
        icon(
            f,
            if unlocked { &item.icon } else { "lock" },
            [1041., 183., 36., 36.],
            color(PAPER, 0.96),
        );
        title(
            f,
            "ach.memory.locked",
            if unlocked {
                "已经收藏的故事"
            } else {
                "故事尚未揭晓"
            },
            [1002., 231., 143., 28.],
            16.,
            PAPER,
        );
    }
    let category = CATEGORIES
        .iter()
        .find(|(category, _)| *category == Some(item.category))
        .unwrap()
        .1;
    text(
        f,
        "ach.detail.category",
        category,
        [906., 337., 184., 24.],
        15.,
        MUTED,
    );
    status_icon(f, unlocked, [1137., 336., 18., 18.]);
    text(
        f,
        "ach.detail.status",
        if unlocked { "已解锁" } else { "未解锁" },
        [1160., 337., 77., 24.],
        15.,
        LEAF,
    );
    icon(
        f,
        if secret { "lock" } else { &item.icon },
        [905., 374., 26., 26.],
        color([139, 132, 92], 1.),
    );
    title(
        f,
        "ach.detail.title",
        visible_title(state, item),
        [938., 366., 288., 42.],
        27.,
        INK,
    );
    let description = if secret {
        "这个故事还没有揭晓。\n继续游玩，等待一次意外的相遇。"
    } else if unlocked {
        &item.description
    } else {
        "这一段故事，正等待你亲自走过。"
    };
    title(
        f,
        "ach.detail.description",
        description,
        [906., 413., 307., 57.],
        16.,
        [96, 115, 89],
    );
    rule(f, 906., 479., 308.);
    text(
        f,
        "ach.detail.rule",
        "解锁条件",
        [906., 490., 308., 25.],
        14.,
        MUTED,
    );
    text(
        f,
        "ach.detail.condition",
        if secret {
            item.hint.as_deref().unwrap()
        } else {
            &item.condition
        },
        [906., 516., 309., 49.],
        16.,
        INK,
    );
    if secret {
        control(
            f,
            buttons,
            pointer,
            "ach.reveal",
            "查看隐藏条件",
            [926., 554., 126., 33.],
            false,
            Action::Achievement(Control::Reveal),
        );
        icon(f, "eye", [907., 562., 20., 20.], color(LEAF, 1.));
        text(
            f,
            "ach.spoiler",
            "含剧情提示",
            [1135., 562., 84., 26.],
            13.,
            [132, 119, 80],
        );
    } else if let Some(target) = item.target {
        let value = progress_value(state, item, light).min(target);
        text(
            f,
            "ach.detail.progress",
            if item.id == COMPLETION {
                "其他成就已解锁"
            } else {
                "已收集光玉"
            },
            [906., 553., 225., 25.],
            14.,
            MUTED,
        );
        text(
            f,
            "ach.detail.progress.number",
            &format!("{value} / {target}"),
            [1159., 553., 65., 26.],
            14.,
            INK,
        );
        meter(
            f,
            [907., 581., 307., 4.],
            value,
            target,
            [222, 230, 213],
            [141, 164, 125],
        );
    }
    let date = match state.records.unlocked.get(&item.id) {
        Some(Some(date)) => chrono::DateTime::from_timestamp_millis(*date)
            .map(|date| {
                format!(
                    "解锁于 {}",
                    date.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M")
                )
            })
            .unwrap_or_else(|| "已解锁".into()),
        Some(None) => "已从旧进度补记".into(),
        None => "达成条件后自动解锁".into(),
    };
    text(
        f,
        "ach.detail.date",
        &date,
        [906., 594., 307., 25.],
        13.,
        MUTED,
    );
    rule(f, 906., 625., 308.);
    disc(f, 975., 642., 3., color([156, 174, 118], 1.), 0.);
    title(
        f,
        "ach.detail.foot",
        "属于你与这座小镇的记忆",
        [986., 632., 227., 28.],
        14.,
        MUTED,
    );
}

impl Ui {
    pub(in crate::ui) fn draw_achievements(&mut self, f: &mut Frame) {
        let state = &self.achievements;
        let light = self
            .story_progress
            .flags
            .get("@光")
            .copied()
            .unwrap_or(0)
            .max(0) as usize;
        cover(f, "grove", [0., 0., 1280., 720.], 0.48, 1.);
        f.rect([0., 0., 1280., 720.], color([231, 238, 231], 0.93));
        f.rect([36., 26., 1212., 674.], color([32, 69, 52], 0.12));
        rounded_all_corners(f, [34., 23., 1212., 674.], color(PAPER, 1.), 5., 0.);
        rounded_all_corners(
            f,
            [34., 23., 1212., 674.],
            color([203, 217, 206], 1.),
            5.,
            1.,
        );
        title(f, "ach.title", "本地成就", [63., 39., 180., 51.], 35., INK);
        label(
            f,
            "ach.title.english",
            "Achievements",
            [233., 54., 211., 33.],
            24.,
            ROMAN,
            MUTED,
            1.,
        );
        f.image([566., 43., 148., 34.], TITLE_WORDMARK_TEXTURE, 0.58);
        control(
            f,
            &mut self.buttons,
            self.cursor,
            "ach.back",
            if self.navigation.last() == Some(&View::Extras) {
                "返回特别收录"
            } else {
                "返回剧情"
            },
            [1070., 44., 143., 36.],
            false,
            Action::Back,
        );
        rule(f, 35., 98., 1210.);
        journey(f, state);
        list(f, &mut self.buttons, state, light, self.cursor);
        details(f, &mut self.buttons, state, light, self.cursor);
        rule(f, 35., 657., 1210.);
        text(
            f,
            "ach.footer",
            "成就记录保存在本地",
            [61., 667., 280., 22.],
            13.,
            MUTED,
        );
        text(
            f,
            "ach.keyboard",
            "↑ ↓  选择成就     Esc  返回",
            [1011., 667., 215., 22.],
            13.,
            MUTED,
        );

        if state.browser.memory
            && let Some(item) = state.selected()
        {
            self.buttons.clear();
            f.begin_overlay();
            f.rect([0., 0., 1280., 720.], color([16, 44, 37], 0.95));
            image(f, item, [160., 75., 960., 540.]);
            title(
                f,
                "ach.memory.caption",
                &item.title,
                [160., 638., 900., 46.],
                21.,
                PAPER,
            );
            control(
                f,
                &mut self.buttons,
                self.cursor,
                "ach.memory.close",
                "关闭画面",
                [1075., 38., 125., 35.],
                true,
                Action::Back,
            );
        }
    }

    pub(in crate::ui) fn draw_achievement_notice(&self, f: &mut Frame) {
        let Some(item) = self.achievements.visible_notice() else {
            return;
        };
        let ms = self.achievements.notice_ms;
        let (x, alpha) = if self.settings.no_window_animation {
            (0., 1.)
        } else {
            let enter = smooth(ms as f32 / NOTICE_ENTER_MS as f32);
            let exit_ms = ms.saturating_sub(NOTICE_ENTER_MS + NOTICE_HOLD_MS);
            let exit = smooth(exit_ms as f32 / NOTICE_EXIT_MS as f32);
            (-NOTICE_DISTANCE * (1. - enter + exit), enter * (1. - exit))
        };
        let y = crate::render::H - NOTICE_HEIGHT;
        let rect = [x, y, NOTICE_WIDTH, NOTICE_HEIGHT];
        f.begin_overlay();
        rounded_all_corners(f, rect, [1., 1., 1., alpha], 4., 0.);
        rounded_all_corners(f, rect, color(RULE, alpha), 4., 1.);
        icon(
            f,
            &item.icon,
            [x + 7., y + 13., 14., 14.],
            color(LEAF, alpha),
        );

        let text_x = x + 26.;
        let text_width = NOTICE_WIDTH - 32.;
        let character_count = item.title.chars().count();
        let wrap = !item.title.is_ascii() && character_count > 6;
        let caption_top = if wrap { 1. } else { 5. };
        label(
            f,
            "achievement.notice.caption",
            "解锁新成就",
            [text_x, y + caption_top, text_width, 14.],
            9.,
            crate::fonts::DEFAULT_FAMILY,
            MUTED,
            alpha,
        );

        let wrapped;
        let (title, title_top, title_size, title_height) = if wrap {
            let split = item.title.char_indices().nth(6).unwrap().0;
            let (first, rest) = item.title.split_at(split);
            wrapped = format!("{first}\n{rest}");
            (wrapped.as_str(), 13., 9., 27.)
        } else {
            let size = if !item.title.is_ascii() && character_count == 6 {
                11.
            } else {
                12.
            };
            (item.title.as_str(), 17., size, 20.)
        };
        label(
            f,
            "achievement.notice.title",
            title,
            [text_x, y + title_top, text_width, title_height],
            title_size,
            SERIF,
            INK,
            alpha,
        );
    }
}
