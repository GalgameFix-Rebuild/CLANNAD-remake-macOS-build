//! Native counterpart of the approved bookmark-card preview.
use crate::{
    audio::setup::{self, Event, Job, LABELS, Progress, Verified},
    render::{Frame, Rect, TITLE_BACKGROUND_TEXTURE, TextStyle},
};
use std::{path::PathBuf, time::Instant};
use unicode_segmentation::UnicodeSegmentation;
use winit::keyboard::{Key, ModifiersState, NamedKey};

const INPUT: Rect = [298., 220., 575., 56.];
const ACCENT: [u8; 4] = [56, 98, 73, 255];
const INK: [u8; 4] = [45, 66, 55, 255];
const MUTED: [u8; 4] = [104, 118, 107, 255];
#[derive(Clone, Copy, PartialEq, Debug)]
enum Control {
    Input,
    Choose,
    Auto,
    Import,
    Help,
    Details,
    Quit,
    Check,
    Cancel,
    Candidate(usize),
}

const FOCUS: [Control; 8] = [
    Control::Input,
    Control::Choose,
    Control::Auto,
    Control::Import,
    Control::Help,
    Control::Details,
    Control::Quit,
    Control::Check,
];
const CARD_HEIGHT: f32 = 452.;

pub struct State {
    path: String,
    caret: usize,
    anchor: Option<usize>,
    preedit: String,
    focus: usize,
    window_focused: bool,
    modifiers: ModifiersState,
    pointer: (f32, f32),
    pressed: Option<Control>,
    buttons: Vec<(Control, Rect)>,
    window: Option<std::sync::Arc<winit::window::Window>>,
    help: bool,
    help_amount: f32,
    details: bool,
    scroll: f32,
    started: Instant,
    tick: Instant,
    progress: Progress,
    busy: bool,
    searching: bool,
    worker: Option<Job>,
    picker: Option<Job>,
    config: PathBuf,
    force: bool,
    import_audio: bool,
    previous_import: Option<PathBuf>,
    candidates: Vec<PathBuf>,
    candidate_scroll: usize,
    pub warning: Option<String>,
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    clipboard: Option<arboard::Clipboard>,
}
impl State {
    pub fn recover(config: PathBuf, force: bool, error: String) -> Self {
        let mut state = Self::new(config, None, force, true);
        state.force = force;
        state.progress.message = "音频来源已失效，剧情已暂停，请重新检查或选择目录。".into();
        state.progress.errors.push(error);
        state
    }
    pub fn new(config: PathBuf, directory: Option<PathBuf>, force: bool, show: bool) -> Self {
        let (saved, warning) = match setup::remembered(&config) {
            Ok(path) => (path, None),
            Err(e) => (None, Some(format!("原版位置记录无法读取：{e}"))),
        };
        let resume =
            !show && directory.is_none() && saved.as_ref().is_some_and(|s| s.import_requested);
        let directory = directory.or_else(|| {
            let selected = saved.map(|s| s.original_directory);
            if resume && selected.as_ref().is_some_and(|p| !p.is_dir()) {
                setup::startup_directory(None).or(selected)
            } else {
                setup::startup_directory(selected)
            }
        });
        let previous_import = if resume {
            setup::startup_directory(None).filter(|p| Some(p) != directory.as_ref())
        } else {
            None
        };
        let path = directory
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut state = Self {
            caret: path.len(),
            path,
            anchor: None,
            preedit: String::new(),
            focus: 0,
            window_focused: true,
            modifiers: ModifiersState::empty(),
            pointer: (-1., -1.),
            pressed: None,
            buttons: Vec::new(),
            window: None,
            help: false,
            help_amount: 0.,
            details: false,
            scroll: 0.,
            started: Instant::now(),
            tick: Instant::now(),
            progress: Progress::default(),
            busy: false,
            searching: false,
            worker: None,
            picker: None,
            config,
            force: force || show,
            import_audio: resume,
            previous_import,
            candidates: Vec::new(),
            candidate_scroll: 0,
            warning,
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            clipboard: None,
        };
        if show {
            setup::clean_interrupted_import();
        } else {
            state.start(directory);
        }
        state
    }
    fn start(&mut self, root: Option<PathBuf>) {
        self.worker = Some(setup::check(
            root,
            self.force,
            self.import_audio,
            Some(&self.config),
        ));
        self.busy = true;
        self.searching = false;
        self.progress = Progress {
            message: "正在检查音频资源…".into(),
            ..Default::default()
        };
        self.details = false;
        self.candidates.clear();
        self.scroll = 0.;
        self.preedit.clear();
    }
    fn changed(&mut self) {
        self.previous_import = None;
        self.worker = None;
        self.busy = false;
        self.searching = false;
        self.progress = Progress::default();
        self.details = false;
        self.candidates.clear();
    }
    pub(crate) fn selected_directory(&self) -> Option<&std::path::Path> {
        (!self.path.is_empty()).then(|| std::path::Path::new(&self.path))
    }

    pub fn check_path(&mut self) {
        match setup::normalize_path(&self.path) {
            Ok(root) => {
                self.path = root.to_string_lossy().into_owned();
                self.caret = self.path.len();
                self.anchor = None;
                self.start(Some(root));
            }
            Err(error) => {
                self.progress.message = error;
                self.progress.errors.clear();
            }
        }
    }
    pub fn set_window(&mut self, window: std::sync::Arc<winit::window::Window>) {
        self.window = Some(window);
    }
    pub fn checking(&self) -> bool {
        self.busy
    }
    pub fn failed(&self) -> bool {
        !self.busy && !self.progress.errors.is_empty()
    }
    pub fn set_input(&mut self, value: String) {
        self.path = value;
        self.caret = self.path.len();
        self.anchor = None;
        self.preedit.clear();
        self.changed();
    }
    pub fn poll(&mut self) -> Option<Verified> {
        let dt = self.tick.elapsed().as_secs_f32().min(0.1);
        self.tick = Instant::now();
        let target = if self.help { 1. } else { 0. };
        self.help_amount += (target - self.help_amount).clamp(-dt / 0.24, dt / 0.24);
        let events: Vec<_> = self
            .worker
            .as_ref()
            .map(|j| j.receiver.try_iter().collect())
            .unwrap_or_default();
        for event in events {
            match event {
                Event::Progress(progress) => self.progress = progress,
                Event::Finished(result) => {
                    self.worker = None;
                    self.busy = false;
                    match result {
                        Ok(verified) => {
                            if let Some(root) = &verified.root {
                                if let Err(error) =
                                    setup::remember(&self.config, root, verified.will_import())
                                {
                                    self.warning = Some(format!(
                                        "本次可正常使用，但原版位置未能保存：{error}"
                                    ));
                                }
                            }
                            return Some(verified);
                        }
                        Err(progress) => {
                            if let Some(previous) = self.previous_import.take() {
                                self.set_input(previous.to_string_lossy().into_owned());
                                self.import_audio = false;
                                self.start(Some(previous));
                                continue;
                            }
                            self.progress = progress;
                            self.scroll = 0.;
                        }
                    }
                }
                Event::Found(result) => {
                    self.worker = None;
                    self.busy = false;
                    self.searching = false;
                    match result {
                        Ok(mut paths) if paths.len() == 1 => {
                            let root = paths.remove(0);
                            self.set_input(root.to_string_lossy().into_owned());
                            self.start(Some(root));
                        }
                        Ok(paths) if paths.is_empty() => {
                            self.progress.message =
                                "未在 Steam 安装记录中找到《CLANNAD》，请手动指定目录。".into()
                        }
                        Ok(paths) => {
                            self.candidates = paths;
                            self.candidate_scroll = 0;
                            self.progress.message = "找到多个安装位置，请选择要使用的一份。".into();
                        }
                        Err(error) => {
                            self.progress.message =
                                format!("自动查找未完成：{error} 请手动选择目录。")
                        }
                    }
                }
                Event::Picked(_) => {}
            }
        }
        let picked: Vec<_> = self
            .picker
            .as_ref()
            .map(|j| j.receiver.try_iter().collect())
            .unwrap_or_default();
        for event in picked {
            if let Event::Picked(result) = event {
                self.picker = None;
                match result {
                    Ok(Some(root)) => {
                        self.set_input(root.to_string_lossy().into_owned());
                        self.start(Some(root));
                    }
                    Ok(None) => {}
                    Err(error) => self.progress.message = error,
                }
            }
        }
        None
    }
    pub fn focused(&mut self, focused: bool) {
        self.window_focused = focused;
        if !focused {
            self.preedit.clear();
            self.modifiers = ModifiersState::empty();
        }
    }
    pub fn modifiers(&mut self, modifiers: ModifiersState) {
        self.modifiers = modifiers;
    }
    pub fn text_rect(&self) -> Option<Rect> {
        (self.focus == 0 && self.window_focused).then_some([
            INPUT[0],
            INPUT[1] - self.scroll,
            INPUT[2],
            INPUT[3],
        ])
    }
    pub fn preedit(&mut self, text: String) {
        self.preedit = text;
    }
    pub fn pointer(&mut self, point: (f32, f32)) {
        self.pointer = point;
    }
    fn hit(&self) -> Option<Control> {
        self.buttons
            .iter()
            .rev()
            .find(|(_, r)| contains(*r, self.pointer))
            .map(|(c, _)| *c)
    }
    pub fn input_hover(&self) -> bool {
        self.hit() == Some(Control::Input)
    }
    pub fn button_hover(&self) -> bool {
        self.hit().is_some()
    }
    pub fn mouse_down(&mut self) {
        self.pressed = self.hit();
    }
    pub fn mouse_up(&mut self) -> bool {
        let hit = self.hit();
        if self.pressed.take() != hit {
            return false;
        }
        if let Some(control) = hit {
            return self.activate(control);
        }
        false
    }
    fn activate(&mut self, control: Control) -> bool {
        match control {
            Control::Input => {
                self.focus = 0;
                self.caret = self.path.len();
                self.anchor = None;
            }
            Control::Choose => {
                if self.picker.is_none() {
                    if self.busy {
                        self.worker = None;
                        self.busy = false;
                        self.searching = false;
                        self.progress = Progress {
                            message: "检查已取消。".into(),
                            ..Default::default()
                        };
                    }
                    self.picker = Some(setup::choose_directory(
                        setup::normalize_path(&self.path).ok(),
                        self.window.clone(),
                    ));
                }
            }
            Control::Auto => {
                self.worker = Some(setup::find_steam());
                self.busy = true;
                self.searching = true;
                self.details = false;
                self.candidates.clear();
                self.progress = Progress {
                    message: "正在查找 Steam 安装位置…".into(),
                    ..Default::default()
                };
            }
            Control::Import if !self.busy => {
                self.focus = FOCUS
                    .iter()
                    .position(|item| *item == Control::Import)
                    .unwrap();
                self.import_audio = !self.import_audio;
            }
            Control::Help => self.help = !self.help,
            Control::Details => {
                self.details = !self.details;
                self.scroll = 0.;
            }
            Control::Quit => {
                self.worker = None;
                self.picker = None;
                return true;
            }
            Control::Check if !self.busy => self.check_path(),
            Control::Cancel => {
                self.worker = None;
                self.busy = false;
                self.searching = false;
                self.progress = Progress {
                    message: "检查已取消。".into(),
                    ..Default::default()
                };
            }
            Control::Candidate(index) => {
                if let Some(root) = self.candidates.get(index).cloned() {
                    self.set_input(root.to_string_lossy().into_owned());
                    self.start(Some(root));
                }
            }
            _ => {}
        }
        false
    }
    fn selection(&self) -> Option<std::ops::Range<usize>> {
        self.anchor
            .filter(|a| *a != self.caret)
            .map(|a| a.min(self.caret)..a.max(self.caret))
    }
    fn erase_selection(&mut self) -> bool {
        if let Some(range) = self.selection() {
            self.caret = range.start;
            self.path.replace_range(range, "");
            self.anchor = None;
            true
        } else {
            self.anchor = None;
            false
        }
    }
    pub fn insert(&mut self, text: &str) {
        if self.focus != 0 {
            return;
        }
        let text: String = text.chars().filter(|c| !c.is_control()).collect();
        let selected = self.selection().map_or(0, |r| r.len());
        if self.path.len() - selected + text.len() > 16_384 {
            self.progress.message = "路径过长，请重新选择目录。".into();
            return;
        }
        self.erase_selection();
        self.path.insert_str(self.caret, &text);
        self.caret += text.len();
        self.preedit.clear();
        self.changed();
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn clipboard(&mut self, write: Option<String>) -> Result<String, String> {
        if self.clipboard.is_none() {
            self.clipboard = Some(arboard::Clipboard::new().map_err(|e| e.to_string())?);
        }
        let clipboard = self.clipboard.as_mut().unwrap();
        if let Some(text) = write {
            clipboard.set_text(text).map_err(|e| e.to_string())?;
            Ok(String::new())
        } else {
            clipboard.get_text().map_err(|e| e.to_string())
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    fn clipboard(&mut self, _write: Option<String>) -> Result<String, String> {
        Err("当前平台的剪贴板尚未接入。".into())
    }
    pub fn key(&mut self, key: &Key) -> bool {
        if matches!(key, Key::Named(NamedKey::Tab)) {
            self.focus = (self.focus
                + if self.modifiers.shift_key() {
                    FOCUS.len() - 1
                } else {
                    1
                })
                % FOCUS.len();
            self.preedit.clear();
            return false;
        }
        if matches!(key, Key::Named(NamedKey::Escape)) {
            if self.busy {
                return self.activate(Control::Cancel);
            }
            self.preedit.clear();
            return false;
        }
        if !self.preedit.is_empty() {
            return false;
        }
        if matches!(key, Key::Named(NamedKey::Enter)) {
            let control = match FOCUS[self.focus] {
                Control::Input => Control::Check,
                Control::Check if self.busy => Control::Cancel,
                control => control,
            };
            return self.activate(control);
        }
        if FOCUS[self.focus] == Control::Import
            && (matches!(key, Key::Named(NamedKey::Space))
                || matches!(key, Key::Character(c) if c == " "))
        {
            return self.activate(Control::Import);
        }
        if self.focus != 0 {
            return false;
        }
        let shortcut = self.modifiers.control_key() || self.modifiers.super_key();
        if let Key::Character(text) = key {
            if shortcut {
                match text.to_lowercase().as_str() {
                    "a" => {
                        self.anchor = Some(0);
                        self.caret = self.path.len();
                    }
                    "v" => match self.clipboard(None) {
                        Ok(text) => self.insert(&text),
                        Err(_) => {
                            self.progress.message =
                                "暂时无法读取剪贴板，请手动输入或选择文件夹。".into()
                        }
                    },
                    "c" | "x" => {
                        if let Some(range) = self.selection() {
                            let value = self.path[range].to_string();
                            if self.clipboard(Some(value)).is_ok() && text.eq_ignore_ascii_case("x")
                            {
                                self.erase_selection();
                                self.changed();
                            }
                        }
                    }
                    _ => {}
                }
            } else if !self.modifiers.alt_key() {
                self.insert(text);
            }
            return false;
        }
        let old = self.caret;
        let previous = || {
            self.path[..old]
                .grapheme_indices(true)
                .next_back()
                .map_or(0, |(i, _)| i)
        };
        let next = || {
            self.path[old..]
                .graphemes(true)
                .next()
                .map_or(old, |g| old + g.len())
        };
        match key {
            Key::Named(
                NamedKey::ArrowLeft | NamedKey::ArrowRight | NamedKey::Home | NamedKey::End,
            ) => {
                let target = match key {
                    Key::Named(NamedKey::Home) => 0,
                    Key::Named(NamedKey::End) => self.path.len(),
                    Key::Named(NamedKey::ArrowLeft) => previous(),
                    _ => next(),
                };
                if self.modifiers.shift_key() {
                    self.anchor.get_or_insert(old);
                } else {
                    self.anchor = None;
                }
                self.caret = target;
            }
            Key::Named(NamedKey::Backspace | NamedKey::Delete) => {
                let range = self.selection().unwrap_or_else(|| {
                    if matches!(key, Key::Named(NamedKey::Backspace)) {
                        previous()..old
                    } else {
                        old..next()
                    }
                });
                self.caret = range.start;
                self.path.replace_range(range, "");
                self.anchor = None;
                self.changed();
            }
            Key::Named(NamedKey::Insert) if self.modifiers.shift_key() => {
                if let Ok(text) = self.clipboard(None) {
                    self.insert(&text);
                }
            }
            _ => {}
        }
        false
    }
    pub fn wheel(&mut self, delta: f32) {
        if !self.candidates.is_empty() {
            self.candidate_scroll = (self.candidate_scroll as i32 - delta.signum() as i32)
                .clamp(0, self.candidates.len().saturating_sub(4) as i32)
                as usize;
        } else {
            self.scroll = (self.scroll - delta * 30.).clamp(0., self.max_scroll());
        }
    }
    fn directory_check_total(&self) -> usize {
        if self.path.is_empty() {
            return 0;
        }
        self.progress.total.iter().sum()
    }
    fn feedback_height(&self) -> f32 {
        if self.directory_check_total() > 0 {
            174.
        } else if !self.progress.message.is_empty() {
            48.
        } else {
            0.
        }
    }
    fn extra_height(&self) -> f32 {
        let details_button = if self.progress.errors.is_empty() {
            0.
        } else {
            34.
        };
        let candidates = self.candidates.len().min(4) as f32 * 34.;
        let help = if self.busy {
            0.
        } else {
            self.help_amount * 218.
        };
        let details = if self.details {
            self.progress.errors.len().min(128) as f32 * 42. + 12.
        } else {
            0.
        };
        self.feedback_height() + details_button + candidates + help + details
    }
    fn max_scroll(&self) -> f32 {
        (64. + CARD_HEIGHT + self.extra_height() - 690.).max(0.)
    }
    pub fn frame(&mut self, hd: bool, title: Option<Frame>) -> Frame {
        self.scroll = self.scroll.min(self.max_scroll());
        let offset = self.scroll;
        let y = 64. - offset;
        let height = CARD_HEIGHT + self.extra_height();
        let mut frame = title.unwrap_or_else(|| {
            let mut background = Frame {
                hd_art: hd,
                ..Frame::default()
            };
            background.image([0., 0., 1280., 720.], TITLE_BACKGROUND_TEXTURE, 1.);
            background
        });
        frame.begin_overlay();
        frame.rect([0., 0., 1280., 720.], [0.07, 0.20, 0.16, 0.06]);
        // A few translucent expanded rectangles give the card its quiet paper shadow.
        for (spread, alpha) in [(18., 0.018), (12., 0.025), (7., 0.035), (3., 0.045)] {
            frame.rect(
                [
                    230. - spread,
                    y + 8. - spread,
                    820. + spread * 2.,
                    height + spread * 2.,
                ],
                [0.12, 0.22, 0.17, alpha],
            );
            frame.quads.last_mut().unwrap().rounding = [3. + spread, 0.];
        }
        frame.rect([230., y, 820., height], [1., 1., 1., 1.]);
        frame.quads.last_mut().unwrap().rounding = [3., 0.];
        // The notch is drawn in the card's white, with no image or duplicated asset.
        frame.rect([256., y - 9., 22., 65.], [0.247, 0.424, 0.318, 1.]);
        frame.rect([259.2, y + 49., 15.6, 15.6], [1., 1., 1., 1.]);
        let notch = frame.quads.last_mut().unwrap();
        notch.rotation = std::f32::consts::FRAC_PI_4;
        notch.pivot = [267., y + 56.8];
        text(
            &mut frame,
            "audio-setup-heading",
            "请选择原版游戏安装目录",
            [298., y + 31., 710., 47.],
            29.,
            INK,
            true,
        );
        frame.text(
            "audio-setup-intro",
            "首次启动remake，请指定《CLANNAD》原版游戏安装目录",
            [298., y + 86., 712., 30.],
            16.,
            MUTED,
        );
        self.buttons.clear();
        frame.text(
            "audio-setup-label",
            "原版游戏位置",
            [298., y + 127., 180., 27.],
            14.,
            INK,
        );
        self.button(
            &mut frame,
            Control::Auto,
            [929., y + 122., 82., 30.],
            "自动查找",
            false,
            !self.busy,
        );
        let input = [INPUT[0], INPUT[1] - offset, INPUT[2], INPUT[3]];
        frame.rect([298., y + 156., 714., 56.], [0.973, 0.980, 0.965, 1.]);
        outline(
            &mut frame,
            [298., y + 156., 714., 56.],
            if self.focus == 0 {
                ACCENT
            } else {
                [205, 217, 202, 255]
            },
        );
        self.buttons.push((Control::Input, input));
        self.draw_input(&mut frame, input);
        frame.rect([873., y + 157., 138., 54.], [0.937, 0.957, 0.922, 1.]);
        self.button(
            &mut frame,
            Control::Choose,
            [873., y + 156., 139., 56.],
            "选择文件夹",
            false,
            self.picker.is_none(),
        );
        let toggle = [298., y + 223., 140., 31.];
        let square = [300., y + 231., 16., 16.];
        if !self.busy {
            self.buttons.push((Control::Import, toggle));
            if FOCUS[self.focus] == Control::Import {
                outline(&mut frame, toggle, ACCENT);
            }
        }
        outline(&mut frame, square, ACCENT);
        if self.import_audio {
            frame.rect(square, [0.22, 0.38, 0.29, 1.]);
            for (x, dy, length, angle) in [(303., 9., 5., 0.78), (306., 11., 10., -0.86)] {
                let cy = square[1] + dy;
                frame.rect([x, cy - 1., length, 2.], [1.; 4]);
                let stroke = frame.quads.last_mut().unwrap();
                stroke.rotation = angle;
                stroke.pivot = [x, cy];
            }
        }
        text(
            &mut frame,
            "audio-setup-import",
            "游戏资源加速",
            [327., y + 226., 180., 27.],
            16.,
            INK,
            false,
        );
        frame.text(
            "audio-setup-import-description",
            "默认从原版目录读取资源。勾选后，进入游戏时会在后台将remake必要的资源复制到remake目录。",
            [298., y + 260., 714., 24.],
            14.,
            MUTED,
        );
        frame.text(
            "audio-setup-import-space",
            "导入会额外占用磁盘空间。不勾选也能正常游戏。",
            [298., y + 283., 714., 24.],
            14.,
            MUTED,
        );
        let mut section_y = y + 324.;
        if !self.progress.message.is_empty() {
            frame.text(
                "audio-setup-status",
                &self.progress.message,
                [298., section_y, 714., 45.],
                15.,
                if self.progress.errors.is_empty() {
                    INK
                } else {
                    [128, 85, 46, 255]
                },
            );
        }
        let total = self.directory_check_total();
        if total > 0 {
            let done: usize = self.progress.done.iter().sum();
            frame.rect([298., section_y + 49., 714., 3.], [0.88, 0.92, 0.87, 1.]);
            frame.rect(
                [298., section_y + 49., 714. * done as f32 / total as f32, 3.],
                [0.25, 0.47, 0.34, 1.],
            );
            for (index, label) in LABELS.iter().enumerate() {
                let row = section_y + 60. + index as f32 * 22.;
                frame.text(
                    format!("audio-setup-group-{index}"),
                    *label,
                    [298., row, 220., 24.],
                    14.,
                    MUTED,
                );
                let value = if self.progress.total[index] > 0
                    && self.progress.done[index] == self.progress.total[index]
                {
                    "通过".into()
                } else if self.progress.active == Some(index) && self.busy {
                    format!(
                        "正在检查 {}/{}",
                        self.progress.done[index], self.progress.total[index]
                    )
                } else if !self.busy && self.progress.total[index] > self.progress.done[index] {
                    format!(
                        "尚缺 {} 项",
                        self.progress.total[index] - self.progress.done[index]
                    )
                } else {
                    "等待检查".into()
                };
                text(
                    &mut frame,
                    &format!("audio-setup-result-{index}"),
                    &value,
                    [722., row, 290., 24.],
                    14.,
                    MUTED,
                    false,
                );
                frame.text.last_mut().unwrap().style.right_aligned = true;
            }
        }
        section_y += self.feedback_height();
        if !self.progress.errors.is_empty() {
            self.button(
                &mut frame,
                Control::Details,
                [298., section_y, 180., 28.],
                if self.details {
                    "收起检测详情"
                } else {
                    "查看检测详情"
                },
                false,
                true,
            );
            section_y += 34.;
        }
        for index in self.candidate_scroll..(self.candidate_scroll + 4).min(self.candidates.len()) {
            let path = self.candidates[index].to_string_lossy().into_owned();
            self.button(
                &mut frame,
                Control::Candidate(index),
                [298., section_y, 714., 34.],
                &path,
                false,
                true,
            );
            section_y += 34.;
        }
        if self.details {
            for (index, error) in self.progress.errors.iter().enumerate() {
                frame.text(
                    format!("audio-setup-error-{index}"),
                    error,
                    [298., section_y, 714., 42.],
                    13.,
                    [128, 85, 46, 255],
                );
                section_y += 42.;
            }
            section_y += 12.;
        }
        if !self.busy {
            self.button(
                &mut frame,
                Control::Help,
                [298., section_y, 714., 30.],
                "不知道该选择哪个文件夹？",
                false,
                true,
            );
            frame.icon(
                [990., section_y + 9., 12., 12.],
                crate::render::UiIcon::ChevronDown,
                [0.22, 0.38, 0.29, 1.],
            );
            if self.help {
                let chevron = frame.quads.last_mut().unwrap();
                chevron.rotation = std::f32::consts::PI;
                chevron.pivot = [996., section_y + 15.];
            }
            let reveal = [298., section_y + 36., 714., self.help_amount * 208.];
            if self.help_amount > 0. {
                let lines = [
                    "通过 Steam 安装的原版游戏，可以这样找到：",
                    "1. 打开 Steam，在「库」中找到《CLANNAD》。",
                    "2. 右键点击游戏，选择「管理」中的「浏览本地文件」，打开安装目录。",
                    "3. 回到这里点击「选择文件夹」，选择刚才打开的同一个目录。",
                    "尚未安装原版，请先在 Steam 中完成安装；其他来源请选择原版游戏程序所在目录。",
                    "目前支持官方中文版。",
                ];
                for (index, line) in lines.iter().enumerate() {
                    frame.text(
                        format!("audio-setup-help-{index}"),
                        *line,
                        [314., section_y + 43. + index as f32 * 30., 698., 28.],
                        14.,
                        MUTED,
                    );
                    frame.text.last_mut().unwrap().clip = Some(reveal);
                }
            }
        }
        let footer = y + height - 66.;
        frame.rect([298., footer - 10., 714., 1.], [0.87, 0.90, 0.86, 1.]);
        frame.text(
            "audio-setup-remember",
            if self.import_audio {
                "核验通过后即可游玩，资源将在后台复制。"
            } else {
                "通过后自动记住此位置，下次启动无需重复选择。"
            },
            [298., footer + 10., if self.busy { 380. } else { 435. }, 28.],
            14.,
            MUTED,
        );
        if self.busy {
            self.button(
                &mut frame,
                Control::Quit,
                [700., footer, 75., 44.],
                "退出游戏",
                false,
                true,
            );
            self.button(
                &mut frame,
                Control::Cancel,
                [782., footer, 90., 44.],
                "取消检查",
                false,
                true,
            );
            self.button(
                &mut frame,
                Control::Check,
                [884., footer, 128., 44.],
                "正在检查…",
                true,
                false,
            );
        } else {
            self.button(
                &mut frame,
                Control::Quit,
                [752., footer, 83., 44.],
                "退出游戏",
                false,
                true,
            );
            self.button(
                &mut frame,
                Control::Check,
                [862., footer, 150., 44.],
                "检查目录",
                true,
                !self.path.trim().is_empty() && self.picker.is_none(),
            );
        }
        frame
    }
    fn button(
        &mut self,
        frame: &mut Frame,
        control: Control,
        rect: Rect,
        label: &str,
        solid: bool,
        enabled: bool,
    ) {
        if enabled {
            self.buttons.push((control, rect));
        }
        let hover = enabled && contains(rect, self.pointer);
        if solid {
            frame.rect(
                rect,
                if enabled {
                    [0.22, 0.38, 0.29, 1.]
                } else {
                    [0.93, 0.95, 0.92, 1.]
                },
            );
            frame.quads.last_mut().unwrap().rounding = [2., 0.];
        } else if hover {
            frame.rect(rect, [0.22, 0.38, 0.29, 0.055]);
        }
        text(
            frame,
            &format!("audio-setup-button-{control:?}"),
            label,
            [
                rect[0] + 6.,
                rect[1] + (rect[3] - 24.) / 2.,
                rect[2] - 12.,
                24.,
            ],
            15.,
            if !enabled {
                [138, 152, 134, 255]
            } else if solid {
                [255; 4]
            } else {
                ACCENT
            },
            false,
        );
        if matches!(
            control,
            Control::Help | Control::Details | Control::Candidate(_)
        ) {
        } else {
            frame.text.last_mut().unwrap().style.centered = true;
        }
        let keyboard = FOCUS[self.focus];
        if enabled && keyboard == control && self.focus != 0 {
            outline(frame, rect, ACCENT);
        }
    }
    fn draw_input(&self, frame: &mut Frame, rect: Rect) {
        let width = rect[2] - 28.;
        let caret_width = estimate(&self.path[..self.caret]);
        let mut start = 0;
        for (index, _) in self.path[..self.caret].grapheme_indices(true) {
            if caret_width - estimate(&self.path[..index]) <= width - 8. {
                start = index;
                break;
            }
        }
        if caret_width <= width - 8. {
            start = 0;
        }
        let value = if self.path.is_empty() {
            "输入或粘贴原版游戏安装目录".into()
        } else {
            format!(
                "{}{}{}",
                &self.path[start..self.caret],
                self.preedit,
                &self.path[self.caret..]
            )
        };
        if let Some(selection) = self.selection() {
            let x = rect[0] + 14. + estimate(&self.path[start..selection.start.max(start)]);
            let end = rect[0] + 14. + estimate(&self.path[start..selection.end.max(start)]);
            frame.rect(
                [
                    x,
                    rect[1] + 12.,
                    (end.min(rect[0] + rect[2] - 5.) - x).max(0.),
                    30.,
                ],
                [0.22, 0.38, 0.29, 0.16],
            );
        }
        frame.text(
            "audio-setup-input",
            value,
            [rect[0] + 14., rect[1] + 14., width, 30.],
            16.,
            if self.path.is_empty() {
                [128, 144, 134, 255]
            } else {
                INK
            },
        );
        frame
            .text
            .last_mut()
            .unwrap()
            .set_fixed_font("Noto Sans CJK SC");
        frame.text.last_mut().unwrap().clip = Some(rect);
        if self.focus == 0 && self.window_focused && self.started.elapsed().as_millis() % 1000 < 550
        {
            let x =
                rect[0] + 14. + estimate(&self.path[start..self.caret]) + estimate(&self.preedit);
            frame.rect(
                [x.min(rect[0] + rect[2] - 5.), rect[1] + 15., 1., 25.],
                [0.22, 0.38, 0.29, 1.],
            );
        }
    }
}
fn estimate(text: &str) -> f32 {
    text.graphemes(true)
        .map(|g| if g.is_ascii() { 8.2 } else { 16. })
        .sum()
}
fn contains(rect: Rect, p: (f32, f32)) -> bool {
    p.0 >= rect[0] && p.1 >= rect[1] && p.0 < rect[0] + rect[2] && p.1 < rect[1] + rect[3]
}
fn outline(frame: &mut Frame, r: Rect, c: [u8; 4]) {
    let c = c.map(|v| v as f32 / 255.);
    for rect in [
        [r[0], r[1], r[2], 1.],
        [r[0], r[1] + r[3] - 1., r[2], 1.],
        [r[0], r[1], 1., r[3]],
        [r[0] + r[2] - 1., r[1], 1., r[3]],
    ] {
        frame.rect(rect, c);
    }
}
fn text(
    frame: &mut Frame,
    id: &str,
    value: &str,
    rect: Rect,
    size: f32,
    color: [u8; 4],
    heading: bool,
) {
    frame.styled_text(
        id,
        value,
        rect,
        size,
        color,
        TextStyle {
            weight: if heading {
                glyphon::Weight::SEMIBOLD
            } else {
                glyphon::Weight::NORMAL
            },
            ..Default::default()
        },
    );
    frame.text.last_mut().unwrap().set_fixed_font(if heading {
        "Noto Serif CJK SC"
    } else {
        "Noto Sans CJK SC"
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checklist_only_shows_results_for_a_selected_directory() {
        let mut state = State::new(
            PathBuf::from("/nonexistent/audio-setup-test.json"),
            None,
            false,
            true,
        );
        state.set_input(String::new());
        let progress = Progress {
            total: [50, 42705, 44, 1],
            message: "请选择原版游戏安装目录。".into(),
            ..Default::default()
        };
        let count_rows = |state: &mut State| {
            state
                .frame(false, None)
                .text
                .iter()
                .filter(|text| text.id.starts_with("audio-setup-group-"))
                .count()
        };
        state.progress = progress.clone();
        state.busy = true;
        assert_eq!(count_rows(&mut state), 0);
        state.busy = false;
        assert_eq!(count_rows(&mut state), 0);
        let prompt_height = state.extra_height();

        state.set_input("C:/Games/CLANNAD".into());
        assert_eq!(count_rows(&mut state), 0);
        state.progress = Progress {
            message: "正在核验原版音频…".into(),
            ..progress
        };
        state.busy = true;
        assert_eq!(count_rows(&mut state), LABELS.len());
        assert!(state.extra_height() > prompt_height);
        state.busy = false;
        let frame = state.frame(false, None);
        assert!(frame.text.iter().any(|text| text.value == "尚缺 50 项"));

        state.set_input("C:/Games/Other".into());
        assert_eq!(count_rows(&mut state), 0);
    }
    #[test]
    fn editing_utf8_invalidates_validation_and_handles_selection() {
        let mut state = State::new(
            PathBuf::from("/nonexistent/audio-setup-test.json"),
            None,
            false,
            true,
        );
        state.insert("/games/中文 目录");
        state.key(&Key::Named(NamedKey::Backspace));
        assert_eq!(state.path, "/games/中文 目");
        state.modifiers(ModifiersState::CONTROL);
        state.key(&Key::Character("a".into()));
        state.modifiers(ModifiersState::empty());
        state.insert("/games/CLANNAD");
        assert_eq!(state.path, "/games/CLANNAD");
        assert!(!state.busy);
    }
    #[test]
    fn card_uses_sharp_background_and_keeps_top_fixed_when_help_opens() {
        let mut state = State::new(
            PathBuf::from("/nonexistent/audio-setup-test.json"),
            None,
            false,
            true,
        );
        let mut title = Frame::default();
        title.text("test-title", "CLANNAD", [800., 80., 400., 80.], 28., INK);
        let closed = state.frame(false, Some(title));
        assert_eq!(closed.overlay_start, Some((0, 1)));
        assert_eq!(closed.text[0].id, "test-title");
        state.help = true;
        state.help_amount = 1.;
        let open = state.frame(false, None);
        assert!(closed.frost.is_none() && open.frost.is_none());
        assert_eq!(
            closed
                .text
                .iter()
                .find(|t| t.id == "audio-setup-heading")
                .unwrap()
                .rect[1],
            open.text
                .iter()
                .find(|t| t.id == "audio-setup-heading")
                .unwrap()
                .rect[1]
        );
        assert!(open.text.iter().any(|t| t.value.contains("浏览本地文件")));
    }
    #[test]
    fn import_is_optional_and_can_be_toggled_by_pointer_and_keyboard() {
        let mut state = State::new(
            PathBuf::from("/nonexistent/audio-setup-test.json"),
            None,
            false,
            true,
        );
        let frame = state.frame(false, None);
        assert!(!state.import_audio);
        assert!(
            frame
                .text
                .iter()
                .any(|t| t.value.contains("不勾选也能正常游戏"))
        );
        let rect = state
            .buttons
            .iter()
            .find(|(c, _)| *c == Control::Import)
            .unwrap()
            .1;
        state.pointer((rect[0] + 5., rect[1] + 5.));
        state.mouse_down();
        state.mouse_up();
        assert!(state.import_audio);
        state.key(&Key::Named(NamedKey::Space));
        assert!(!state.import_audio);
        state.busy = true;
        state.activate(Control::Import);
        assert!(!state.import_audio);
    }
    #[test]
    fn successful_check_saves_and_completes_without_a_second_click() {
        let directory =
            std::env::temp_dir().join(format!("clannad-audio-setup-auto-{}", std::process::id()));
        let config = directory.join("audio-sources.json");
        let root = directory.join("原版游戏");
        let mut state = State::new(config.clone(), None, false, true);
        let (sender, receiver) = std::sync::mpsc::channel();
        state.worker = Some(Job {
            receiver,
            cancel: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        });
        sender
            .send(Event::Finished(Ok(setup::test_verified(root.clone()))))
            .ok()
            .unwrap();
        assert!(state.poll().is_some());
        assert_eq!(
            setup::remembered(&config)
                .unwrap()
                .map(|s| s.original_directory),
            Some(root)
        );
        std::fs::remove_dir_all(directory).unwrap();
    }
    #[test]
    fn changed_path_discards_an_old_success_and_never_saves_it() {
        let directory =
            std::env::temp_dir().join(format!("clannad-audio-setup-stale-{}", std::process::id()));
        let config = directory.join("audio-sources.json");
        let mut state = State::new(config.clone(), None, false, true);
        let (sender, receiver) = std::sync::mpsc::channel();
        state.worker = Some(Job {
            receiver,
            cancel: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        });
        sender
            .send(Event::Finished(Ok(setup::test_verified(directory.clone()))))
            .ok()
            .unwrap();
        state.insert("/games/new");
        assert!(state.poll().is_none());
        assert!(!config.exists());
    }
}
