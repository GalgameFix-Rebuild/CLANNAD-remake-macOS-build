//! Shared confirmation layout and story-aware selection of the portrait beside it.
use super::archive::Archive;
use super::settings_design::{PORTRAITS, color};
use super::settings_input::ResetScope;
use super::{Action, Button, Frame, Rect, Signal, Ui, View, contains};
use crate::audio::{VOICE_CHARACTERS, actor_group, voice_actor};
use crate::render::TextStyle;
use clannad_remake::{
    assets::{self, Art},
    story::{Engine, Node},
};
use glyphon::Weight;
use std::{
    collections::{HashMap, hash_map::RandomState},
    hash::BuildHasher,
    iter,
};
use winit::keyboard::{Key, NamedKey};

const QUIT_PORTRAITS: [&str; 5] = ["CGNG10", "CGNG12Z", "CGNG13Z", "CGNG14Z", "CGNG17Z"];
const WIDTH: f32 = 546.;
const ACTIONS_HEIGHT: f32 = 61.;

#[derive(Default)]
pub(super) struct State {
    portrait: Option<Portrait>,
    last_quit: Option<usize>,
    portrait_bounds: HashMap<usize, Option<Rect>>,
}

#[derive(Clone, Copy)]
struct Portrait {
    art: &'static Art,
    bounds: Rect,
}

impl State {
    fn check(&mut self, art: &'static Art) -> Option<Portrait> {
        let bounds = (*self
            .portrait_bounds
            .entry(art.texture)
            .or_insert_with(|| visible_portrait_bounds(art)))?;
        Some(Portrait { art, bounds })
    }

    fn quit_portrait(&mut self, now: std::time::Instant) -> Option<Portrait> {
        let mut choices: Vec<_> = QUIT_PORTRAITS
            .into_iter()
            .filter_map(assets::art)
            .filter_map(|art| self.check(art))
            .collect();
        if choices.len() > 1 {
            choices.retain(|p| Some(p.art.texture) != self.last_quit);
        }
        if choices.is_empty() {
            return None;
        }
        let portrait = choices[RandomState::new().hash_one(now) as usize % choices.len()];
        self.last_quit = Some(portrait.art.texture);
        Some(portrait)
    }

    fn scene_alternative(
        &mut self,
        original: &'static Art,
        background: &str,
        engine: &Engine,
        archive: &Archive,
    ) -> Option<Portrait> {
        let prefix = original.resource.get(..4)?;
        let current = engine.node();
        let source = current.source.as_ref()?;
        let ranges = archive.scene_ranges(current);
        let scene = archive.scene_entry(current);
        let previous = engine.history_nodes().rev().find_map(|node| {
            archive
                .scene_entry(node)
                .filter(|entry| Some(*entry) != scene)
        });
        let following = iter::successors(Some(current), |node| {
            if !node.choices.is_empty() {
                return None;
            }
            engine.node_by_id(node.next.as_deref()?)
        })
        .take(96)
        .find_map(|node| {
            archive
                .scene_entry(node)
                .filter(|entry| Some(*entry) != scene)
        });
        let route_neighbors = [previous, following];
        let nodes = &engine.story.nodes;
        let current_index = nodes.iter().position(|node| node.id == current.id)?;
        let mut candidates = HashMap::new();
        for (index, node) in nodes.iter().enumerate() {
            let same_background = background.starts_with("BG") && node.background == background;
            let script_position = node.source.as_ref().filter(|pos| pos.scene == source.scene);
            let rank = match (script_position, &ranges) {
                (Some(pos), Some((scene, _))) if scene.contains(&pos.line) => {
                    u8::from(!same_background)
                }
                _ if same_background => 2,
                (Some(pos), Some((_, neighbors))) if neighbors.contains(&pos.line) => 3,
                _ if archive
                    .scene_entry(node)
                    .is_some_and(|entry| route_neighbors.contains(&Some(entry))) =>
                {
                    3
                }
                _ => continue,
            };
            let distance = script_position.map_or(u32::MAX, |pos| pos.line.abs_diff(source.line));
            for sprite in node
                .portraits
                .iter()
                .filter(|sprite| sprite.starts_with(prefix))
            {
                let weight = (rank, distance, index.abs_diff(current_index));
                candidates
                    .entry(sprite.as_str())
                    .and_modify(|old: &mut (u8, u32, usize)| *old = (*old).min(weight))
                    .or_insert(weight);
            }
        }
        let mut candidates: Vec<_> = candidates.into_iter().collect();
        candidates.sort_unstable_by_key(|&(resource, weight)| (weight, resource));
        candidates
            .into_iter()
            .filter_map(|(resource, _)| assets::portrait_art(resource, background))
            .find_map(|art| self.check(art))
    }

    fn settings_portrait(&mut self, original: &'static Art) -> Option<Portrait> {
        let prefix = original.resource.get(..4)?;
        self.check(original).or_else(|| {
            assets::CHAPTER_ART
                .iter()
                .filter(|art| {
                    art.resource.starts_with(prefix)
                        && art.resource != original.resource
                        && !art.resource.contains('_')
                })
                .find_map(|art| self.check(art))
        })
    }
}

struct Dialog {
    question: String,
    detail: &'static str,
    accept: &'static str,
    yes: Action,
    no: Action,
    portrait: Option<Portrait>,
    danger: bool,
}

impl Dialog {
    fn layout(&self) -> (Rect, Rect, Rect) {
        let body_height = if self.detail.is_empty() {
            104.
        } else {
            115. + self.detail.lines().count() as f32 * 29.
        };
        let height = body_height + ACTIONS_HEIGHT;
        let x = if self.portrait.is_some() {
            225.
        } else {
            (1280. - WIDTH) / 2.
        };
        let y = (720. - height) / 2.;
        let accept_width = (self.accept.chars().count() as f32 * 18. + 28.).max(106.);
        let accept = [
            x + WIDTH - 24. - accept_width,
            y + body_height + 9.,
            accept_width,
            40.,
        ];
        let cancel = [accept[0] - 88., accept[1], 76., accept[3]];
        ([x, y, WIDTH, height], cancel, accept)
    }
}

fn character_portrait(index: usize, background: &str) -> Option<&'static Art> {
    let (resource, _) = PORTRAITS.get(index)?;
    assets::portrait_art(resource, background)
}

fn sprite_character(resource: &str) -> Option<usize> {
    let prefix = resource.get(..4)?;
    PORTRAITS
        .iter()
        .position(|(portrait, _)| portrait.starts_with(prefix))
}

fn speaking_character(node: &Node) -> Option<usize> {
    if let Some(index) = node.voice.as_deref().map(|id| actor_group(voice_actor(id)))
        && index < PORTRAITS.len()
    {
        return Some(index);
    }
    if let Some(index) = VOICE_CHARACTERS.iter().position(|c| c.name == node.speaker) {
        return Some(index);
    }
    // The compiled dialogue uses both full names and short names.
    match node.speaker.as_str() {
        "渚" | "古河" | "＄渚" | "＄名前＿渚" => Some(0),
        "杏" => Some(1),
        "琴美" => Some(2),
        "智代" => Some(3),
        "风子" | "風子" => Some(4),
        "宫泽" | "宮沢" | "有纪宁" => Some(5),
        "椋" => Some(6),
        "春原" => Some(7),
        "美佐枝" => Some(8),
        "秋生" | "古河・父" | "＄名前＿秋生" => Some(9),
        "早苗" => Some(10),
        "公子" => Some(11),
        "芽衣" => Some(12),
        "幸村" => Some(13),
        "芳野" => Some(14),
        "胜平" | "勝平" => Some(15),
        "直幸" | "親父" => Some(16),
        "牡丹" | "ボタン" => Some(17),
        _ => None,
    }
}

fn cg_character(resource: &str) -> Option<usize> {
    // These are authored focal characters for the actual shots. The file family
    // alone is insufficient: FGKY02 depicts Ryou, while FGKY01 depicts Kyou.
    match resource {
        "FGNG01A" | "FGNG01B" | "FGNG01C" | "FGNG01D" | "FGNG01E" | "FGNG02A" | "FGNG02B"
        | "FGNG02C" | "FGNG02D" | "FGNG02E" | "FGNG02F" | "FGNG03" => Some(0),
        "FGKY01A" | "FGKY01B" | "FGKY01C" => Some(1),
        "FGKT01A" | "FGKT01B" | "FGKT01C" | "FGKT02A" | "FGKT02B" | "FGKT02C" | "FGKT02D"
        | "FGKT02E" | "FGKT02F" => Some(2),
        "FGFU01A" | "FGFU01B" => Some(4),
        "FGKY02D" | "FGKY02E" | "FGKY02F" | "FGKY02J" | "FGKY02K" | "FGKY02L" => Some(6),
        _ => None,
    }
}

impl Ui {
    fn story_confirmation_portrait(&self) -> Option<&'static Art> {
        let state = &self.director.state;
        let outgoing = state
            .transition
            .as_ref()
            .filter(|t| t.progress(self.director.now_ms) < 0.5);
        let (background, portraits) = outgoing.map_or(
            (state.resource.as_str(), state.portraits.as_slice()),
            |transition| {
                (
                    transition.from.as_str(),
                    transition.from_portraits.as_slice(),
                )
            },
        );
        let drawn = |resource: &str| assets::portrait_art(resource, background);
        if outgoing.is_none()
            && let Some(change) = &state.portrait_change
            && self.director.now_ms.saturating_sub(change.started_ms) >= change.duration_ms / 2
            && let Some(portrait) = drawn(&change.resource)
        {
            return Some(portrait);
        }
        let mut standalone = portraits.iter().filter_map(|id| drawn(id));
        if let Some(first) = standalone.next() {
            if standalone.next().is_none() {
                return Some(first);
            }
            let recent = self
                .engine
                .history_nodes()
                .rev()
                .zip(self.direction_history.iter().rev())
                .take_while(|(_, past)| {
                    past.state.resource == background && past.state.portraits == portraits
                })
                .map(|(node, _)| node);
            return iter::once(self.engine.node())
                .chain(recent)
                .find_map(|node| {
                    let actor = speaking_character(node)?;
                    portraits
                        .iter()
                        .rev()
                        .find(|id| sprite_character(id) == Some(actor))
                        .and_then(|id| drawn(id))
                });
        }
        cg_character(background).and_then(|index| character_portrait(index, background))
    }

    pub(super) fn open_navigation_confirmation(&mut self) {
        self.confirmation.portrait = match self.view {
            View::QuitConfirm => self.confirmation.quit_portrait(self.last_tick),
            View::TitleConfirm => self.story_confirmation_portrait().and_then(|art| {
                let state = &self.director.state;
                let background = state
                    .transition
                    .as_ref()
                    .filter(|t| t.progress(self.director.now_ms) < 0.5)
                    .map_or(state.resource.as_str(), |t| t.from.as_str());
                self.confirmation.check(art).or_else(|| {
                    self.confirmation.scene_alternative(
                        art,
                        background,
                        &self.engine,
                        &self.archive,
                    )
                })
            }),
            _ => return,
        };
        self.panel.focus = Some(self.navigation_confirmation().layout().1);
    }

    pub(super) fn confirmation_replaces_stage_portraits(&self) -> bool {
        self.view == View::TitleConfirm && self.confirmation.portrait.is_some()
    }

    fn navigation_confirmation(&self) -> Dialog {
        let quit = self.view == View::QuitConfirm;
        let (question, accept, yes) = if quit {
            ("确定退出游戏吗？", "退出游戏", Action::Quit)
        } else {
            ("返回标题画面？", "返回标题", Action::Open(View::Title))
        };
        Dialog {
            question: question.into(),
            detail: if quit || self.review_mode || self.director.state.message.is_none() {
                ""
            } else {
                "当前阅读位置将自动保存。"
            },
            accept,
            yes,
            no: Action::Back,
            portrait: self.confirmation.portrait,
            danger: quit,
        }
    }

    pub(super) fn navigation_confirmation_key(&mut self, key: &Key) -> Option<Signal> {
        let dialog = self.navigation_confirmation();
        let (_, cancel, accept) = dialog.layout();
        let confirming = self.panel.focus == Some(accept);
        let action = match key {
            Key::Named(NamedKey::Escape) => dialog.no,
            Key::Named(NamedKey::Enter | NamedKey::Space) if self.menu.pointer_ready() => {
                if confirming {
                    dialog.yes
                } else {
                    dialog.no
                }
            }
            Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight | NamedKey::Tab) => {
                self.panel.focus = Some(match key {
                    Key::Named(NamedKey::ArrowLeft) => cancel,
                    Key::Named(NamedKey::ArrowRight) => accept,
                    _ if confirming => cancel,
                    _ => accept,
                });
                return Some(Signal::None);
            }
            _ if crate::bindings::keyboard(key)
                .and_then(|input| self.settings.bindings.owner(&input))
                .is_some_and(|(group, _)| group == crate::bindings::Shortcut::Fullscreen) =>
            {
                return None;
            }
            _ => return Some(Signal::None),
        };
        Some(self.perform(action))
    }

    fn reset_dialog(&self, scope: ResetScope) -> Dialog {
        let (question, detail, accept, portrait) = match scope {
            ResetScope::Character(i) => (
                format!("恢复{}的语音设置？", VOICE_CHARACTERS[i].name),
                "将开启配音，并将相对音量恢复为 100%。",
                "恢复语音设置",
                self.confirmation.portrait,
            ),
            ResetScope::Bindings => (
                "恢复默认键位？".into(),
                "键盘和鼠标将恢复默认分配。",
                "恢复键位",
                None,
            ),
            ResetScope::All => (
                "恢复所有设置？".into(),
                "所有环境设置、文字样式和窗口模式将恢复默认。\n存档和已读记录会保留。",
                "恢复全部设置",
                None,
            ),
            ResetScope::Page(i) => {
                let (name, detail) = match i {
                    0 => ("显示", "窗口模式、动画、不透明度和帧率限制将恢复默认。"),
                    1 => ("阅读", "文字速度、自动阅读、快进等选项将恢复默认。"),
                    2 => (
                        "声音",
                        "各路音量、语音时的音乐音量及后台静音等选项\n将恢复默认。",
                    ),
                    3 => (
                        "角色语音",
                        "将开启所有角色的配音，并将各角色的相对音量\n恢复为 100%。",
                    ),
                    5 => (
                        "文本与字体",
                        "将恢复中文、日文和界面的默认文字样式，\n并切回仅中文模式。",
                    ),
                    _ => ("系统", "键盘和鼠标将恢复默认分配。"),
                };
                (
                    format!("恢复「{name}」默认设置？"),
                    detail,
                    "恢复本页默认",
                    None,
                )
            }
        };
        Dialog {
            question,
            detail,
            accept,
            yes: Action::ConfirmReset,
            no: Action::CancelReset,
            danger: matches!(scope, ResetScope::All),
            portrait,
        }
    }

    pub(super) fn open_reset_confirmation(&mut self, scope: ResetScope) {
        self.confirmation.portrait = match scope {
            ResetScope::Character(index) => {
                let background = &self.director.state.resource;
                character_portrait(index, background).and_then(|art| {
                    self.confirmation
                        .check(art)
                        .or_else(|| {
                            (self.previous != View::Title)
                                .then(|| {
                                    self.confirmation.scene_alternative(
                                        art,
                                        background,
                                        &self.engine,
                                        &self.archive,
                                    )
                                })
                                .flatten()
                        })
                        .or_else(|| self.confirmation.settings_portrait(art))
                })
            }
            _ => None,
        };
        self.panel.reset = Some(scope);
        self.panel.focus = Some(self.reset_dialog(scope).layout().1);
    }

    pub(super) fn draw_navigation_confirmation(&mut self, frame: &mut Frame) {
        self.draw_confirmation(frame, self.navigation_confirmation());
    }

    pub(super) fn draw_reset_confirmation(&mut self, frame: &mut Frame, scope: ResetScope) {
        self.buttons.clear();
        self.panel.sliders.clear();
        frame.begin_overlay();
        frame.rect([0., 0., 1280., 720.], [0.016, 0.035, 0.049, 0.61]);
        self.draw_confirmation(frame, self.reset_dialog(scope));
    }

    fn draw_confirmation(&mut self, frame: &mut Frame, dialog: Dialog) {
        let dark = self.menu_scene_is_dark();
        let (paper, footer, ink, muted, line, accent, button_ink) = if dark {
            (
                [29, 46, 57],
                [34, 52, 64],
                [237, 244, 246],
                [194, 211, 217],
                [80, 107, 119],
                if dialog.danger {
                    [226, 174, 173]
                } else {
                    [168, 207, 204]
                },
                if dialog.danger {
                    [73, 35, 39]
                } else {
                    [20, 43, 42]
                },
            )
        } else {
            (
                [243, 248, 244],
                [237, 244, 239],
                [25, 45, 39],
                [76, 96, 87],
                [173, 190, 181],
                if dialog.danger {
                    [133, 67, 71]
                } else {
                    [40, 94, 78]
                },
                [255; 3],
            )
        };
        let rgba = |[r, g, b]: [u8; 3]| [r, g, b, 255];
        if let Some(portrait) = dialog.portrait {
            draw_portrait(frame, portrait.art, portrait.bounds, dark);
        }
        let (card, cancel, accept) = dialog.layout();
        let [x, y, width, height] = card;
        let body_height = height - ACTIONS_HEIGHT;
        frame.rect([x, y + 7., width, height], [0.004, 0.016, 0.022, 0.21]);
        frame.quads.last_mut().unwrap().rounding = [24., 0.];
        frame.rect(card, color(footer, 1.));
        frame.quads.last_mut().unwrap().rounding = [24., 0.];
        frame.rect([x, y, width, body_height], color(paper, 1.));
        frame.quads.last_mut().unwrap().rounding = [3., 0.];
        frame.rect([x, y + body_height, width, 1.], color(line, 0.72));
        frame.rect([x, y + 31., 3., 30.], color(accent, 1.));
        frame.rect(card, color(line, 0.9));
        frame.quads.last_mut().unwrap().rounding = [24., 1.];
        let heading_id = if self.panel.reset.is_some() {
            "reset_heading"
        } else {
            "panel_heading"
        };
        frame.styled_text(
            heading_id,
            dialog.question,
            [x + 34., y + 27., width - 68., 49.],
            32.,
            rgba(ink),
            TextStyle {
                weight: Weight::SEMIBOLD,
                ..Default::default()
            },
        );
        if !dialog.detail.is_empty() {
            frame.text(
                "confirm_detail",
                dialog.detail,
                [x + 34., y + 78., width - 68., body_height - 78.],
                18.,
                rgba(muted),
            );
        }
        let cursor = self.menu.local_point(false, self.cursor);
        for (rect, label, action, fill, text, id) in [
            (cancel, "取消", dialog.no, paper, ink, "confirm_cancel"),
            (
                accept,
                dialog.accept,
                dialog.yes,
                accent,
                button_ink,
                "confirm_accept",
            ),
        ] {
            let hover = contains(rect, cursor);
            frame.rect(rect, color(fill, 1.));
            frame.quads.last_mut().unwrap().rounding = [3., 0.];
            if hover {
                frame.rect(
                    rect,
                    color(if dark { [255; 3] } else { [25, 45, 39] }, 0.08),
                );
                frame.quads.last_mut().unwrap().rounding = [3., 0.];
            }
            let focused = self.panel.focus == Some(rect);
            if id == "confirm_cancel" || focused || hover {
                frame.rect(
                    rect,
                    color(if focused || hover { accent } else { line }, 1.),
                );
                frame.quads.last_mut().unwrap().rounding = [3., if focused { 2. } else { 1. }];
            }
            frame.styled_text(
                id,
                label,
                [rect[0], rect[1] + 6., rect[2], 32.],
                18.,
                rgba(text),
                TextStyle {
                    centered: true,
                    weight: Weight::SEMIBOLD,
                    ..Default::default()
                },
            );
            self.buttons.push(Button { rect, action });
        }
    }
}

// The bottom of a bust may be cropped. Exposed cuts along the head or sides
// become visible when the dialog places the sprite away from the stage edge.
fn visible_portrait_bounds(art: &Art) -> Option<Rect> {
    let pixels = match assets::decode_image(art.bytes) {
        Ok(image) => image.into_rgba8(),
        Err(error) => {
            eprintln!("artwork {}: {error:#}", art.path);
            return None;
        }
    };
    let (width, height) = pixels.dimensions();
    let (mut left, mut top, mut right, mut bottom) = (width, height, 0, 0);
    let (mut solid_left, mut solid_top, mut solid_right) = (width, height, 0);
    for (x, y, px) in pixels.enumerate_pixels() {
        if px[3] > 12 {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + 1);
            bottom = bottom.max(y + 1);
        }
        if px[3] >= 128 {
            solid_left = solid_left.min(x);
            solid_top = solid_top.min(y);
            solid_right = solid_right.max(x + 1);
        }
    }
    if solid_right <= solid_left || bottom <= top {
        return None;
    }

    // Near the canvas edge, a short run is meaningful. In transparent padding,
    // require a much longer straight run to distinguish an old cut from a contour.
    let top_limit = if solid_top < 4 {
        8
    } else {
        (right - left).div_ceil(8).max(24)
    };
    if has_straight_edge(
        (left..right).map(|x| pixels.get_pixel(x, solid_top)[3]),
        top_limit,
    ) {
        return None;
    }
    for x in [solid_left, solid_right - 1] {
        let side_limit = if x < 4 || x + 4 >= width {
            8
        } else {
            (bottom - top).div_ceil(8).max(24)
        };
        if has_straight_edge((top..bottom).map(|y| pixels.get_pixel(x, y)[3]), side_limit) {
            return None;
        }
    }
    Some([
        left as f32,
        top as f32,
        (right - left) as f32,
        (bottom - top) as f32,
    ])
}

fn has_straight_edge(alpha: impl Iterator<Item = u8>, limit: u32) -> bool {
    let mut run = 0;
    for value in alpha {
        run = if value >= 128 { run + 1 } else { 0 };
        if run >= limit {
            return true;
        }
    }
    false
}

fn draw_portrait(frame: &mut Frame, art: &Art, [x, y, w, h]: Rect, dark: bool) {
    let scale = (440. / w).min(620. / h);
    let (width, height) = (w * scale, h * scale);
    frame.image(
        [992. - width / 2., 720. - height, width, height],
        art.texture,
        1.,
    );
    let quad = frame.quads.last_mut().unwrap();
    quad.fixed_in_menu = true;
    quad.uv = [
        x / art.size[0],
        y / art.size[1],
        w / art.size[0],
        h / art.size[1],
    ];
    if dark {
        quad.tint = [0.60, 0.63, 0.68, 1.];
        quad.bottom_tint = quad.tint;
    }
}
