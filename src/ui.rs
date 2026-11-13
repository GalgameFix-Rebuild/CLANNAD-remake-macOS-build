use crate::{
    audio::Audio,
    render::{Frame, Rect},
};
use clannad_remake::{
    persistence,
    story::{Engine, OPENING_SHOTS, Scene},
};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use unicode_segmentation::UnicodeSegmentation;

const INK: [u8; 4] = [35, 51, 57, 255];
const MUTED: [u8; 4] = [95, 109, 108, 255];
const ROSE: [u8; 4] = [151, 65, 84, 255];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Title,
    Play,
    Pause,
    Save,
    Load,
    History,
    Settings,
    Scenes,
    End,
}
#[derive(Clone)]
pub enum Action {
    Start(bool),
    Jump(String),
    Continue,
    Advance,
    Rollback,
    Open(View),
    Back,
    Save(usize),
    Load(usize),
    Auto,
    Replay,
    Speed(f32),
    Music(f32),
    Voice(f32),
    Scroll(i32),
    Choice(usize),
    Quit,
    Fullscreen,
}
pub enum Signal {
    None,
    Quit,
    Fullscreen,
}
#[derive(Clone)]
pub struct Button {
    pub rect: Rect,
    pub action: Action,
}
pub struct Ui {
    pub engine: Engine,
    pub audio: Audio,
    pub view: View,
    previous: View,
    pub buttons: Vec<Button>,
    pub cursor: (f32, f32),
    pub speed: f32,
    pub automatic: bool,
    pub hidden: bool,
    line_started: Instant,
    reveal_all: bool,
    history_offset: usize,
    save_dir: PathBuf,
    toast: Option<(String, Instant)>,
    displayed_scene: Scene,
    previous_scene: Scene,
    scene_started: Instant,
    current_credit: String,
    credit_started: Instant,
}
impl Ui {
    pub fn new(save_dir: PathBuf) -> anyhow::Result<Self> {
        let engine = Engine::parse(include_str!("../assets/story/opening.json"))?;
        for node in &engine.story.nodes {
            if let Some(id) = &node.voice {
                anyhow::ensure!(
                    crate::audio::voice_bytes(id).is_some(),
                    "Missing retained audio: {id}"
                );
            }
        }
        let save_dir = save_dir.join(&engine.story.id);
        Ok(Self {
            engine,
            audio: Audio::inactive(),
            view: View::Title,
            previous: View::Play,
            buttons: Vec::new(),
            cursor: (-1., -1.),
            speed: 27.,
            automatic: false,
            hidden: false,
            line_started: Instant::now(),
            reveal_all: false,
            history_offset: 0,
            save_dir,
            toast: None,
            displayed_scene: Scene::Hill,
            previous_scene: Scene::Hill,
            scene_started: Instant::now(),
            current_credit: String::new(),
            credit_started: Instant::now(),
        })
    }
    fn notify(&mut self, text: impl Into<String>) {
        self.toast = Some((text.into(), Instant::now()));
    }
    pub fn start_audio(&mut self) {
        let volumes = (self.audio.music_volume, self.audio.voice_volume);
        self.audio = Audio::new();
        self.audio.set_volumes(volumes.0, volumes.1);
        if self.view == View::Play {
            self.audio.set_theme(self.engine.node().music.key());
            self.audio.play_voice(self.engine.node().voice.as_deref());
        } else {
            self.audio.set_theme("nagisa");
        }
    }
    pub fn complete(&self) -> bool {
        self.reveal_all
            || self.line_started.elapsed().as_secs_f32() * self.speed
                >= self.engine.node().text.graphemes(true).count() as f32
    }
    fn line_changed(&mut self) {
        self.line_started = Instant::now();
        self.reveal_all = false;
        self.hidden = false;
        let node = self.engine.node();
        if self.displayed_scene != node.scene {
            self.previous_scene = self.displayed_scene;
            self.displayed_scene = node.scene;
            self.scene_started = Instant::now();
        }
        let credit = node.credit.as_ref().map_or("", |c| c.heading.as_str());
        if self.current_credit != credit {
            self.current_credit = credit.to_owned();
            self.credit_started = Instant::now();
        }
        self.audio.set_theme(node.music.key());
        self.audio.play_voice(node.voice.as_deref());
        if node.id == "hill.walk" {
            self.audio.footstep();
        }
    }
    fn slot(&self, slot: usize) -> PathBuf {
        self.save_dir.join(format!("slot-{slot}.json"))
    }
    pub fn save(&mut self, slot: usize) {
        match persistence::write_snapshot(&self.slot(slot), &self.engine.snapshot()) {
            Ok(()) => self.notify(if slot == 0 {
                "快速存档已保存"
            } else {
                "存档已保存"
            }),
            Err(error) => self.notify(format!("保存失败：{error}")),
        }
    }
    pub fn load(&mut self, slot: usize) {
        match persistence::read_snapshot(&self.slot(slot)).and_then(|s| self.engine.restore(s)) {
            Ok(()) => {
                self.view = View::Play;
                self.line_changed();
                self.notify("已回到存档位置");
            }
            Err(error) => self.notify(format!("读取失败：{error}")),
        }
    }
    pub fn perform(&mut self, action: Action) -> Signal {
        match action {
            Action::Start(preview) => {
                self.engine.restart(preview);
                self.view = View::Play;
                self.line_changed();
            }
            Action::Jump(id) => match self.engine.seek(&id) {
                Ok(()) => {
                    self.view = View::Play;
                    self.line_changed();
                    self.reveal_all = true;
                }
                Err(error) => self.notify(error.to_string()),
            },
            Action::Continue => self.load(0),
            Action::Advance => {
                if self.view == View::Title {
                    return self.perform(Action::Start(false));
                }
                if self.view != View::Play {
                    return Signal::None;
                }
                if self.hidden {
                    self.hidden = false;
                    return Signal::None;
                }
                if !self.complete() {
                    self.reveal_all = true;
                } else if self.engine.advance() {
                    self.line_changed();
                } else if self.engine.node().choices.is_empty() {
                    self.view = View::End;
                    self.audio.play_voice(None);
                    self.save(0);
                }
            }
            Action::Rollback => {
                if self.view == View::Play && self.engine.rollback() {
                    self.line_changed();
                    self.reveal_all = true;
                }
            }
            Action::Open(view) => {
                if view == View::Title {
                    self.audio.set_theme("nagisa");
                    self.audio.play_voice(None);
                }
                if matches!(self.view, View::Title | View::Play | View::End) {
                    self.previous = self.view;
                }
                self.view = view;
                self.history_offset = 0;
            }
            Action::Back => {
                self.view = self.previous;
                self.line_started = Instant::now();
                self.reveal_all = true;
            }
            Action::Save(slot) => self.save(slot),
            Action::Load(slot) => self.load(slot),
            Action::Auto => {
                self.automatic = !self.automatic;
                self.notify(if self.automatic {
                    "自动阅读已开启"
                } else {
                    "自动阅读已关闭"
                });
            }
            Action::Replay => self.audio.play_voice(self.engine.node().voice.as_deref()),
            Action::Speed(delta) => self.speed = (self.speed + delta).clamp(10., 80.),
            Action::Music(delta) => self.audio.set_volumes(
                (self.audio.music_volume + delta).clamp(0., 1.),
                self.audio.voice_volume,
            ),
            Action::Voice(delta) => self.audio.set_volumes(
                self.audio.music_volume,
                (self.audio.voice_volume + delta).clamp(0., 1.),
            ),
            Action::Scroll(delta) => {
                let max = self.engine.history_nodes().count().saturating_sub(5);
                self.history_offset =
                    (self.history_offset as i32 + delta).clamp(0, max as i32) as usize;
            }
            Action::Choice(i) => {
                if self.engine.choose(i).is_ok() {
                    self.line_changed();
                }
            }
            Action::Quit => return Signal::Quit,
            Action::Fullscreen => return Signal::Fullscreen,
        }
        Signal::None
    }
    pub fn escape(&mut self) {
        if self.view == View::Play {
            self.perform(Action::Open(View::Pause));
        } else if self.view != View::Title {
            self.perform(Action::Back);
        }
    }
    pub fn click(&mut self) -> Signal {
        if let Some(button) = self
            .buttons
            .iter()
            .rev()
            .find(|b| contains(b.rect, self.cursor))
        {
            return self.perform(button.action.clone());
        }
        if self.view == View::Play {
            return self.perform(Action::Advance);
        }
        Signal::None
    }
    pub fn update(&mut self) {
        let count = self.engine.node().text.graphemes(true).count() as f32;
        if self.view == View::Play
            && self.automatic
            && self.complete()
            && !self.audio.speaking()
            && self.line_started.elapsed().as_secs_f32() > count / self.speed + 1.8
        {
            self.perform(Action::Advance);
        }
        if self
            .toast
            .as_ref()
            .is_some_and(|(_, t)| t.elapsed() > Duration::from_secs(3))
        {
            self.toast = None;
        }
    }
    fn button(
        &mut self,
        f: &mut Frame,
        id: &str,
        label: &str,
        rect: Rect,
        action: Action,
        enabled: bool,
        large: bool,
    ) {
        let hover = enabled && contains(rect, self.cursor);
        if hover {
            f.rect(rect, [0.72, 0.50, 0.50, 0.20]);
            f.rect(
                [rect[0], rect[1] + rect[3] - 2., rect[2], 2.],
                [0.48, 0.16, 0.22, 0.8],
            );
        }
        f.text(
            id,
            label,
            [rect[0] + 12., rect[1] + 8., rect[2] - 18., rect[3] - 8.],
            if large { 26. } else { 18. },
            if !enabled {
                [137, 146, 143, 220]
            } else if hover {
                ROSE
            } else {
                INK
            },
        );
        if enabled {
            self.buttons.push(Button { rect, action });
        }
    }
    fn reading_button(&mut self, f: &mut Frame, id: &str, label: &str, rect: Rect, action: Action) {
        let hover = contains(rect, self.cursor);
        if hover {
            f.rect(rect, [0.56, 0.71, 0.92, 0.16]);
        }
        f.text(
            id,
            label,
            [rect[0] + 10., rect[1] + 5., rect[2] - 14., 29.],
            16.,
            if hover {
                [255, 255, 255, 255]
            } else {
                [190, 209, 236, 255]
            },
        );
        self.buttons.push(Button { rect, action });
    }

    fn draw_credit(&self, f: &mut Frame) {
        let Some(credit) = &self.engine.node().credit else {
            return;
        };
        let elapsed = self.credit_started.elapsed().as_secs_f32();
        let opacity = (elapsed / 0.7).min(1.) * ((11. - elapsed) / 1.5).clamp(0., 1.);
        if opacity <= 0. {
            return;
        }
        let (x, y) = if credit.right {
            (875., 290.)
        } else {
            (75., 50.)
        };
        let color = if self.displayed_scene == Scene::Snow {
            [61, 77, 103, (255. * opacity) as u8]
        } else {
            [245, 249, 255, (255. * opacity) as u8]
        };
        if self.displayed_scene != Scene::Snow {
            let shadow = [9, 22, 40, (210. * opacity) as u8];
            f.text(
                "credit_heading_shadow",
                &credit.heading,
                [x + 1., y + 1., 320., 35.],
                20.,
                shadow,
            );
            f.text(
                "credit_names_shadow",
                &credit.names,
                [x + 1., y + 46., 320., 160.],
                22.,
                shadow,
            );
        }
        f.text(
            "credit_heading",
            &credit.heading,
            [x, y, 320., 35.],
            20.,
            color,
        );
        f.rect(
            [x, y + 36., 300., 1.],
            [
                color[0] as f32 / 255.,
                color[1] as f32 / 255.,
                color[2] as f32 / 255.,
                opacity * 0.5,
            ],
        );
        f.text(
            "credit_names",
            &credit.names,
            [x, y + 45., 320., 160.],
            22.,
            color,
        );
    }

    pub fn frame(&mut self) -> Frame {
        let mut f = Frame::default();
        self.buttons.clear();
        if self.view == View::Title {
            draw_scene(&mut f, Scene::Hill, 1.);
        } else {
            let fade = (self.scene_started.elapsed().as_secs_f32() / 0.48).clamp(0., 1.);
            if fade < 1. {
                draw_scene(&mut f, self.previous_scene, 1.);
            }
            draw_scene(&mut f, self.displayed_scene, fade);
        }
        if self.view == View::Title {
            // A quiet reading surface on the sky; the landscape remains the hero.
            f.rect([58., 80., 470., 565.], [0.94, 0.94, 0.89, 0.91]);
            f.text("brand", "CLANNAD", [100., 112., 390., 90.], 54., INK);
            f.text("title", "春日坂道", [105., 205., 360., 72.], 44., INK);
            f.text("subtitle", "重制开场", [108., 287., 300., 35.], 19., MUTED);
            self.button(
                &mut f,
                "start",
                "开始故事",
                [100., 355., 350., 55.],
                Action::Start(false),
                true,
                true,
            );
            self.button(
                &mut f,
                "preview",
                "场景回看",
                [100., 418., 350., 55.],
                Action::Open(View::Scenes),
                true,
                true,
            );
            let has_save = self.slot(0).is_file();
            self.button(
                &mut f,
                "continue",
                "继续阅读",
                [100., 481., 350., 50.],
                Action::Continue,
                has_save,
                false,
            );
            self.button(
                &mut f,
                "settings",
                "设置",
                [100., 535., 155., 48.],
                Action::Open(View::Settings),
                true,
                false,
            );
            self.button(
                &mut f,
                "exit",
                "退出",
                [285., 535., 155., 48.],
                Action::Quit,
                true,
                false,
            );
            f.text(
                "hint",
                "沿着那条长长的坡道，再一次相遇。",
                [105., 605., 380., 32.],
                16.,
                MUTED,
            );
        } else {
            if self.view == View::Play && !self.hidden {
                self.draw_credit(&mut f);
                // Keep the original blue dialogue motif, with a quiet wide
                // reading band and a soft top edge instead of a solid box.
                f.vertical_gradient(
                    [0., 492., 1280., 36.],
                    [0.025, 0.065, 0.14, 0.],
                    [0.025, 0.065, 0.14, 0.86],
                );
                f.rect([0., 528., 1280., 192.], [0.025, 0.065, 0.14, 0.86]);
                f.rect([80., 528., 1120., 1.], [0.68, 0.79, 0.96, 0.28]);
                let node = self.engine.node();
                let has_name = !node.speaker.is_empty();
                if has_name {
                    f.rect([80., 486., 200., 38.], [0.04, 0.10, 0.21, 0.88]);
                    f.rect([80., 486., 3., 38.], [0.70, 0.82, 0.97, 0.9]);
                    f.text(
                        "speaker",
                        &node.speaker,
                        [101., 490., 168., 32.],
                        19.,
                        [223, 235, 255, 255],
                    );
                }
                let text = if self.complete() {
                    node.text.clone()
                } else {
                    node.text
                        .graphemes(true)
                        .take((self.line_started.elapsed().as_secs_f32() * self.speed) as usize)
                        .collect::<String>()
                };
                f.text(
                    "dialogue",
                    text,
                    [100., 551., 1080., 105.],
                    27.,
                    [242, 246, 254, 255],
                );
                f.text(
                    "continue_marker",
                    "◇",
                    [1183., 632., 30., 30.],
                    16.,
                    [191, 212, 244, 255],
                );
                let labels = [
                    ("history", "历史", Action::Open(View::History)),
                    ("replay", "重听", Action::Replay),
                    (
                        "auto",
                        if self.automatic {
                            "停止自动"
                        } else {
                            "自动"
                        },
                        Action::Auto,
                    ),
                    ("save", "存档", Action::Open(View::Save)),
                    ("load", "读取", Action::Open(View::Load)),
                    ("preferences", "设置", Action::Open(View::Settings)),
                    ("menu", "菜单", Action::Open(View::Pause)),
                ];
                f.rect([80., 671., 1120., 1.], [0.68, 0.79, 0.96, 0.15]);
                for (i, (id, label, action)) in labels.into_iter().enumerate() {
                    self.reading_button(
                        &mut f,
                        id,
                        label,
                        [466. + i as f32 * 103., 678., 99., 36.],
                        action,
                    );
                }
                f.text(
                    "chapter",
                    &self.engine.story.title,
                    [100., 683., 330., 28.],
                    15.,
                    [158, 184, 220, 255],
                );
            } else if self.view != View::Play {
                f.rect([0., 0., 1280., 720.], [0.02, 0.045, 0.055, 0.36]);
                f.rect([70., 55., 1140., 610.], [0.96, 0.95, 0.91, 0.98]);
                let heading = match self.view {
                    View::Pause => "暂停片刻",
                    View::Save => "保存故事",
                    View::Load => "回到故事里",
                    View::History => "沿途的话语",
                    View::Settings => "按你的节奏阅读",
                    View::Scenes => "开场场景",
                    View::End => "初遇",
                    _ => "",
                };
                f.text("panel_heading", heading, [110., 85., 880., 70.], 35., INK);
                self.button(
                    &mut f,
                    "back",
                    "返回",
                    [1075., 88., 95., 45.],
                    Action::Back,
                    true,
                    false,
                );
                f.rect([110., 160., 1050., 1.], [0.49, 0.54, 0.49, 0.3]);
                match self.view {
                    View::Pause => {
                        for (i, (label, action)) in [
                            ("继续阅读", Action::Back),
                            ("保存故事", Action::Open(View::Save)),
                            ("读取存档", Action::Open(View::Load)),
                            ("历史记录", Action::Open(View::History)),
                            ("场景回看", Action::Open(View::Scenes)),
                            ("返回标题", Action::Open(View::Title)),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            self.button(
                                &mut f,
                                &format!("pause{i}"),
                                label,
                                [115., 195. + i as f32 * 65., 400., 55.],
                                action,
                                true,
                                true,
                            );
                        }
                        f.text("keys","空格 / 点击　推进对话\n← / 退格　回看上一句\nF5 / F9　快速存档与读取\nH　隐藏对话框\nF11　切换全屏",[665.,215.,450.,340.],23.,MUTED);
                    }
                    View::Save | View::Load => {
                        for slot in 1..=6 {
                            let x = 110. + ((slot - 1) % 3) as f32 * 357.;
                            let y = 192. + ((slot - 1) / 3) as f32 * 196.;
                            let rect = [x, y, 335., 170.];
                            f.rect(rect, [0.84, 0.87, 0.80, 0.65]);
                            let snap = persistence::read_snapshot(&self.slot(slot)).ok();
                            let name = snap
                                .as_ref()
                                .map(|s| s.node_id.as_str())
                                .unwrap_or("空白存档");
                            let preview = snap
                                .as_ref()
                                .and_then(|s| {
                                    self.engine.story.nodes.iter().find(|n| n.id == s.node_id)
                                })
                                .map(|n| n.text.as_str())
                                .unwrap_or("这段旅程，等待你留下记录。");
                            f.text(
                                format!("slot_{slot}_name"),
                                if snap.is_some() {
                                    format!("存档 {slot}")
                                } else {
                                    format!("空白 {slot}")
                                },
                                [x + 20., y + 12., 295., 35.],
                                21.,
                                INK,
                            );
                            f.text(
                                format!("slot_{slot}_body"),
                                preview,
                                [x + 20., y + 55., 295., 80.],
                                18.,
                                MUTED,
                            );
                            let _ = name;
                            let action = if self.view == View::Save {
                                Action::Save(slot)
                            } else {
                                Action::Load(slot)
                            };
                            self.button(
                                &mut f,
                                &format!("slot_{slot}_action"),
                                if self.view == View::Save {
                                    "保存到这里"
                                } else {
                                    "读取"
                                },
                                [x + 17., y + 126., 290., 42.],
                                action,
                                self.view == View::Save || snap.is_some(),
                                false,
                            );
                        }
                    }
                    View::History => {
                        let history: Vec<_> = self
                            .engine
                            .history_nodes()
                            .rev()
                            .skip(self.history_offset)
                            .take(5)
                            .cloned()
                            .collect();
                        if history.is_empty() {
                            f.text(
                                "empty_history",
                                "故事开始后，对话会留在这里。",
                                [115., 210., 980., 60.],
                                25.,
                                MUTED,
                            );
                        }
                        for (i, node) in history.into_iter().rev().enumerate() {
                            let y = 190. + i as f32 * 81.;
                            f.text(
                                format!("history_name{i}"),
                                if node.speaker.is_empty() {
                                    "旁白".into()
                                } else {
                                    node.speaker
                                },
                                [115., y, 100., 40.],
                                18.,
                                ROSE,
                            );
                            f.text(
                                format!("history_text{i}"),
                                node.text,
                                [235., y, 900., 77.],
                                20.,
                                INK,
                            );
                        }
                        self.button(
                            &mut f,
                            "history_older",
                            "较早的话语",
                            [750., 610., 190., 42.],
                            Action::Scroll(5),
                            true,
                            false,
                        );
                        self.button(
                            &mut f,
                            "history_newer",
                            "较近的话语",
                            [965., 610., 190., 42.],
                            Action::Scroll(-5),
                            true,
                            false,
                        );
                    }
                    View::Scenes => {
                        for (i, (_, label, id)) in OPENING_SHOTS.iter().enumerate() {
                            let x = if i % 2 == 0 { 145. } else { 670. };
                            let y = 195. + (i / 2) as f32 * 100.;
                            let rect = [x, y, 455., 74.];
                            let hover = contains(rect, self.cursor);
                            f.rect(rect, [0.19, 0.32, 0.48, if hover { 0.16 } else { 0.07 }]);
                            let scene = self
                                .engine
                                .story
                                .nodes
                                .iter()
                                .find(|node| node.id == *id)
                                .expect("opening shot entry")
                                .scene;
                            f.image(
                                [x + 10., y + 10., 96., 54.],
                                crate::render::scene_texture(scene),
                                1.,
                            );
                            f.text(
                                format!("shot{i}"),
                                *label,
                                [x + 125., y + 20., 320., 44.],
                                24.,
                                INK,
                            );
                            self.buttons.push(Button {
                                rect,
                                action: Action::Jump((*id).into()),
                            });
                        }
                    }
                    View::Settings => {
                        for (i, (label, value, minus, plus)) in [
                            (
                                "文字速度",
                                format!("{} 字 / 秒", self.speed as i32),
                                Action::Speed(-5.),
                                Action::Speed(5.),
                            ),
                            (
                                "背景音乐",
                                format!("{}%", (self.audio.music_volume * 100.).round() as i32),
                                Action::Music(-0.1),
                                Action::Music(0.1),
                            ),
                            (
                                "角色配音",
                                format!("{}%", (self.audio.voice_volume * 100.).round() as i32),
                                Action::Voice(-0.1),
                                Action::Voice(0.1),
                            ),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let y = 210. + i as f32 * 115.;
                            f.text(
                                format!("pref_label{i}"),
                                label,
                                [120., y, 360., 50.],
                                27.,
                                INK,
                            );
                            f.text(
                                format!("pref_value{i}"),
                                value,
                                [630., y + 4., 250., 45.],
                                23.,
                                MUTED,
                            );
                            self.button(
                                &mut f,
                                &format!("minus{i}"),
                                "－",
                                [535., y - 2., 65., 48.],
                                minus,
                                true,
                                true,
                            );
                            self.button(
                                &mut f,
                                &format!("plus{i}"),
                                "＋",
                                [930., y - 2., 65., 48.],
                                plus,
                                true,
                                true,
                            );
                        }
                        self.button(
                            &mut f,
                            "fullscreen",
                            "切换全屏",
                            [115., 565., 290., 55.],
                            Action::Fullscreen,
                            true,
                            false,
                        );
                    }
                    View::End => {
                        f.text(
                            "end_note",
                            "初遇的开场片段，到这里暂告一段落。",
                            [280., 245., 850., 80.],
                            30.,
                            INK,
                        );
                        self.button(
                            &mut f,
                            "again",
                            "重温相遇",
                            [300., 405., 300., 65.],
                            Action::Start(true),
                            true,
                            true,
                        );
                        self.button(
                            &mut f,
                            "end_title",
                            "返回标题",
                            [700., 405., 300., 65.],
                            Action::Open(View::Title),
                            true,
                            true,
                        );
                    }
                    _ => {}
                }
            }
        }
        if self.view == View::Play && self.complete() && !self.engine.node().choices.is_empty() {
            let choices = self.engine.node().choices.clone();
            for (i, choice) in choices.into_iter().enumerate() {
                let rect = [330., 240. + i as f32 * 65., 620., 55.];
                f.rect(rect, [0.95, 0.94, 0.89, 0.98]);
                self.button(
                    &mut f,
                    &format!("choice{i}"),
                    &choice.text,
                    rect,
                    Action::Choice(i),
                    true,
                    false,
                );
            }
        }
        if let Some((message, _)) = &self.toast {
            f.rect([350., 30., 580., 50.], [0.96, 0.95, 0.91, 0.98]);
            f.text("toast", message, [370., 39., 540., 40.], 20., INK);
        }
        f
    }
}
fn contains(r: Rect, p: (f32, f32)) -> bool {
    p.0 >= r[0] && p.0 <= r[0] + r[2] && p.1 >= r[1] && p.1 <= r[1] + r[3]
}

fn draw_scene(f: &mut Frame, scene: Scene, alpha: f32) {
    if scene == Scene::Black {
        f.rect([0., 0., 1280., 720.], [0.008, 0.014, 0.025, alpha]);
    } else {
        f.image(
            [0., 0., 1280., 720.],
            crate::render::scene_texture(scene),
            alpha,
        );
    }
}
