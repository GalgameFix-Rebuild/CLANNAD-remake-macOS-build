//! Read the current save page on entry or on page turn, then draw cached cards.
use super::*;
use crate::render::{Quad, TextStyle};
use chrono::{DateTime, Local};
use clannad_remake::story::{Node, Snapshot};
use glyphon::Weight;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::time::Duration;
use unicode_segmentation::UnicodeSegmentation;
use winit::keyboard::{Key, NamedKey};

const PAGES: usize = 10;
const SLOTS_PER_PAGE: usize = 8;
const COLUMNS: usize = 4;
const MANUAL_SLOTS: std::ops::RangeInclusive<usize> = 1..=PAGES * SLOTS_PER_PAGE;
const PAGE_RAIL: Rect = [748., 107., 432., 44.];

fn page_button(page: usize) -> Rect {
    let [x, y, w, h] = PAGE_RAIL;
    let width = w / PAGES as f32;
    [x + page as f32 * width, y, width, h]
}

#[derive(Deserialize)]
struct Section {
    title: String,
    date: String,
    entry_message: String,
}

struct Card {
    picture: Vec<Quad>,
    date: String,
    title: String,
    line: String,
    saved_at: String,
}

#[derive(Default)]
enum Slot {
    #[default]
    Empty,
    Unavailable,
    Saved(Card),
}

#[derive(Default)]
pub(super) struct Archive {
    sections: HashMap<String, BTreeMap<u32, Section>>,
    page: usize,
    slots: [Slot; SLOTS_PER_PAGE],
    marker: settings_design::ValueMotion,
    page_hover: [f32; PAGES],
    quick: bool,
    selection: Option<usize>,
    last_click: Option<(usize, Instant, (f32, f32))>,
}

impl Archive {
    pub(super) fn new(engine: &Engine) -> anyhow::Result<Self> {
        #[derive(Deserialize)]
        struct Catalog {
            scenes: Vec<Section>,
        }
        let catalog: Catalog =
            serde_json::from_str(include_str!("../../assets/story/timeline-scenes.json"))?;
        let mut archive = Self::default();
        for section in catalog.scenes {
            if let Some(source) = engine
                .node_by_id(&section.entry_message)
                .and_then(|n| n.source.as_ref())
            {
                archive
                    .sections
                    .entry(source.scene.clone())
                    .or_default()
                    .insert(source.line, section);
            }
        }
        Ok(archive)
    }

    fn section(&self, node: &Node) -> Option<&Section> {
        let source = node.source.as_ref()?;
        let sections = self.sections.get(&source.scene)?;
        sections
            .range(..=source.line)
            .next_back()
            .or_else(|| sections.first_key_value())
            .map(|(_, s)| s)
    }

    /// Source line ranges for the current section and its two neighboring sections.
    pub(super) fn scene_ranges(
        &self,
        node: &Node,
    ) -> Option<(std::ops::Range<u32>, std::ops::Range<u32>)> {
        let source = node.source.as_ref()?;
        let sections = self.sections.get(&source.scene)?;
        let (&start, _) = sections
            .range(..=source.line)
            .next_back()
            .or_else(|| sections.first_key_value())?;
        let previous = sections.range(..start).next_back().map(|(&line, _)| line);
        let mut following =
            sections.range((std::ops::Bound::Excluded(start), std::ops::Bound::Unbounded));
        let end = following.next().map_or(u32::MAX, |(&line, _)| line);
        let next_end = following.next().map_or(u32::MAX, |(&line, _)| line);
        Some((
            previous.map_or(0, |_| start)..end,
            previous.unwrap_or(0)..next_end,
        ))
    }

    pub(super) fn scene_title(&self, node: &Node) -> Option<&str> {
        self.section(node).map(|section| section.title.as_str())
    }

    pub(super) fn scene_entry(&self, node: &Node) -> Option<&str> {
        self.section(node)
            .map(|section| section.entry_message.as_str())
    }

    pub(super) fn cancel_double_click(&mut self) {
        self.last_click = None;
    }

    fn visible_slots(&self) -> Range<usize> {
        let first = self.page * SLOTS_PER_PAGE + 1;
        first..first + SLOTS_PER_PAGE
    }

    pub(super) fn tick_pages(&mut self, delta: u64, pointer: Option<(f32, f32)>, animated: bool) {
        self.marker.tick_duration(delta, animated, 260);
        let blend = if animated {
            1. - (-(delta as f32) / 48.).exp()
        } else {
            1.
        };
        for (page, hover) in self.page_hover.iter_mut().enumerate() {
            let over = pointer.is_some_and(|point| contains(page_button(page), point));
            let target = if over { 1. } else { 0. };
            *hover += (target - *hover) * blend;
        }
    }

    fn activate_on_second_click(&mut self, slot: usize, now: Instant, pos: (f32, f32)) -> bool {
        self.selection = Some(slot);
        if self
            .last_click
            .take()
            .is_some_and(|(previous, time, point)| {
                previous == slot
                    && now.duration_since(time) <= Duration::from_millis(500)
                    && (pos.0 - point.0).hypot(pos.1 - point.1) <= 6.
            })
        {
            true
        } else {
            self.last_click = Some((slot, now, pos));
            false
        }
    }
}

// Keep each caption on one line and avoid cutting a combining character in half.
fn caption(value: &str, width: f32, size: f32) -> String {
    let mut text = String::new();
    let mut advance = 0.;
    for cluster in value.trim().graphemes(true) {
        let step = size * if cluster.is_ascii() { 0.60 } else { 1. };
        if cluster.contains(['\n', '\r']) || advance + step > width - size {
            text.push('…');
            return text;
        }
        text.push_str(cluster);
        advance += step;
    }
    text
}

fn card_rect(index: usize) -> Rect {
    [
        100. + (index % COLUMNS) as f32 * 274.,
        162. + (index / COLUMNS) as f32 * 224.,
        258.,
        209.,
    ]
}

// Crop all stage layers through the same camera so portraits stay in their original positions.
pub(super) fn thumbnail_quad(mut q: Quad, [x, y, w, h]: Rect, focus: f32) -> Option<Quad> {
    q.standard_art = true;
    let scale = (w / 1280.).max(h / 720.);
    let top = (720. - h / scale) * 0.25;
    let left = (1280. - w / scale) * focus;
    let [qx, qy, qw, qh] = q.rect;
    let x0 = qx.max(left);
    let y0 = qy.max(top);
    let x1 = (qx + qw).min(left + w / scale);
    let y1 = (qy + qh).min(top + h / scale);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let [u, v, uw, vh] = q.uv;
    q.uv = [
        u + uw * (x0 - qx) / qw,
        v + vh * (y0 - qy) / qh,
        uw * (x1 - x0) / qw,
        vh * (y1 - y0) / qh,
    ];
    q.rect = [
        x + (x0 - left) * scale,
        y + (y0 - top) * scale,
        (x1 - x0) * scale,
        (y1 - y0) * scale,
    ];
    Some(q)
}

pub(super) fn scene_picture(
    node: &Node,
    state: &clannad_remake::direction::State,
    now_ms: u64,
    rect: Rect,
    focus: f32,
) -> Vec<Quad> {
    let transition = state
        .transition
        .as_ref()
        .filter(|t| t.progress(now_ms) < 0.5);
    let mut frame = Frame::default();
    let (resource, portraits) = if let Some(t) = transition {
        (t.from.as_str(), t.from_portraits.as_slice())
    } else if state.resource != "CURRENT" {
        (state.resource.as_str(), state.portraits.as_slice())
    } else {
        (node.background.as_str(), node.portraits.as_slice())
    };
    if resource.is_empty() || resource == "CURRENT" {
        draw_scene(&mut frame, node.scene, 1.);
    } else {
        draw_stage(&mut frame, resource, portraits, 1.);
    }
    let calendar = transition.map_or_else(|| state.calendar.as_ref(), |t| t.from_calendar.as_ref());
    if let Some(art) = calendar.and_then(|c| clannad_remake::assets::art(&c.illustration)) {
        frame.rect([0., 0., 1280., 720.], [1.; 4]);
        frame.image(
            [25., 20., 682. * art.size[0] / art.size[1], 682.],
            art.texture,
            1.,
        );
    }
    frame
        .quads
        .into_iter()
        .filter_map(|q| thumbnail_quad(q, rect, focus))
        .collect()
}

impl Ui {
    fn archive_card(
        &self,
        snapshot: Snapshot,
        slot: usize,
        modified: Option<std::time::SystemTime>,
    ) -> Option<Card> {
        let node = self.engine.node_by_id(&snapshot.node_id)?;
        if snapshot.version != 1 || snapshot.story_id != self.engine.story.id {
            return None;
        }
        let primary = self.settings.text_mode.primary();
        let section = self.archive.section(node);
        let direction = match snapshot.direction {
            Some(saved) => {
                let saved = self.director.upgrade_snapshot(saved).ok()?;
                self.director.validate_snapshot(&saved, &node.id).ok()?;
                saved
            }
            None => {
                // Node-only saves are restored by seeking. Use the same state for their cards.
                let mut replay = self.director.clone();
                replay.seek(&node.id).ok()?;
                replay.snapshot()
            }
        };
        let state = &direction.state;
        let [x, y, w, _] = card_rect((slot - 1) % SLOTS_PER_PAGE);
        let picture = scene_picture(
            node,
            state,
            direction.now_ms,
            [x + 1., y + 1., w - 2., 107.],
            0.5,
        );
        let line = text::source_text(node, primary);
        let line = text::resolve_names(line, primary == FontTarget::Japanese, &state.flags);
        let date = if section.is_some_and(|s| s.date == "prologue") {
            "序章"
        } else if state.date.starts_with("After Story") {
            &state.date
        } else {
            state.date.split('·').next().unwrap_or("").trim()
        };
        Some(Card {
            picture,
            date: date.to_owned(),
            title: section.map_or_else(
                || format!("存档 {slot:02}"),
                |s| caption(&s.title, w - 26., 20.),
            ),
            line: caption(&line, w - 26., 15.),
            saved_at: modified
                .map(|time| {
                    DateTime::<Local>::from(time)
                        .format("保存于  %Y.%m.%d   %H:%M")
                        .to_string()
                })
                .unwrap_or_default(),
        })
    }

    fn read_archive_slot(&self, slot: usize) -> Slot {
        let path = self.slot(slot);
        let meta = match std::fs::metadata(&path) {
            Ok(meta) if meta.is_file() => meta,
            Ok(_) => return Slot::Unavailable,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Slot::Empty,
            Err(_) => return Slot::Unavailable,
        };
        persistence::read_snapshot(&path)
            .ok()
            .and_then(|snap| self.archive_card(snap, slot, meta.modified().ok()))
            .map_or(Slot::Unavailable, Slot::Saved)
    }

    fn newest_archive_slot(&self) -> Option<(usize, Slot)> {
        // Rank by the same file timestamp shown on each card. Decode newest first so
        // a damaged or incompatible slot cannot hide an older readable save.
        let mut candidates: Vec<_> = MANUAL_SLOTS
            .filter_map(|slot| {
                let meta = std::fs::metadata(self.slot(slot)).ok()?;
                meta.is_file()
                    .then(|| (std::cmp::Reverse(meta.modified().ok()), slot))
            })
            .collect();
        candidates.sort_unstable();
        candidates.into_iter().find_map(|(_, slot)| {
            let entry = self.read_archive_slot(slot);
            matches!(entry, Slot::Saved(_)).then_some((slot, entry))
        })
    }

    pub(super) fn open_archive(&mut self) {
        let latest = (self.view == View::Load)
            .then(|| self.newest_archive_slot())
            .flatten();
        let target = if self.view == View::Save {
            MANUAL_SLOTS
                .into_iter()
                .find(|&slot| matches!(self.slot(slot).try_exists(), Ok(false)))
        } else {
            latest.as_ref().map(|(slot, _)| *slot)
        };
        self.archive.page = (target.unwrap_or(1) - 1) / SLOTS_PER_PAGE;
        self.archive.marker.snap(self.archive.page as f32);
        self.archive.page_hover.fill(0.);
        self.refresh_archive(latest);
    }

    fn refresh_archive(&mut self, mut cached: Option<(usize, Slot)>) {
        let first = self.archive.visible_slots().start;
        self.archive.slots = std::array::from_fn(|i| {
            let slot = first + i;
            cached
                .take_if(|(id, _)| *id == slot)
                .map_or_else(|| self.read_archive_slot(slot), |(_, entry)| entry)
        });
        self.archive.quick = self.slot(0).is_file();
        self.archive.selection = None;
        self.archive.cancel_double_click();
    }

    pub(super) fn set_archive_page(&mut self, page: usize) {
        if matches!(self.view, View::Save | View::Load) && page < PAGES && page != self.archive.page
        {
            if self.settings.no_window_animation {
                self.archive.marker.snap(page as f32);
            } else {
                self.archive
                    .marker
                    .select(self.archive.page as f32, page as f32);
            }
            self.archive.page = page;
            // Discard old hit targets until the next frame builds this page's targets.
            self.buttons.clear();
            self.refresh_archive(None);
        }
    }

    pub(super) fn update_archive_slot(&mut self, slot: usize) {
        let visible = self.archive.visible_slots();
        if visible.contains(&slot) {
            self.archive.slots[slot - visible.start] = self.read_archive_slot(slot);
            self.archive.selection = Some(slot);
        }
    }

    pub(super) fn pick_archive(&mut self, slot: usize) {
        if self.view == View::Load
            && self
                .archive
                .activate_on_second_click(slot, Instant::now(), self.cursor)
        {
            self.load(slot);
        }
    }

    pub(super) fn archive_key(&mut self, key: &Key) -> Option<Signal> {
        match key {
            Key::Named(NamedKey::PageUp) => {
                self.set_archive_page(self.archive.page.saturating_sub(1));
            }
            Key::Named(NamedKey::PageDown) => {
                self.set_archive_page(self.archive.page + 1);
            }
            Key::Named(NamedKey::Enter | NamedKey::Space) => {
                if let Some(slot) = self.archive.selection {
                    if self.view == View::Save {
                        self.save(slot);
                    } else {
                        self.load(slot);
                    }
                }
            }
            Key::Named(
                k @ (NamedKey::ArrowRight
                | NamedKey::ArrowLeft
                | NamedKey::ArrowDown
                | NamedKey::ArrowUp
                | NamedKey::Tab),
            ) => {
                let visible = self.archive.visible_slots();
                let available = |index: usize| {
                    self.view == View::Save || matches!(self.archive.slots[index], Slot::Saved(_))
                };
                let current = self.archive.selection.filter(|slot| visible.contains(slot));
                let offset: i32 = match k {
                    NamedKey::ArrowLeft => -1,
                    NamedKey::ArrowUp => -(COLUMNS as i32),
                    NamedKey::ArrowDown => COLUMNS as i32,
                    _ => 1,
                };
                let first = current.map_or(0, |slot| {
                    ((slot - visible.start) as i32 + offset).rem_euclid(SLOTS_PER_PAGE as i32)
                        as usize
                });
                let direction = if offset < 0 { SLOTS_PER_PAGE - 1 } else { 1 };
                self.archive.selection = (0..SLOTS_PER_PAGE)
                    .map(|n| (first + n * direction) % SLOTS_PER_PAGE)
                    .find(|&index| available(index))
                    .map(|index| visible.start + index);
            }
            _ => return None,
        }
        self.archive.cancel_double_click();
        Some(Signal::None)
    }

    pub(super) fn draw_archive(&mut self, f: &mut Frame) {
        self.menu_surface(f, [70., 55., 1140., 610.]);
        let saving = self.view == View::Save;
        let p = self.menu.palette;
        let accent = self.menu_accent(0.95);
        let muted = if p.dark {
            [197, 213, 225, 255]
        } else {
            [69, 89, 105, 255]
        };
        let pointer = self.menu.local_point(false, self.cursor);

        self.button(
            f,
            "archive_back",
            "←",
            [92., 82., 48., 48.],
            Action::Back,
            true,
            false,
        );
        f.rect([148., 75., 1., 61.], self.menu_accent(0.60));
        f.styled_text(
            "panel_heading",
            if saving {
                "保存故事"
            } else {
                "回到故事里"
            },
            [168., 65., 340., 59.],
            35.,
            p.ink,
            TextStyle {
                weight: Weight::SEMIBOLD,
                ..Default::default()
            },
        );
        f.text(
            "archive_hint",
            if saving {
                "单击槽位，保存当前画面。"
            } else {
                "单击选中，双击读取。"
            },
            [170., 117., 340., 27.],
            15.,
            muted,
        );
        let baseline = PAGE_RAIL[1] + PAGE_RAIL[3] - 1.;
        f.rect([100., baseline, 1080., 1.], self.menu_accent(0.6));
        let page_ink = if p.dark {
            [179, 214, 232, 255]
        } else {
            [63, 101, 124, 255]
        };
        for page in 0..PAGES {
            let rect = page_button(page);
            let [x, y, w, _] = rect;
            let selected = page == self.archive.page;
            let hover = self.archive.page_hover[page];
            let ink = if selected { p.ink } else { muted };
            let ink = std::array::from_fn(|i| {
                (ink[i] as f32 + (page_ink[i] as f32 - ink[i] as f32) * hover).round() as u8
            });
            f.styled_text(
                format!("archive_page_{page}"),
                (page + 1).to_string(),
                [x, y + 6. - 2. * hover, w, 29.],
                17.,
                ink,
                TextStyle {
                    centered: true,
                    weight: if selected {
                        Weight::BOLD
                    } else {
                        Weight::MEDIUM
                    },
                    ..Default::default()
                },
            );
            if !selected {
                self.buttons.push(Button {
                    rect,
                    action: Action::ArchivePage(page),
                });
            }
        }
        let width = PAGE_RAIL[2] / PAGES as f32;
        let center = PAGE_RAIL[0] + (self.archive.marker.value + 0.5) * width;
        let bookmark = settings_design::color([page_ink[0], page_ink[1], page_ink[2]], 1.);
        f.rect(
            [center - width * 0.37, baseline - 5., width * 0.74, 6.],
            bookmark,
        );
        f.quads.last_mut().unwrap().shape = 14.;
        for (index, (slot, entry)) in self
            .archive
            .visible_slots()
            .zip(&self.archive.slots)
            .enumerate()
        {
            let rect = card_rect(index);
            let [x, y, w, h] = rect;
            let filled = matches!(entry, Slot::Saved(_));
            let enabled = saving || filled;
            let selected = self.archive.selection == Some(slot);
            let hover = enabled && contains(rect, pointer);
            let paper = if p.dark {
                [0.010, 0.027, 0.042, 0.96]
            } else {
                [0.966, 0.973, 0.953, 0.96]
            };
            f.rect(
                rect,
                [
                    paper[0],
                    paper[1],
                    paper[2],
                    if filled { 0.96 } else { 0.27 },
                ],
            );
            if let Slot::Saved(card) = entry {
                f.quads.extend_from_slice(&card.picture);
                f.vertical_gradient(
                    [x + 1., y + 45., w - 2., 63.],
                    [0., 0., 0., 0.],
                    [0.003, 0.009, 0.017, 0.70],
                );
                f.text(
                    format!("slot_{slot}_date"),
                    &card.date,
                    [x + 13., y + 68., w - 22., 38.],
                    24.,
                    [255; 4],
                );
                f.rect([x + 12., y + 1., 29., 29.], [0.84, 0.88, 0.84, 1.]);
                f.quads.last_mut().unwrap().shape = 9.;
                f.styled_text(
                    format!("slot_{slot}_name"),
                    &card.title,
                    [x + 13., y + 114., w - 26., 31.],
                    20.,
                    p.ink,
                    TextStyle {
                        weight: Weight::SEMIBOLD,
                        ..Default::default()
                    },
                );
                f.game_text(
                    format!("slot_{slot}_body"),
                    &card.line,
                    [x + 13., y + 147., w - 26., 25.],
                    15.,
                    p.ink,
                );
                f.rect([x + 13., y + 177., w - 26., 1.], self.menu_accent(0.45));
                f.text(
                    format!("slot_{slot}_time"),
                    &card.saved_at,
                    [x + 13., y + 183., w - 26., 23.],
                    13.,
                    muted,
                );
            } else {
                let label = match (entry, saving) {
                    (Slot::Unavailable, _) => "存档不可用",
                    (_, true) => "存到这里",
                    _ => "空位",
                };
                for (key, value, dy, size) in [
                    ("mark", if saving { "＋" } else { "—" }, 75., 21.),
                    ("name", label, 107., 16.),
                ] {
                    f.styled_text(
                        format!("slot_{slot}_{key}"),
                        value,
                        [x, y + dy, w, 35.],
                        size,
                        muted,
                        TextStyle {
                            centered: true,
                            ..Default::default()
                        },
                    );
                }
            }
            f.text(
                format!("slot_{slot}_number"),
                format!("{slot:02}"),
                [x + 16., y + 1., 32., 27.],
                16.,
                if filled { [46, 66, 80, 255] } else { muted },
            );
            f.rect(
                rect,
                if hover || selected {
                    accent
                } else {
                    self.menu_accent(0.46)
                },
            );
            let border = f.quads.last_mut().unwrap();
            if filled || hover || selected {
                border.rounding = [1., if hover || selected { 2.4 } else { 1. }];
            } else {
                border.shape = 8.;
            }
            if selected {
                f.rect([x + 1., y + 109., 3., h - 110.], accent);
            }
            if enabled {
                self.buttons.push(Button {
                    rect,
                    action: if saving {
                        Action::Save(slot)
                    } else {
                        Action::PickArchive(slot)
                    },
                });
            }
        }
        let used = self
            .archive
            .slots
            .iter()
            .filter(|s| !matches!(s, Slot::Empty))
            .count();
        f.text(
            "archive_count",
            format!("本页存档   {used} / {SLOTS_PER_PAGE}"),
            [100., 609., 240., 31.],
            15.,
            muted,
        );
        if !saving && self.archive.quick {
            self.button(
                f,
                "quick_load",
                "双击读取快速存档",
                [795., 601., 202., 41.],
                Action::PickArchive(0),
                true,
                false,
            );
            if self.archive.selection == Some(0) {
                f.rect([807., 638., 156., 2.], accent);
            }
        }
        f.styled_text(
            "archive_return",
            "Esc  返回",
            [1022., 609., 156., 31.],
            15.,
            muted,
            TextStyle {
                right_aligned: true,
                ..Default::default()
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_two_nearby_clicks_on_the_same_slot_activate_it() {
        let mut album = Archive::default();
        let start = Instant::now();
        let mut click = |slot, ms, x| {
            album.activate_on_second_click(slot, start + Duration::from_millis(ms), (x, 100.))
        };
        assert!(!click(1, 0, 10.));
        assert!(!click(8, 40, 10.));
        assert!(!click(8, 700, 10.));
        assert!(!click(8, 730, 80.));
        assert!(click(8, 770, 83.));
        assert!(!click(8, 800, 83.));
    }

    #[test]
    fn reopening_archive_locates_the_latest_manual_save_or_first_free_slot() {
        use std::fs::{self, File};
        use std::time::SystemTime;
        let (mut ui, path) = super::super::tests::temporary_ui("archive-entry-pages");
        ui.settings.no_window_animation = true;
        ui.perform(Action::Jump("hill.question".into()));
        ui.perform(Action::Open(View::Load));
        assert_eq!(ui.archive.page, 0);

        let snapshot = ui.engine.snapshot();
        for (slot, seconds) in [(0, 500), (9, 100), (74, 200)] {
            persistence::write_snapshot(&ui.slot(slot), &snapshot).unwrap();
            File::open(ui.slot(slot))
                .unwrap()
                .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds))
                .unwrap();
        }
        for slot in 1..=8 {
            fs::write(ui.slot(slot), "invalid").unwrap();
        }
        ui.perform(Action::Open(View::Save));
        assert_eq!(ui.archive.page, 1); // Slot 10 is the first free position.
        ui.set_archive_page(7);
        assert_eq!(ui.archive.page, 7);
        ui.perform(Action::Open(View::Load));
        assert_eq!(ui.archive.page, 9);
        assert_eq!(ui.archive.marker.value, 9.);
        assert!(matches!(ui.archive.slots[1], Slot::Saved(_)));
        // Overwriting an earlier slot should move the next entry back to its page.
        ui.perform(Action::Open(View::Save));
        ui.perform(Action::Save(9));
        assert_eq!(ui.archive.page, 1);
        ui.perform(Action::Open(View::Load));
        assert_eq!(ui.archive.page, 1);
        fs::remove_file(ui.slot(3)).unwrap();
        ui.perform(Action::Open(View::Save));
        assert_eq!(ui.archive.page, 0);
        for slot in MANUAL_SLOTS {
            if !ui.slot(slot).exists() {
                fs::write(ui.slot(slot), "occupied").unwrap();
            }
        }
        ui.perform(Action::Open(View::Load));
        ui.perform(Action::Open(View::Save));
        assert_eq!(ui.archive.page, 0);
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn old_and_new_slots_share_the_album_and_keep_their_story_positions() {
        let (mut ui, path) = super::super::tests::temporary_ui("archive-eight");
        ui.settings.no_window_animation = true;
        ui.perform(Action::Jump("hill.question".into()));
        persistence::write_snapshot(&ui.slot(6), &ui.engine.snapshot()).unwrap();
        ui.perform(Action::Jump("chapter1.01100".into()));
        ui.perform(Action::Open(View::Save));
        ui.frame();
        assert_eq!(
            ui.buttons
                .iter()
                .filter(|b| matches!(b.action, Action::Save(_)))
                .count(),
            SLOTS_PER_PAGE
        );
        ui.perform(Action::Save(8));
        ui.perform(Action::Open(View::Load));
        let f = ui.frame();
        assert_eq!(
            f.text
                .iter()
                .find(|t| t.id == "archive_count")
                .unwrap()
                .value,
            "本页存档   2 / 8"
        );
        assert_eq!(
            f.text.iter().find(|t| t.id == "slot_8_name").unwrap().value,
            "夜晚的小镇"
        );
        assert!(
            !ui.buttons
                .iter()
                .any(|b| matches!(b.action, Action::PickArchive(7)))
        );
        ui.perform(Action::PickArchive(6));
        assert_eq!(ui.view, View::Load);
        assert_eq!(ui.engine.node().id, "chapter1.01100");
        ui.perform(Action::PickArchive(6));
        assert_eq!(ui.view, View::Play);
        assert_eq!(ui.engine.node().id, "hill.question");
        ui.perform(Action::Open(View::Load));
        ui.perform(Action::PickArchive(8));
        ui.perform(Action::PickArchive(8));
        assert_eq!(ui.engine.node().id, "chapter1.01100");
        std::fs::remove_dir_all(path).unwrap();
    }
}
