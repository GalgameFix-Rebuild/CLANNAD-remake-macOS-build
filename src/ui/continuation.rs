use super::settings_design::{color, line, rounded_all_corners};
use super::*;
use chrono::{Datelike, NaiveDate};
use glyphon::Weight;
use serde::Deserialize;
use std::sync::LazyLock;
use winit::keyboard::{Key, NamedKey};

pub(super) const REVIEW_GROUP_LABELS: [&str; 38] = [
    "4月14日",
    "4月15日",
    "4月16日",
    "4月17日",
    "4月18日",
    "早期分支",
    "立绘检查",
    "4月19日",
    "4月20日",
    "4月21日",
    "4月22日",
    "4月23日",
    "4月24日",
    "4月25日",
    "4月26日",
    "4月27日",
    "4月28日",
    "4月29日",
    "4月30日",
    "5月1日",
    "5月2日",
    "5月3日",
    "5月4日",
    "5月5日",
    "5月6日",
    "5月7日",
    "5月8日",
    "5月9日",
    "5月10日",
    "5月11日",
    "5月12日",
    "5月13日",
    "5月14日",
    "5月15日",
    "5月16日",
    "5月17日",
    "5月18日",
    "After Story",
];

pub(super) fn review_day(group: usize) -> Option<i32> {
    match group {
        0..=4 => Some(14 + group as i32),
        7..=36 => Some(12 + group as i32),
        _ => None,
    }
}

#[derive(Deserialize)]
struct Checkpoint {
    group: usize,
    label: String,
    detail: String,
    node_id: String,
    #[serde(default)]
    calendar: Option<String>,
}
static CHECKPOINTS: LazyLock<Vec<Checkpoint>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/story/checkpoints.json"))
        .expect("chapter checkpoints")
});

const PAGE_SIZE: usize = 6;
const AFTER_STORY: usize = 37;
const CHAPTER_ROWS: usize = 7;
const SHEET: Rect = [50., 38., 1180., 644.];
const LEAF: [u8; 3] = [46, 108, 83];
const DARK: [u8; 4] = [35, 63, 53, 255];
const QUIET: [u8; 4] = [82, 104, 93, 255];
const GREEN: [u8; 4] = [30, 98, 72, 255];
const DISABLED: [u8; 4] = [136, 152, 143, 215];

struct ReviewMonth {
    first: NaiveDate,
    groups: [Option<usize>; 31],
}

static GROUPS: LazyLock<Vec<Vec<&Checkpoint>>> = LazyLock::new(|| {
    let mut groups = vec![vec![]; REVIEW_GROUP_LABELS.len()];
    for entry in CHECKPOINTS.iter() {
        groups[entry.group].push(entry);
    }
    groups
});

struct ReviewChapter {
    title: &'static str,
    entries: Vec<&'static Checkpoint>,
}

// Date transitions introduce the following chapter, rather than a separate group.
static AFTER_CHAPTERS: LazyLock<Vec<ReviewChapter>> = LazyLock::new(|| {
    let mut chapters: Vec<ReviewChapter> = Vec::new();
    let mut dates = Vec::new();
    for &entry in &GROUPS[AFTER_STORY] {
        if entry.calendar.is_some() {
            dates.push(entry);
            continue;
        }
        let title = entry
            .detail
            .strip_prefix("After Story · ")
            .unwrap_or(&entry.detail);
        let index = chapters
            .iter()
            .position(|c| c.title == title)
            .unwrap_or_else(|| {
                chapters.push(ReviewChapter {
                    title,
                    entries: Vec::new(),
                });
                chapters.len() - 1
            });
        chapters[index].entries.append(&mut dates);
        chapters[index].entries.push(entry);
    }
    if let Some(chapter) = chapters.last_mut() {
        chapter.entries.append(&mut dates);
    }
    chapters
});

pub(super) struct Browser {
    chapter: Option<usize>,
    offset: usize,
    query: String,
    preedit: String,
    focused: bool,
    matches: Vec<&'static Checkpoint>,
    chapters: Vec<usize>,
}

impl Default for Browser {
    fn default() -> Self {
        Self {
            chapter: Some(0),
            offset: 0,
            query: String::new(),
            preedit: String::new(),
            focused: false,
            matches: Vec::new(),
            chapters: Vec::new(),
        }
    }
}

static MONTHS: LazyLock<Vec<ReviewMonth>> = LazyLock::new(|| {
    let mut months = std::collections::BTreeMap::new();
    for group in 0..REVIEW_GROUP_LABELS.len() {
        let Some(day) = review_day(group) else {
            continue;
        };
        if GROUPS[group].is_empty() {
            continue;
        }
        let (month, day) = if day <= 30 { (4, day) } else { (5, day - 30) };
        let date = NaiveDate::from_ymd_opt(2003, month, day as u32).expect("story chapter date");
        let first = date.with_day(1).unwrap();
        months.entry(first).or_insert([None; 31])[date.day0() as usize] = Some(group);
    }
    months
        .into_iter()
        .map(|(first, groups)| ReviewMonth { first, groups })
        .collect()
});

fn heading(
    f: &mut Frame,
    id: impl Into<String>,
    value: impl Into<String>,
    rect: Rect,
    size: f32,
    ink: [u8; 4],
) {
    f.styled_text(
        id,
        value,
        rect,
        size,
        ink,
        TextStyle {
            weight: Weight::SEMIBOLD,
            ..Default::default()
        },
    );
}

fn centered(
    f: &mut Frame,
    id: impl Into<String>,
    value: impl Into<String>,
    rect: Rect,
    size: f32,
    ink: [u8; 4],
) {
    let [x, y, w, h] = rect;
    f.styled_text(
        id,
        value,
        [x, y + (h - size * 1.5) / 2., w, size * 1.5 + 1.],
        size,
        ink,
        TextStyle {
            centered: true,
            ..Default::default()
        },
    );
}

impl Ui {
    /// Inspection entries must not replace the player's normal continue slot.
    pub fn autosave(&mut self) {
        self.record_read();
        self.flush_read_progress();
        if !self.review_mode
            && self.director.state.message.is_some()
            && self.director.gate != clannad_remake::direction::Gate::Ready
            && let Err(error) = self.write_slot(0)
        {
            self.notify(format!("保存失败：{error}"));
        }
    }

    pub(super) fn select_review_group(&mut self, group: usize) {
        if GROUPS.get(group).is_none_or(Vec::is_empty) {
            return;
        }
        self.review_group = group;
        self.review_page = 0;
        self.review_browser.focused = false;
        self.review_browser.preedit.clear();
        if group == AFTER_STORY {
            self.filter_review();
        }
        if let Some(month) = MONTHS.iter().position(|m| m.groups.contains(&Some(group))) {
            self.review_month = month;
        }
    }

    pub(super) fn review_page_count(&self) -> usize {
        self.review_entries().len().div_ceil(PAGE_SIZE).max(1)
    }

    fn review_entries(&self) -> &[&'static Checkpoint] {
        if self.review_group == AFTER_STORY {
            &self.review_browser.matches
        } else {
            &GROUPS[self.review_group]
        }
    }

    fn filter_review(&mut self) {
        let query = self.review_browser.query.trim().to_lowercase();
        let mut chapters = Vec::new();
        let mut matches = Vec::new();
        for (index, chapter) in AFTER_CHAPTERS.iter().enumerate() {
            let chapter_matches = chapter.title.to_lowercase().contains(&query);
            let entries: Vec<_> = chapter
                .entries
                .iter()
                .copied()
                .filter(|entry| {
                    chapter_matches
                        || [&entry.label, &entry.node_id]
                            .iter()
                            .any(|s| s.to_lowercase().contains(&query))
                        || self.engine.node_by_id(&entry.node_id).is_some_and(|node| {
                            node.background.to_lowercase().contains(&query)
                                || node
                                    .portraits
                                    .iter()
                                    .any(|s| s.to_lowercase().contains(&query))
                        })
                })
                .collect();
            if !entries.is_empty() {
                chapters.push(index);
                if self
                    .review_browser
                    .chapter
                    .is_none_or(|selected| selected == index)
                {
                    matches.extend(entries);
                }
            }
        }
        self.review_browser.chapters = chapters;
        self.review_browser.matches = matches;
        self.review_page = 0;
        self.review_browser.offset = self.review_browser.offset.min(
            self.review_browser.chapters.len().saturating_sub(1) / CHAPTER_ROWS * CHAPTER_ROWS,
        );
    }

    pub(super) fn select_review_chapter(&mut self, chapter: Option<usize>) {
        if chapter.is_some_and(|index| index >= AFTER_CHAPTERS.len()) {
            return;
        }
        self.review_browser.chapter = chapter;
        self.filter_review();
        if let Some(position) = self
            .review_browser
            .chapters
            .iter()
            .position(|&c| Some(c) == chapter)
        {
            self.review_browser.offset = position / CHAPTER_ROWS * CHAPTER_ROWS;
        }
    }

    pub(super) fn scroll_review_chapters(&mut self, delta: i32) {
        let page = self.review_browser.offset / CHAPTER_ROWS;
        let last = self.review_browser.chapters.len().saturating_sub(1) / CHAPTER_ROWS;
        self.review_browser.offset =
            (page as i32 + delta).clamp(0, last as i32) as usize * CHAPTER_ROWS;
    }

    fn adjacent_review_chapter(&self, delta: i32) -> Option<usize> {
        let current = self.review_browser.chapter?;
        let position = self
            .review_browser
            .chapters
            .iter()
            .position(|&index| index == current)?;
        let next = position as i32 + delta;
        (next >= 0)
            .then(|| self.review_browser.chapters.get(next as usize).copied())
            .flatten()
    }

    fn review_query_changed(&mut self) {
        self.review_browser.chapter = None;
        self.review_browser.offset = 0;
        self.review_browser.preedit.clear();
        self.filter_review();
    }

    pub(super) fn clear_review_query(&mut self) {
        self.review_browser.query.clear();
        self.review_query_changed();
    }

    fn review_search_active(&self) -> bool {
        self.view == View::Continue
            && self.review_group == AFTER_STORY
            && self.review_browser.focused
    }

    pub fn text_search_active(&self) -> bool {
        self.review_search_active() || self.font_search_active() || self.font_size_edit_active()
    }

    pub fn text_search_rect(&self) -> Option<Rect> {
        if self.font_size_edit_active() { return self.font_size_edit_rect(); }
        if self.review_search_active() {
            self.buttons
                .iter()
                .find(|b| matches!(b.action, Action::ReviewSearch))
                .map(|b| b.rect)
        } else {
            self.font_search_rect()
        }
    }

    pub(super) fn blur_review_search(&mut self) {
        self.review_browser.focused = false;
        self.review_browser.preedit.clear();
    }

    pub fn blur_text_search(&mut self) {
        self.finish_font_size_edit();
        self.blur_review_search();
        self.blur_font_search();
    }

    pub fn search_preedit(&mut self, text: String) {
        if self.review_search_active() {
            self.review_browser.preedit = text;
        } else {
            self.font_search_preedit(text);
        }
    }

    pub fn type_search_query(&mut self, text: &str) {
        if self.font_size_edit_active() { self.type_font_size(text); return; }
        if self.review_search_active() {
            self.review_browser
                .query
                .extend(text.chars().filter(|c| !c.is_control()));
            self.review_query_changed();
        } else {
            self.type_font_query(text);
        }
    }

    pub(super) fn focus_review_search(&mut self) {
        self.review_browser.focused = true;
    }

    pub(super) fn review_key(&mut self, key: &Key) -> Option<Signal> {
        if self.review_search_active() {
            match key {
                Key::Named(NamedKey::Escape | NamedKey::Enter | NamedKey::Tab) => {
                    self.blur_text_search()
                }
                Key::Named(NamedKey::Backspace) if self.review_browser.preedit.is_empty() => {
                    self.review_browser.query.pop();
                    self.review_query_changed();
                }
                Key::Character(text) if self.review_browser.preedit.is_empty() => {
                    self.type_search_query(text)
                }
                Key::Named(NamedKey::Space) => self.type_search_query(" "),
                _ => {}
            }
            return Some(Signal::None);
        }
        let action = match key {
            Key::Named(NamedKey::PageUp | NamedKey::ArrowLeft) => Action::ReviewPage(-1),
            Key::Named(NamedKey::PageDown | NamedKey::ArrowRight) => Action::ReviewPage(1),
            Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown)
                if self.review_group == AFTER_STORY =>
            {
                let delta = if matches!(key, Key::Named(NamedKey::ArrowUp)) {
                    -1
                } else {
                    1
                };
                Action::ReviewChapter(Some(self.adjacent_review_chapter(delta)?))
            }
            Key::Named(NamedKey::Tab) if self.review_group == AFTER_STORY => Action::ReviewSearch,
            _ => return None,
        };
        Some(self.perform(action))
    }

    pub(super) fn review_wheel(&mut self, y: f32) -> Signal {
        let delta = if y > 0. { -1 } else { 1 };
        if self.review_group == AFTER_STORY
            && contains(
                [77., 163., 250., 491.],
                self.menu.local_point(false, self.cursor),
            )
        {
            self.perform(Action::ReviewChapterPage(delta))
        } else {
            self.perform(Action::ReviewPage(delta))
        }
    }

    fn review_control(
        &mut self,
        f: &mut Frame,
        id: &str,
        label: &str,
        rect: Rect,
        action: Option<Action>,
    ) {
        let hover = action.is_some() && contains(rect, self.menu.local_point(false, self.cursor));
        let ink = if action.is_none() {
            DISABLED
        } else if hover {
            GREEN
        } else {
            DARK
        };
        centered(f, id, label, rect, 17., ink);
        if hover {
            let [x, y, w, h] = rect;
            f.rect([x + w * 0.36, y + h - 3., w * 0.28, 2.], color(LEAF, 0.8));
        }
        if let Some(action) = action {
            self.buttons.push(Button { rect, action });
        }
    }

    fn review_group_button(&mut self, f: &mut Frame, group: usize, label: &str, rect: Rect) {
        let selected = group == self.review_group;
        let hover = contains(rect, self.menu.local_point(false, self.cursor));
        let [x, y, _, h] = rect;
        if selected || hover {
            rounded_all_corners(
                f,
                rect,
                color(LEAF, if selected { 0.32 } else { 0.08 }),
                5.,
                0.,
            );
        }
        if selected {
            f.rect([x, y + 5., 3., h - 10.], color(LEAF, 1.));
        }
        centered(
            f,
            format!("review_group{group}"),
            label,
            rect,
            17.,
            if selected { GREEN } else { DARK },
        );
        self.buttons.push(Button {
            rect,
            action: Action::ReviewGroup(group),
        });
    }

    fn draw_review_sidebar(&mut self, f: &mut Frame) {
        rounded_all_corners(
            f,
            [77., 163., 250., 491.],
            color([229, 239, 228], 0.90),
            10.,
            0.,
        );
        if self.review_group == AFTER_STORY {
            self.draw_after_sidebar(f);
            return;
        }
        f.text(
            "review_dates",
            "剧情日期",
            [94., 177., 205., 31.],
            17.,
            QUIET,
        );
        let month = &MONTHS[self.review_month];
        heading(
            f,
            "review_month",
            format!("{}月", month.first.month()),
            [94., 208., 125., 44.],
            28.,
            DARK,
        );
        for (x, direction, target) in [
            (233., -1., self.review_month.checked_sub(1)),
            (273., 1., Some(self.review_month + 1)),
        ] {
            let rect = [x, 212., 36., 36.];
            let group = target
                .and_then(|i| MONTHS.get(i))
                .and_then(|m| m.groups.iter().flatten().next());
            if let Some(&group) = group {
                if contains(rect, self.menu.local_point(false, self.cursor)) {
                    rounded_all_corners(f, rect, color(LEAF, 0.10), 6., 0.);
                }
                self.buttons.push(Button {
                    rect,
                    action: Action::ReviewGroup(group),
                });
            }
            let ink = color(LEAF, if group.is_some() { 1. } else { 0.27 });
            let tip = [x + 18. + 3. * direction, 230.];
            let tail_x = x + 18. - 3. * direction;
            line(f, [tail_x, 224.], tip, ink);
            line(f, tip, [tail_x, 236.], ink);
        }
        for (col, weekday) in ["一", "二", "三", "四", "五", "六", "日"]
            .into_iter()
            .enumerate()
        {
            centered(
                f,
                format!("review_weekday{col}"),
                weekday,
                [90. + 32. * col as f32, 259., 32., 26.],
                13.,
                QUIET,
            );
        }
        f.rect([93., 289., 218., 1.], color(LEAF, 0.20));
        let mut date = month.first;
        while date.month() == month.first.month() {
            let day = date.day0() as usize;
            let index = month.first.weekday().num_days_from_monday() as usize + day;
            let rect = [
                90. + 32. * (index % 7) as f32,
                299. + 33. * (index / 7) as f32,
                31.,
                31.,
            ];
            let label = date.day().to_string();
            if let Some(group) = month.groups[day] {
                self.review_group_button(f, group, &label, rect);
            } else {
                centered(
                    f,
                    format!("review_unavailable{day}"),
                    label,
                    rect,
                    16.,
                    DISABLED,
                );
            }
            date = date.succ_opt().unwrap();
        }
        f.rect([93., 512., 218., 1.], color(LEAF, 0.20));
        f.text(
            "review_special",
            "专项检查",
            [94., 525., 80., 32.],
            17.,
            QUIET,
        );
        if !GROUPS[37].is_empty() {
            self.review_group_button(f, 37, "After Story", [180., 522., 130., 30.]);
        }
        for (index, group) in [5, 6].into_iter().enumerate() {
            self.review_group_button(
                f,
                group,
                REVIEW_GROUP_LABELS[group],
                [93., 561. + 41. * index as f32, 218., 36.],
            );
        }
    }

    fn draw_after_sidebar(&mut self, f: &mut Frame) {
        heading(
            f,
            "review_chapters",
            "After Story · 章节目录",
            [94., 177., 218., 30.],
            17.,
            DARK,
        );
        let search = [93., 216., 218., 35.];
        rounded_all_corners(f, search, color([255, 255, 251], 0.95), 5., 0.);
        rounded_all_corners(
            f,
            search,
            color(
                LEAF,
                if self.review_browser.focused {
                    0.8
                } else {
                    0.25
                },
            ),
            5.,
            1.,
        );
        let value = format!(
            "{}{}{}",
            self.review_browser.query,
            self.review_browser.preedit,
            if self.review_browser.focused {
                "│"
            } else {
                ""
            }
        );
        let empty = value.is_empty();
        // Keep the insertion end visible when entering a long resource name.
        let mut value: String = value
            .chars()
            .rev()
            .take(18)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        while text::lines(&value, 179., 13.) > 1 {
            value.remove(0);
        }
        f.text(
            "review_query",
            if empty {
                "搜索章节 / 片段 / CG"
            } else {
                &value
            },
            [102., 224., 179., 24.],
            13.,
            if empty { QUIET } else { DARK },
        );
        self.buttons.push(Button {
            rect: search,
            action: Action::ReviewSearch,
        });
        if !self.review_browser.query.is_empty() {
            centered(f, "review_clear", "×", [283., 219., 25., 29.], 20., QUIET);
            self.buttons.push(Button {
                rect: [283., 219., 25., 29.],
                action: Action::ReviewClearSearch,
            });
        }
        let all = [93., 260., 218., 29.];
        if self.review_browser.chapter.is_none() {
            rounded_all_corners(f, all, color(LEAF, 0.14), 4., 0.);
        }
        centered(f, "review_all_chapters", "全部章节", all, 15., GREEN);
        self.buttons.push(Button {
            rect: all,
            action: Action::ReviewChapter(None),
        });
        let visible: Vec<_> = self
            .review_browser
            .chapters
            .iter()
            .copied()
            .skip(self.review_browser.offset)
            .take(CHAPTER_ROWS)
            .collect();
        for (row, index) in visible.into_iter().enumerate() {
            let rect = [93., 295. + row as f32 * 34., 218., 34.];
            let selected = self.review_browser.chapter == Some(index);
            let hover = contains(rect, self.menu.local_point(false, self.cursor));
            if selected || hover {
                rounded_all_corners(
                    f,
                    rect,
                    color(LEAF, if selected { 0.22 } else { 0.08 }),
                    4.,
                    0.,
                );
            }
            if selected {
                f.rect([93., rect[1] + 7., 3., 20.], color(LEAF, 1.));
            }
            let title = format!("{:02}  {}", index + 1, AFTER_CHAPTERS[index].title);
            let size = if title.chars().count() > 16 { 12. } else { 14. };
            f.text(
                format!("review_chapter{index}"),
                title,
                [103., rect[1] + 7., 204., 25.],
                size,
                if selected { GREEN } else { DARK },
            );
            self.buttons.push(Button {
                rect,
                action: Action::ReviewChapter(Some(index)),
            });
        }
        let page = self.review_browser.offset / CHAPTER_ROWS;
        let pages = self
            .review_browser
            .chapters
            .len()
            .div_ceil(CHAPTER_ROWS)
            .max(1);
        self.review_control(
            f,
            "review_chapters_prev",
            "‹",
            [93., 540., 42., 30.],
            (page > 0).then_some(Action::ReviewChapterPage(-1)),
        );
        centered(
            f,
            "review_chapters_page",
            format!("{} / {}", page + 1, pages),
            [135., 540., 134., 30.],
            13.,
            QUIET,
        );
        self.review_control(
            f,
            "review_chapters_next",
            "›",
            [269., 540., 42., 30.],
            (page + 1 < pages).then_some(Action::ReviewChapterPage(1)),
        );
        f.rect([93., 581., 218., 1.], color(LEAF, 0.20));
        self.review_control(
            f,
            "review_school",
            "‹ 学园篇日期",
            [93., 596., 218., 36.],
            Some(Action::ReviewGroup(0)),
        );
    }

    fn draw_review_card(&mut self, f: &mut Frame, slot: usize, entry: &Checkpoint) {
        let x = 352. + (slot % 2) as f32 * 429.;
        let y = 232. + (slot / 2) as f32 * 124.;
        let rect = [x, y, 414., 112.];
        let hover = contains(rect, self.menu.local_point(false, self.cursor));
        rounded_all_corners(
            f,
            rect,
            color(
                if hover {
                    [232, 243, 231]
                } else {
                    [254, 255, 250]
                },
                0.98,
            ),
            7.,
            0.,
        );
        rounded_all_corners(
            f,
            rect,
            color(LEAF, if hover { 0.46 } else { 0.16 }),
            7.,
            1.,
        );
        let picture = [x + 10., y + 13., 152., 86.];
        if let Some(id) = &entry.calendar {
            f.rect(picture, color([226, 237, 224], 1.));
            f.rect([picture[0], picture[1], picture[2], 3.], color(LEAF, 0.75));
            let stamp = id
                .strip_prefix('B')
                .map_or_else(|| format!("2003{id}"), |date| format!("2004{date}"));
            let date = NaiveDate::parse_from_str(&stamp, "%Y%m%d").expect("story calendar date");
            centered(
                f,
                format!("calendar_thumbnail{slot}"),
                format!("{} / {}", date.month(), date.day()),
                picture,
                25.,
                GREEN,
            );
        } else {
            let node = self
                .engine
                .node_by_id(&entry.node_id)
                .expect("checkpoint node");
            if node.background == "AKA" {
                f.rect(picture, [1., 0., 0., 1.]);
            } else if let Some(art) = clannad_remake::assets::art(&node.background) {
                f.image(picture, art.texture, 1.);
            } else {
                let scene = if node.background.is_empty() {
                    node.scene
                } else {
                    resource_scene(&node.background)
                };
                f.image(picture, crate::render::scene_texture(scene), 1.);
            }
            rounded_all_corners(f, picture, color(LEAF, 0.20), 1., 1.);
        }
        let width = 230.;
        let title_size = 20.;
        let title_height =
            (text::lines(&entry.label, width, title_size).min(2) as f32) * title_size * 1.5;
        let detail_size = 14.;
        let detail_height =
            (text::lines(&entry.detail, width, detail_size).min(2) as f32) * detail_size * 1.5;
        let text_y = y + (rect[3] - title_height - detail_height - 4.) / 2.;
        heading(
            f,
            format!("checkpoint{slot}"),
            &entry.label,
            [x + 174., text_y, width, title_height + 1.],
            title_size,
            if hover { GREEN } else { DARK },
        );
        f.text(
            format!("checkpoint_detail{slot}"),
            &entry.detail,
            [
                x + 174.,
                text_y + title_height + 4.,
                width,
                detail_height + 1.,
            ],
            detail_size,
            QUIET,
        );
        self.buttons.push(Button {
            rect,
            action: entry.calendar.as_ref().map_or_else(
                || Action::Jump(entry.node_id.clone()),
                |id| Action::Calendar(id.clone()),
            ),
        });
    }

    pub(super) fn draw_continuation(&mut self, f: &mut Frame) {
        self.menu_surface(f, SHEET);
        f.rect(SHEET, color([246, 249, 241], 0.91));
        f.quads.last_mut().unwrap().rounding = [30., 0.];

        self.review_control(
            f,
            "back",
            "‹ 返回",
            [78., 73., 78., 43.],
            Some(Action::Back),
        );
        f.rect([169., 68., 1., 61.], color(LEAF, 0.28));
        heading(
            f,
            "panel_heading",
            "继续游戏",
            [192., 56., 420., 57.],
            35.,
            DARK,
        );
        f.text(
            "review_note",
            "选择片段进行检查，正常游戏进度会保留。",
            [194., 112., 580., 26.],
            15.,
            QUIET,
        );
        self.review_control(
            f,
            "resume_last",
            "继续上次",
            [921., 74., 117., 40.],
            self.slot(0).exists().then_some(Action::Continue),
        );
        f.rect([1048., 83., 1., 22.], color(LEAF, 0.24));
        self.review_control(
            f,
            "browse_saves",
            "读取存档",
            [1060., 74., 129., 40.],
            Some(Action::Open(View::Load)),
        );
        f.rect([78., 149., 1117., 1.], color(LEAF, 0.24));

        self.draw_review_sidebar(f);
        let group = self.review_entries().to_vec();
        if self.review_group == AFTER_STORY {
            let (kicker, title) = self.review_browser.chapter.map_or_else(
                || {
                    (
                        "After Story".to_string(),
                        if self.review_browser.query.is_empty() {
                            "全部片段"
                        } else {
                            "搜索结果"
                        },
                    )
                },
                |index| {
                    (
                        format!(
                            "After Story · 第 {} / {} 章",
                            index + 1,
                            AFTER_CHAPTERS.len()
                        ),
                        AFTER_CHAPTERS[index].title,
                    )
                },
            );
            f.text(
                "review_selected_group",
                kicker,
                [352., 168., 610., 24.],
                14.,
                QUIET,
            );
            heading(
                f,
                "review_selected_chapter",
                title,
                [352., 191., 610., 40.],
                26.,
                DARK,
            );
        } else {
            heading(
                f,
                "review_selected_group",
                REVIEW_GROUP_LABELS[self.review_group],
                [352., 169., 520., 54.],
                31.,
                DARK,
            );
        }
        f.styled_text(
            "review_count",
            format!("{} 个片段", group.len()),
            [973., 184., 222., 32.],
            16.,
            QUIET,
            TextStyle {
                right_aligned: true,
                ..Default::default()
            },
        );
        for (slot, entry) in group
            .iter()
            .skip(self.review_page * PAGE_SIZE)
            .take(PAGE_SIZE)
            .enumerate()
        {
            self.draw_review_card(f, slot, entry);
        }
        if group.is_empty() {
            centered(
                f,
                "review_empty",
                "没有匹配的片段，请尝试章节名、片段标题或 CG 编号。",
                [352., 350., 843., 80.],
                18.,
                QUIET,
            );
        }
        f.rect([352., 610., 843., 1.], color(LEAF, 0.20));
        let pages = self.review_page_count();
        centered(
            f,
            "review_page",
            format!("{} / {}", self.review_page + 1, pages),
            [352., 616., 83., 40.],
            17.,
            QUIET,
        );
        if self.review_group == AFTER_STORY {
            let previous = self
                .adjacent_review_chapter(-1)
                .map(|i| Action::ReviewChapter(Some(i)));
            let next = self
                .adjacent_review_chapter(1)
                .map(|i| Action::ReviewChapter(Some(i)));
            self.review_control(
                f,
                "review_previous_chapter",
                "‹ 上一章",
                [666., 616., 102., 40.],
                previous,
            );
            self.review_control(
                f,
                "review_next_chapter",
                "下一章 ›",
                [780., 616., 102., 40.],
                next,
            );
        }
        self.review_control(
            f,
            "review_prev",
            "‹ 上一页",
            [978., 616., 102., 40.],
            (self.review_page > 0).then_some(Action::ReviewPage(-1)),
        );
        self.review_control(
            f,
            "review_next",
            "下一页 ›",
            [1090., 616., 105., 40.],
            (self.review_page + 1 < pages).then_some(Action::ReviewPage(1)),
        );
    }
}

#[cfg(test)]
fn assert_review_calendar(ui: &Ui, frame: &Frame) {
    let month = &MONTHS[ui.review_month];
    for entry in CHECKPOINTS
        .iter()
        .filter(|entry| entry.calendar.is_some() && entry.group <= 36)
    {
        let calendar = entry.calendar.as_ref().unwrap();
        let date = NaiveDate::parse_from_str(&format!("2003{calendar}"), "%Y%m%d").unwrap();
        let id = format!("review_group{}", entry.group);
        assert_eq!(
            frame.text.iter().any(|t| t.id == id),
            date.month() == month.first.month()
        );
    }
    for group in [5, 6, ui.review_group] {
        assert!(
            ui.buttons
                .iter()
                .any(|b| matches!(b.action, Action::ReviewGroup(g) if g == group))
        );
    }
    let heading = frame
        .text
        .iter()
        .find(|t| t.id == "review_selected_group")
        .unwrap();
    assert_eq!(heading.value, REVIEW_GROUP_LABELS[ui.review_group]);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ui(name: &str) -> (Ui, PathBuf) {
        let p =
            std::env::temp_dir().join(format!("clannad-continue-{name}-{}", std::process::id()));
        (Ui::new(p.clone()).unwrap(), p)
    }

    #[test]
    fn after_story_browser_catalog_keeps_every_checkpoint_and_date_transition() {
        let entries = &GROUPS[AFTER_STORY];
        let catalog: Vec<_> = AFTER_CHAPTERS
            .iter()
            .flat_map(|c| c.entries.iter().copied())
            .collect();
        assert_eq!(catalog.len(), entries.len());
        let unique: std::collections::HashSet<_> =
            catalog.iter().map(|e| *e as *const Checkpoint).collect();
        assert_eq!(unique.len(), entries.len());
        for (index, entry) in entries.iter().enumerate() {
            assert!(unique.contains(&(*entry as *const Checkpoint)));
            if entry.calendar.is_some() {
                let next = entries[index + 1..]
                    .iter()
                    .find(|e| e.calendar.is_none())
                    .unwrap();
                let chapter = AFTER_CHAPTERS
                    .iter()
                    .find(|c| c.entries.iter().any(|e| std::ptr::eq(*e, *next)))
                    .unwrap();
                assert!(chapter.entries.iter().any(|e| std::ptr::eq(*e, *entry)));
            }
        }
    }

    #[test]
    fn after_story_browser_chapter_navigation_limits_pages_and_returns_to_calendar() {
        let (mut ui, _) = ui("after-chapters");
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(AFTER_STORY));
        assert_eq!(ui.review_entries().len(), AFTER_CHAPTERS[0].entries.len());
        assert!(ui.review_page_count() < 5);
        let chapter = AFTER_CHAPTERS
            .iter()
            .position(|c| c.title == "暑假的来电")
            .unwrap();
        ui.perform(Action::ReviewPage(1));
        ui.perform(Action::ReviewChapter(Some(chapter)));
        assert_eq!(ui.review_page, 0);
        assert_eq!(
            ui.review_browser.offset,
            chapter / CHAPTER_ROWS * CHAPTER_ROWS
        );
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "review_selected_chapter" && t.value == "暑假的来电")
        );
        assert!(!frame.text.iter().any(|t| t.id == "review_month"));
        assert_eq!(
            ui.buttons
                .iter()
                .filter(|b| matches!(b.action, Action::Jump(_) | Action::Calendar(_)))
                .count(),
            PAGE_SIZE
        );
        ui.key_pressed(&Key::Named(NamedKey::ArrowDown));
        assert_eq!(ui.review_browser.chapter, Some(chapter + 1));
        ui.perform(Action::ReviewPage(i32::MAX));
        assert_eq!(ui.review_page + 1, ui.review_page_count());
        ui.perform(Action::ReviewGroup(0));
        let frame = ui.frame();
        assert_review_calendar(&ui, &frame);
    }

    #[test]
    fn after_story_browser_search_handles_cg_codes_chinese_and_empty_results() {
        let (mut ui, _) = ui("after-search");
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(AFTER_STORY));
        ui.perform(Action::ReviewSearch);
        ui.type_search_query("fgng15a");
        assert!(!ui.review_entries().is_empty());
        assert!(
            ui.review_entries().iter().all(|e| ui
                .engine
                .node_by_id(&e.node_id)
                .unwrap()
                .background
                == "FGNG15A")
        );
        assert!(ui.review_browser.chapter.is_none());
        assert_eq!(ui.review_page, 0);
        ui.perform(Action::ReviewClearSearch);
        ui.search_preedit("暑假".into());
        assert_eq!(ui.review_entries().len(), GROUPS[AFTER_STORY].len());
        ui.type_search_query("暑假的来电");
        assert!(
            ui.review_entries()
                .iter()
                .all(|e| e.detail.ends_with("暑假的来电"))
        );
        assert_eq!(ui.review_browser.chapters.len(), 1);
        ui.key_pressed(&Key::Named(NamedKey::Escape));
        assert_eq!(ui.view, View::Continue);
        assert!(!ui.text_search_active());
        ui.perform(Action::ReviewSearch);
        ui.perform(Action::ReviewClearSearch);
        ui.type_search_query("不存在的章节或素材");
        assert!(ui.review_entries().is_empty());
        let frame = ui.frame();
        assert!(frame.text.iter().any(|t| t.id == "review_empty"));
        assert_eq!(ui.review_page_count(), 1);
        assert!(
            !ui.buttons
                .iter()
                .any(|b| matches!(b.action, Action::Jump(_) | Action::Calendar(_)))
        );
        ui.perform(Action::ReviewClearSearch);
        assert_eq!(ui.review_entries().len(), GROUPS[AFTER_STORY].len());
    }

    #[test]
    fn after_story_browser_selected_clip_opens_without_replacing_continue_save() {
        let (mut ui, path) = ui("after-jump");
        ui.perform(Action::Start(false));
        let cues = ui.director.tick(10000);
        ui.apply_cues(cues);
        ui.autosave();
        let normal = std::fs::read(ui.slot(0)).unwrap();
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(AFTER_STORY));
        ui.perform(Action::ReviewSearch);
        ui.type_search_query("FGNG15A");
        ui.frame();
        let action = ui
            .buttons
            .iter()
            .find_map(|b| match &b.action {
                Action::Jump(id) => Some(Action::Jump(id.clone())),
                _ => None,
            })
            .unwrap();
        ui.perform(action);
        assert_eq!(ui.view, View::Play);
        assert!(ui.review_mode);
        assert!(!ui.text_search_active());
        assert_eq!(ui.engine.node().background, "FGNG15A");
        ui.autosave();
        assert_eq!(normal, std::fs::read(ui.slot(0)).unwrap());
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn daily_checkpoints_restore_the_selected_day_including_shared_events() {
        let (mut ui, path) = ui("daily-routes");
        for entry in CHECKPOINTS.iter().filter(|entry| entry.calendar.is_none()) {
            let Some(day) = review_day(entry.group) else {
                continue;
            };
            ui.view = View::Continue;
            ui.review_group = entry.group;
            ui.perform(Action::Jump(entry.node_id.clone()));
            assert_eq!(ui.engine.node().id, entry.node_id);
            assert!(
                ui.director
                    .state
                    .date
                    .starts_with(&clannad_remake::direction::date_label(day)),
                "{}",
                entry.node_id
            );
            let saved = ui.director.snapshot();
            ui.director
                .validate_snapshot(&saved, &entry.node_id)
                .unwrap();
        }
        if path.exists() {
            std::fs::remove_dir_all(path).unwrap();
        }
    }
    #[test]
    fn continue_lists_all_checkpoints_and_nested_back_returns_to_hub() {
        let (mut ui, _) = ui("navigation");
        ui.perform(Action::Open(View::Continue));
        assert!(ui.title_background());
        for group in 0..=CHECKPOINTS.iter().map(|c| c.group).max().unwrap() {
            ui.perform(Action::ReviewGroup(group));
            if group == AFTER_STORY {
                ui.perform(Action::ReviewChapter(None));
            }
            let mut shown = 0;
            for _ in 0..ui.review_page_count() {
                ui.frame();
                shown += ui
                    .buttons
                    .iter()
                    .filter(|b| matches!(b.action, Action::Jump(_) | Action::Calendar(_)))
                    .count();
                ui.perform(Action::ReviewPage(1));
            }
            assert_eq!(
                shown,
                CHECKPOINTS.iter().filter(|c| c.group == group).count()
            );
        }
        ui.perform(Action::Open(View::Load));
        ui.perform(Action::Back);
        assert_eq!(ui.view, View::Continue);
        ui.perform(Action::Back);
        assert_eq!(ui.view, View::Title);
        for c in CHECKPOINTS.iter() {
            if let Some(id) = &c.calendar {
                ui.perform(Action::Calendar(id.clone()));
                assert_eq!(ui.director.state.calendar.as_ref().unwrap().id, *id);
            } else {
                ui.perform(Action::Jump(c.node_id.clone()));
                assert_eq!(ui.engine.node().id, c.node_id);
            }
            ui.frame();
        }
    }
    #[test]
    fn inspection_does_not_overwrite_normal_progress_and_choices_round_trip() {
        let (mut ui, p) = ui("progress");
        ui.perform(Action::Start(false));
        let cues = ui.director.tick(10000);
        ui.apply_cues(cues);
        ui.autosave();
        let normal = std::fs::read(ui.slot(0)).unwrap();
        ui.perform(Action::Jump("chapter1.02520".into()));
        ui.perform(Action::Advance);
        assert_eq!(ui.director.choice_options().len(), 2);
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.perform(Action::Choice(1));
        assert_eq!(ui.engine.node().id, "chapter1.02610");
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        assert!(ui.review_mode);
        ui.perform(Action::Choice(0));
        assert_eq!(ui.engine.node().id, "chapter1.02900");
        ui.perform(Action::Jump("chapter2.ryou.02003200".into()));
        ui.perform(Action::Open(View::Title));
        ui.autosave();
        assert_eq!(normal, std::fs::read(ui.slot(0)).unwrap());
        ui.perform(Action::Continue);
        assert!(!ui.review_mode);
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn calendar_entries_render_dates_restore_mid_animation_and_keep_previous_progress() {
        let (mut ui, p) = ui("calendar");
        for (id, label) in [
            ("0414", "4月14日（周一）"),
            ("0415", "4月15日（周二）"),
            ("0416", "4月16日（周三）"),
            ("0417", "4月17日（周四）"),
            ("0418", "4月18日（周五）"),
            ("0419", "4月19日（周六）"),
            ("0420", "4月20日（周日）"),
            ("0421", "4月21日（周一）"),
            ("0422", "4月22日（周二）"),
            ("0423", "4月23日（周三）"),
            ("0424", "4月24日（周四）"),
            ("0425", "4月25日（周五）"),
            ("0426", "4月26日（周六）"),
            ("0427", "4月27日（周日）"),
        ] {
            ui.perform(Action::Calendar(id.into()));
            let cues = ui.director.tick(2400);
            ui.apply_cues(cues);
            let saved = ui.director.snapshot();
            ui.save(1);
            let frame = ui.frame();
            assert_eq!(
                frame
                    .text
                    .iter()
                    .find(|t| t.id == "calendar.date")
                    .unwrap()
                    .value,
                label
            );
            let cues = ui.director.tick(2200);
            ui.apply_cues(cues);
            ui.load(1);
            assert_eq!(ui.director.snapshot(), saved);
            assert!(ui.review_mode);
            ui.autosave();
            assert!(!ui.slot(0).exists());
            ui.perform(Action::Open(View::Pause));
            assert!(
                ui.frame()
                    .text
                    .iter()
                    .all(|t| !t.id.starts_with("calendar."))
            );
        }
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn loading_pre_calendar_save_migrates_history_and_preserves_live_choice_flags() {
        let (mut ui, p) = ui("legacy-calendar");
        let mut old =
            Director::parse(include_str!("../../assets/direction/opening-v5.json")).unwrap();
        let history = ["chapter1.00700", "chapter1.01490", "chapter1.02390"];
        let mut snapshot = ui.engine.snapshot();
        snapshot.history = history.iter().map(|s| s.to_string()).collect();
        snapshot.direction_history = history
            .iter()
            .map(|id| {
                old.seek(id).unwrap();
                old.snapshot()
            })
            .collect();
        old.seek("chapter1.02520").unwrap();
        old.advance();
        snapshot.node_id = "chapter1.02520".into();
        snapshot.direction = Some(old.snapshot());
        persistence::write_snapshot(&ui.slot(1), &snapshot).unwrap();
        ui.load(1);
        assert_eq!(ui.view, View::Play);
        assert_eq!(ui.director.choice_options().len(), 2);
        assert_eq!(ui.engine.node().id, "chapter1.02520");
        assert_eq!(ui.direction_history.len(), 3);
        ui.perform(Action::Choice(1));
        assert_eq!(ui.engine.node().id, "chapter1.02610");
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn complete_normal_route_with_calendar_history_remains_loadable() {
        use clannad_remake::direction::Gate;
        let (mut ui, p) = ui("whole-route-save");
        ui.perform(Action::Start(false));
        for _ in 0..20000 {
            if ui.director.gate == Gate::Finished {
                break;
            }
            match ui.director.gate {
                Gate::Message => {
                    ui.reveal_all = true;
                    ui.perform(Action::Advance);
                }
                Gate::Choice => {
                    ui.perform(Action::Choice(0));
                }
                Gate::Time { until_ms, .. } => {
                    let cues = ui.director.tick(until_ms - ui.director.now_ms);
                    ui.apply_cues(cues);
                }
                _ => panic!("unexpected chapter gate"),
            }
        }
        assert_eq!(ui.view, View::Title);
        assert!(std::fs::metadata(ui.slot(0)).unwrap().len() <= persistence::MAX_SAVE_BYTES);
        let saved = persistence::read_snapshot(&ui.slot(0)).unwrap();
        assert!(saved.history.len() > 350);
        ui.perform(Action::Start(false));
        ui.load(0);
        assert_eq!(ui.view, View::Title);
        assert_eq!(ui.engine.node().id, saved.node_id);
        assert_eq!(ui.direction_history.len(), saved.history.len());
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn normal_route_with_full_rollback_history_fits_and_restores_the_save() {
        use clannad_remake::direction::Gate;
        let score: serde_json::Value =
            serde_json::from_str(include_str!("../../assets/direction/opening.json")).unwrap();
        let route = score["review_routes"]
            .as_object()
            .unwrap()
            .values()
            .filter(|r| r["day"] == 27)
            .max_by_key(|r| r["choices"].as_array().unwrap().len())
            .unwrap();
        let mut choices = serde_json::from_value::<Vec<usize>>(route["choices"].clone())
            .unwrap()
            .into_iter();
        let (mut ui, path) = ui("april27-history");
        ui.view = View::Play;
        ui.director.state.flags = serde_json::from_value(route["initial_flags"].clone()).unwrap();
        let cues = ui.director.tick(0);
        ui.apply_cues(cues);
        for _ in 0..40000 {
            if ui.director.gate == Gate::Finished {
                break;
            }
            match ui.director.gate {
                Gate::Message => {
                    ui.reveal_all = true;
                    ui.perform(Action::Advance);
                }
                Gate::Choice => {
                    let fallback = ui
                        .director
                        .choice_options()
                        .iter()
                        .position(|o| o.text_id == Some(4013310))
                        .or_else(|| {
                            ui.director.choice_options().iter().position(|o| {
                                o.level_variable.as_ref().is_some_and(|v| {
                                    *ui.director.state.flags.get(v).unwrap_or(&0) < 2
                                })
                            })
                        })
                        .unwrap_or(0);
                    ui.perform(Action::Choice(choices.next().unwrap_or(fallback)));
                }
                Gate::Time { until_ms, .. } => {
                    let cues = ui.director.tick(until_ms - ui.director.now_ms);
                    ui.apply_cues(cues);
                }
                _ => panic!("unexpected April-27 gate"),
            }
        }
        assert_eq!(ui.view, View::Title);
        assert!(std::fs::metadata(ui.slot(0)).unwrap().len() <= persistence::MAX_SAVE_BYTES);
        let saved = persistence::read_snapshot(&ui.slot(0)).unwrap();
        assert_eq!(saved.history.len(), 1000);
        assert_eq!(saved.node_id, ui.engine.node().id);
        assert_eq!(saved.direction.as_ref(), Some(&ui.director.snapshot()));
        ui.perform(Action::Start(false));
        ui.load(0);
        assert_eq!(ui.view, View::Title);
        assert_eq!(ui.engine.node().id, saved.node_id);
        assert_eq!(ui.direction_history.len(), saved.history.len());
        assert_eq!(ui.director.snapshot(), saved.direction.unwrap());
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn april27_calendar_and_navigation_restore_the_new_sunday() {
        let (mut ui, path) = ui("april27-calendar");
        ui.view = View::Continue;
        ui.perform(Action::ReviewGroup(15));
        assert!(ui.frame().text.iter().any(|t| t.value == "4月27日"));
        ui.perform(Action::Calendar("0427".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert_eq!(ui.director.state.date, "4月27日 · 第十四章");
        assert_eq!(
            ui.frame()
                .text
                .iter()
                .find(|t| t.id == "calendar.date")
                .unwrap()
                .value,
            "4月27日（周日）"
        );
        let saved = ui.director.snapshot();
        ui.save(1);
        let cues = ui.director.tick(2500);
        ui.apply_cues(cues);
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn april27_choice_save_restores_its_real_gate_and_options() {
        use clannad_remake::direction::Gate;
        let (mut ui, path) = ui("april27-choice");
        ui.view = View::Continue;
        ui.perform(Action::ReviewGroup(15));
        ui.perform(Action::Jump("chapter14.nagisa.18063710".into()));
        ui.reveal_all = true;
        ui.perform(Action::Advance);
        assert_eq!(ui.director.gate, Gate::Choice);
        let labels: Vec<_> = ui
            .director
            .choice_options()
            .iter()
            .map(|o| o.text.clone())
            .collect();
        assert_eq!(labels, ["来当顾客", "来帮忙的"]);
        let saved = ui.director.snapshot();
        ui.save(1);
        ui.perform(Action::Choice(0));
        let first_branch = ui.director.snapshot();
        ui.load(1);
        assert_eq!(ui.director.snapshot(), saved);
        assert!(ui.review_mode);
        ui.perform(Action::Choice(1));
        assert_ne!(ui.director.snapshot(), first_branch);
        assert_eq!(ui.director.state.flags.get("@日付日"), Some(&27));
        std::fs::remove_dir_all(path).unwrap();
    }
}

#[cfg(test)]
mod may_tests {
    use super::*;
    #[test]
    fn may01_02_new_checkpoints_and_calendar_thumbnails_use_may_dates() {
        let path =
            std::env::temp_dir().join(format!("clannad-may-continue-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        let mut checked = 0;
        for entry in CHECKPOINTS
            .iter()
            .filter(|e| [19, 20].contains(&e.group) && e.calendar.is_none())
        {
            ui.view = View::Continue;
            ui.review_group = entry.group;
            ui.perform(Action::Jump(entry.node_id.clone()));
            let label = clannad_remake::direction::date_label(review_day(entry.group).unwrap());
            assert!(
                ui.director.state.date.starts_with(&label),
                "{}",
                entry.node_id
            );
            assert_eq!(ui.engine.node().id, entry.node_id);
            checked += 1;
        }
        // Later route completions add navigation points on these same days.
        assert!(checked >= 140);
        for (group, thumbnail) in [(19, "5 / 1"), (20, "5 / 2")] {
            ui.perform(Action::Open(View::Continue));
            ui.perform(Action::ReviewGroup(group));
            ui.review_page = 0;
            let frame = ui.frame();
            assert!(
                frame
                    .text
                    .iter()
                    .any(|t| t.id == "calendar_thumbnail0" && t.value == thumbnail)
            );
        }
        if path.exists() {
            std::fs::remove_dir_all(path).unwrap();
        }
    }
    #[test]
    fn may03_checkpoints_and_saturday_thumbnail_use_the_new_chapter() {
        let path = std::env::temp_dir().join(format!("clannad-may03-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        assert_eq!(review_day(21), Some(33));
        assert_eq!(REVIEW_GROUP_LABELS[21], "5月3日");
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(21));
        ui.review_page = 0;
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 3")
        );
        ui.perform(Action::Calendar("0503".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月3日（周六）")
        );
        for entry in CHECKPOINTS
            .iter()
            .filter(|e| e.group == 21 && e.calendar.is_none())
        {
            ui.perform(Action::Jump(entry.node_id.clone()));
            assert!(ui.director.state.date.starts_with("5月3日"));
            assert_eq!(ui.engine.node().id, entry.node_id);
        }
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may04_06_tests {
    use super::*;
    #[test]
    fn may04_06_date_sidebar_cards_and_pager_do_not_overlap() {
        let path = std::env::temp_dir().join(format!("clannad-may04-06-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for (group, day, thumbnail) in [(22, 34, "5 / 4"), (23, 35, "5 / 5"), (24, 36, "5 / 6")] {
            assert_eq!(review_day(group), Some(day));
            ui.perform(Action::Open(View::Continue));
            ui.perform(Action::ReviewGroup(group));
            ui.review_page = 0;
            let frame = ui.frame();
            assert!(
                frame
                    .text
                    .iter()
                    .any(|t| t.id == "calendar_thumbnail0" && t.value == thumbnail)
            );
            let labels: Vec<_> = ui
                .buttons
                .iter()
                .filter(|b| matches!(b.action, Action::ReviewGroup(_)))
                .collect();
            let cards: Vec<_> = ui
                .buttons
                .iter()
                .filter(|b| matches!(b.action, Action::Jump(_) | Action::Calendar(_)))
                .collect();
            assert_review_calendar(&ui, &frame);
            assert_eq!(cards.len(), 6);
            let sidebar_right = labels
                .iter()
                .map(|b| b.rect[0] + b.rect[2])
                .fold(0., f32::max);
            assert!(cards.iter().all(|b| b.rect[0] > sidebar_right));
            let bottom = cards
                .iter()
                .map(|b| b.rect[1] + b.rect[3])
                .fold(0., f32::max);
            for b in ui
                .buttons
                .iter()
                .filter(|b| matches!(b.action, Action::ReviewPage(_)))
            {
                assert!(b.rect[1] > bottom);
                assert!(b.rect[1] + b.rect[3] <= 720.);
            }
        }
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may07_tests {
    use super::*;
    #[test]
    fn may07_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may07-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["150700000", "250700740", "241801560"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS[25], "5月7日");
        assert_eq!(review_day(25), Some(37));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(25));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 7")
        );
        assert_review_calendar(&ui, &frame);
        ui.perform(Action::Calendar("0507".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月7日（周三）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may08_tests {
    use super::*;
    #[test]
    fn may08_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may08-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["150800000", "450800000", "650800000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS[26], "5月8日");
        assert_eq!(review_day(26), Some(38));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(26));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 8")
        );
        assert_review_calendar(&ui, &frame);
        ui.perform(Action::Calendar("0508".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月8日（周四）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may09_tests {
    use super::*;
    #[test]
    fn may09_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may09-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["250900000", "350900000", "450900000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS[27], "5月9日");
        assert_eq!(review_day(27), Some(39));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(27));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 9")
        );
        assert_review_calendar(&ui, &frame);
        ui.perform(Action::Calendar("0509".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月9日（周五）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may10_tests {
    use super::*;
    #[test]
    fn may10_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may10-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["251000000", "351000000", "651000000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS[28], "5月10日");
        assert_eq!(review_day(28), Some(40));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(28));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 10")
        );
        assert_review_calendar(&ui, &frame);
        ui.perform(Action::Calendar("0510".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月10日（周六）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may11_tests {
    use super::*;
    #[test]
    fn may11_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may11-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["151100000", "251100000", "651100000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS[29], "5月11日");
        assert_eq!(review_day(29), Some(41));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(29));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 11")
        );
        assert_review_calendar(&ui, &frame);
        ui.perform(Action::Calendar("0511".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月11日（周日）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may12_tests {
    use super::*;
    #[test]
    fn may12_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may12-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["151200000", "351200000", "651200000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS[30], "5月12日");
        assert_eq!(review_day(30), Some(42));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(30));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 12")
        );
        assert_review_calendar(&ui, &frame);
        ui.perform(Action::Calendar("0512".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月12日（周一）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may13_tests {
    use super::*;
    #[test]
    fn may13_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may13-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["151300000", "351300000", "651300000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS[31], "5月13日");
        assert_eq!(review_day(31), Some(43));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(31));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 13")
        );
        assert_review_calendar(&ui, &frame);
        ui.perform(Action::Calendar("0513".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月13日（周二）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may14_tests {
    use super::*;
    #[test]
    fn may14_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may14-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["151400020", "351400000", "651400000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS[32], "5月14日");
        assert_eq!(review_day(32), Some(44));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(32));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 14")
        );
        assert_review_calendar(&ui, &frame);
        ui.perform(Action::Calendar("0514".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月14日（周三）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may15_tests {
    use super::*;
    #[test]
    fn may15_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may15-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["151500000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS[33], "5月15日");
        assert_eq!(review_day(33), Some(45));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(33));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 15")
        );
        assert_review_calendar(&ui, &frame);
        let content_bottom = ui
            .buttons
            .iter()
            .filter(|b| matches!(b.action, Action::Jump(_) | Action::Calendar(_)))
            .map(|b| b.rect[1] + b.rect[3])
            .fold(0., f32::max);
        let pagination: Vec<_> = ui
            .buttons
            .iter()
            .filter(|b| matches!(b.action, Action::ReviewPage(_)))
            .collect();
        assert!(!pagination.is_empty());
        for b in pagination {
            assert!(b.rect[1] >= content_bottom + 8.);
            assert!(b.rect[1] + b.rect[3] <= 704.);
        }
        ui.perform(Action::Calendar("0515".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月15日（周四）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may16_tests {
    use super::*;
    #[test]
    fn may16_last_tab_calendar_and_review_entries_keep_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may16-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        for voice in ["151600000"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/audio/voice-{voice}.ogg"));
            assert_eq!(
                crate::audio::voice_bytes(voice).unwrap(),
                std::fs::read(path).unwrap()
            );
        }
        assert_eq!(REVIEW_GROUP_LABELS[34], "5月16日");
        assert_eq!(review_day(34), Some(46));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(34));
        ui.review_page = 0;
        let frame = ui.frame();
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.id == "calendar_thumbnail0" && t.value == "5 / 16")
        );
        assert_review_calendar(&ui, &frame);
        let content_bottom = ui
            .buttons
            .iter()
            .filter(|b| matches!(b.action, Action::Jump(_) | Action::Calendar(_)))
            .map(|b| b.rect[1] + b.rect[3])
            .fold(0., f32::max);
        let pagination: Vec<_> = ui
            .buttons
            .iter()
            .filter(|b| matches!(b.action, Action::ReviewPage(_)))
            .collect();
        assert!(!pagination.is_empty());
        for b in pagination {
            assert!(b.rect[1] >= content_bottom + 8.);
            assert!(b.rect[1] + b.rect[3] <= 704.);
        }
        ui.perform(Action::Calendar("0516".into()));
        let cues = ui.director.tick(2400);
        ui.apply_cues(cues);
        assert!(
            ui.frame()
                .text
                .iter()
                .any(|t| t.id == "calendar.date" && t.value == "5月16日（周五）")
        );
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may17_tests {
    use super::*;
    #[test]
    fn may17_date_navigation_without_invented_calendar_keeps_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may17-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        assert_eq!(REVIEW_GROUP_LABELS[35], "5月17日");
        assert_eq!(review_day(35), Some(47));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(35));
        let f = ui.frame();
        assert_review_calendar(&ui, &f);
        let first = GROUPS[35][0];
        assert!(first.calendar.is_none());
        assert_eq!(first.node_id, "chapter34.fuko.04104980");
        assert!(
            ui.buttons
                .iter()
                .any(|b| matches!(&b.action,Action::Jump(id) if id==&first.node_id))
        );
        assert!(!f.text.iter().any(|t| t.id == "calendar_thumbnail0"));
        ui.perform(Action::Jump(first.node_id.clone()));
        assert!(ui.director.state.date.starts_with("5月17日"));
        assert!(ui.director.state.calendar.is_none());
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}

#[cfg(test)]
mod may18_tests {
    use super::*;
    #[test]
    fn may18_date_navigation_without_invented_calendar_keeps_live_progress() {
        let path = std::env::temp_dir().join(format!("clannad-may18-ui-{}", std::process::id()));
        let mut ui = Ui::new(path.clone()).unwrap();
        assert_eq!(REVIEW_GROUP_LABELS[36], "5月18日");
        assert_eq!(review_day(36), Some(48));
        ui.perform(Action::Open(View::Continue));
        ui.perform(Action::ReviewGroup(36));
        let f = ui.frame();
        assert_review_calendar(&ui, &f);
        let first = GROUPS[36][0];
        assert!(first.calendar.is_none());
        assert_eq!(first.node_id, "chapter35.fuko.04106690");
        assert!(
            ui.buttons
                .iter()
                .any(|b| matches!(&b.action,Action::Jump(id) if id==&first.node_id))
        );
        assert!(!f.text.iter().any(|t| t.id == "calendar_thumbnail0"));
        ui.perform(Action::Jump(first.node_id.clone()));
        assert!(ui.director.state.date.starts_with("5月18日"));
        assert!(ui.director.state.calendar.is_none());
        assert!(ui.review_mode);
        std::fs::remove_dir_all(path).ok();
    }
}
