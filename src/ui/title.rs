//! Title menu with source-gated After Story access, adapted from _system_title.ss to 16:9.
use super::*;
use winit::keyboard::{Key, NamedKey};

pub(super) const INTRO_MS: u64 = 5200;
const MENU_X: f32 = 837.;
const MENU_Y: f32 = 307.;
const MENU_STEP: f32 = 54.;
const MENU_WIDTH: f32 = 326.;
const MENU_HEIGHT: f32 = 46.;

#[derive(Default)]
pub(super) struct TitleState {
    pub elapsed_ms: u64,
    pub selection: usize,
    pub pending: Option<(usize, u64)>,
    keyboard_focus: bool,
    emphasis: [f32; 6],
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ui(label: &str) -> (Ui, PathBuf) {
        let path =
            std::env::temp_dir().join(format!("clannad-title-{label}-{}", std::process::id()));
        (Ui::new(path.clone()).unwrap(), path)
    }
    #[test]
    fn space_and_h_toggle_dialogue_without_revealing_or_advancing() {
        let (mut ui, path) = super::super::tests::temporary_ui("space-hide");
        ui.perform(Action::Jump("hill.question".into()));
        ui.director.tick(500); // Let the dialogue window finish opening.
        ui.reveal_all = false;
        let before = ui.director.snapshot();
        let node = ui.engine.node().id.clone();
        for (key, hidden) in [
            (Key::Named(NamedKey::Space), true),
            (Key::Character("H".into()), false),
            (Key::Character("h".into()), true),
            (Key::Named(NamedKey::Space), false),
        ] {
            assert!(ui.menu_key(&key).is_some());
            assert_eq!(ui.hidden, hidden);
            assert_eq!(ui.director.snapshot(), before);
            assert_eq!(ui.engine.node().id, node);
            assert!(!ui.reveal_all);
            assert_eq!(
                ui.frame().text.iter().any(|t| t.id.starts_with("dialogue")),
                !hidden
            );
        }
        ui.perform(Action::Open(View::Pause));
        ui.menu_key(&Key::Named(NamedKey::Space));
        assert_eq!(ui.view, View::Play);
        assert!(!ui.hidden);
        std::fs::remove_dir_all(path).ok();
    }
    #[test]
    fn intro_skip_never_starts_story_and_selection_waits_for_departure() {
        let (mut ui, _) = ui("intro");
        let before = ui.director.snapshot();
        ui.frame();
        assert!(ui.buttons.is_empty());
        ui.perform(Action::Advance);
        assert_eq!(ui.view, View::Title);
        assert!(ui.title.ready());
        assert_eq!(ui.director.snapshot(), before);
        ui.frame();
        assert_eq!(ui.buttons.len(), 5);
        ui.perform(Action::Advance);
        assert_eq!(ui.view, View::Title);
        assert!(ui.title.pending.is_some());
        ui.perform(Action::TitleSelect(4)); // Repeated input cannot replace a queued action.
        ui.tick_title(999);
        assert_eq!(ui.view, View::Title);
        ui.tick_title(1);
        assert_eq!(ui.view, View::Play);
    }
    #[test]
    fn keyboard_routes_initial_menu_and_return_preserves_story_clock() {
        for (index, view) in [
            (1, View::Continue),
            (2, View::Settings),
            (3, View::Credits),
            (4, View::QuitConfirm),
        ] {
            let (mut ui, _) = ui(&format!("route-{index}"));
            let before = ui.director.snapshot();
            for _ in 0..index {
                ui.menu_key(&Key::Named(NamedKey::ArrowDown));
            }
            ui.menu_key(&Key::Named(NamedKey::Enter));
            ui.tick_title(1000);
            assert_eq!(ui.view, view);
            assert!(ui.title_background());
            assert_eq!(ui.director.snapshot(), before);
            let frame = ui.frame();
            if view == View::Credits {
                assert!(
                    frame
                        .text
                        .iter()
                        .any(|t| t.value.contains("Sekai Project, Inc."))
                );
                assert!(!frame.text.iter().any(|t| t.value.contains("姓名设置")));
            }
            ui.escape();
            assert_eq!(ui.view, View::Title);
            assert!(ui.title.ready());
            assert_eq!(ui.director.snapshot(), before);
        }
    }
    #[test]
    fn title_load_exposes_and_restores_the_quick_save() {
        let (mut ui, path) = ui("quick-load");
        ui.perform(Action::Jump("hill.question".into()));
        let before = ui.director.snapshot();
        ui.save(0);
        ui.perform(Action::Open(View::Title));
        ui.perform(Action::TitleSelect(1));
        ui.tick_title(1000);
        ui.frame();
        assert!(
            ui.buttons
                .iter()
                .any(|button| matches!(button.action, Action::Continue))
        );
        ui.perform(Action::Continue);
        assert_eq!(ui.view, View::Play);
        assert_eq!(ui.engine.node().id, "hill.question");
        assert_eq!(ui.director.snapshot(), before);
        std::fs::remove_dir_all(path).unwrap();
    }
}
impl TitleState {
    pub fn ready(&self) -> bool {
        self.elapsed_ms >= INTRO_MS && self.pending.is_none()
    }
    pub fn finish(&mut self) {
        self.elapsed_ms = INTRO_MS;
    }
    fn phase(&self, start: u64, duration: u64) -> f32 {
        (self.elapsed_ms.saturating_sub(start) as f32 / duration as f32).min(1.)
    }
    fn focused(&self, pointer: (f32, f32), count: usize) -> Option<usize> {
        if let Some((index, _)) = self.pending {
            Some(index)
        } else if !self.ready() {
            None
        } else if self.keyboard_focus {
            Some(self.selection)
        } else {
            (0..count).find(|i| contains(menu_rect(*i), pointer))
        }
    }
}

fn menu_items(after: bool) -> Vec<(&'static str, &'static str, Action)> {
    let mut items = vec![
        ("new_game", "开始游戏", Action::Start(false)),
        ("load_game", "继续游戏", Action::Open(View::Continue)),
        ("configuration", "环境设置", Action::Open(View::Settings)),
        ("credits", "制作人员", Action::Open(View::Credits)),
        ("quit_game", "退出游戏", Action::Open(View::QuitConfirm)),
    ];
    if after {
        items.insert(1, ("after_story", "After Story", Action::StartAfterStory));
    }
    items
}

fn menu_rect(index: usize) -> Rect {
    [
        MENU_X,
        MENU_Y + index as f32 * MENU_STEP,
        MENU_WIDTH,
        MENU_HEIGHT,
    ]
}

impl Ui {
    fn title_menu_items(&self) -> Vec<(&'static str, &'static str, Action)> {
        menu_items(self.after_story_available())
    }
    pub(super) fn title_background(&self) -> bool {
        self.view == View::Title
            || (self.previous == View::Title
                && matches!(
                    self.view,
                    View::Continue
                        | View::Load
                        | View::Settings
                        | View::Fonts
                        | View::Credits
                        | View::QuitConfirm
                ))
    }
    pub fn pointer_moved(&mut self, pointer: (f32, f32)) {
        if pointer == (-1., -1.) && self.panel.dragging.is_some() {
            return;
        }
        if pointer != self.cursor {
            self.menu.keyboard = false;
            self.pause_pointer_moved(pointer);
            self.choice_pointer_moved(pointer);
            self.hover_font_result(pointer);
            if self.panel.reset.is_none() {
                self.panel.focus = None;
            }
        }
        self.cursor = pointer;
        self.drag_slider();
        if self.view == View::Title && self.title.ready() {
            self.title.keyboard_focus = false;
            if let Some(index) =
                (0..self.title_menu_items().len()).find(|i| contains(menu_rect(*i), pointer))
            {
                self.title.selection = index;
            }
        }
    }
    pub(super) fn activate_title(&mut self) -> Signal {
        if !self.title.ready() {
            self.title.finish();
            return Signal::None;
        }
        self.select_title(self.title.selection);
        Signal::None
    }
    pub(super) fn select_title(&mut self, index: usize) {
        if self.title.ready() && index < self.title_menu_items().len() {
            self.title.selection = index;
            self.title.pending = Some((index, 0));
            self.audio.play_title_select();
        }
    }
    pub(super) fn tick_title(&mut self, delta: u64) {
        self.title.elapsed_ms = self.title.elapsed_ms.saturating_add(delta).min(INTRO_MS);
        let items = self.title_menu_items();
        let focused = self.title.focused(self.cursor, items.len());
        let blend = 1. - (-(delta as f32) / 65.).exp();
        for (index, emphasis) in self.title.emphasis.iter_mut().enumerate() {
            let target = if focused == Some(index) { 1. } else { 0. };
            *emphasis += (target - *emphasis) * blend;
            // End on exact font scale/positions rather than leaving a subpixel
            // tail that can keep the glyph rasterization different at rest.
            if (*emphasis - target).abs() < 0.001 {
                *emphasis = target;
            }
        }
        if let Some((index, elapsed)) = self.title.pending.as_mut() {
            *elapsed = elapsed.saturating_add(delta);
            if *elapsed >= 1000 {
                let action = items[*index].2.clone();
                self.title.pending = None;
                self.perform(action);
            }
        }
    }
    pub fn menu_key(&mut self, key: &Key) -> Option<Signal> {
        if matches!(self.view, View::TitleConfirm | View::QuitConfirm) {
            return self.navigation_confirmation_key(key);
        }
        if matches!(self.view, View::Save | View::Load) {
            return self.archive_key(key);
        }
        if self.view == View::History {
            return self.history_key(key);
        }
        if let Some(signal) = self.pause_key(key) {
            return Some(signal);
        }
        if self.view == View::Play {
            let choices = !self.director.choice_options().is_empty();
            if choices && matches!(key, Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown)) {
                return self.choice_key(key);
            }
            let input = crate::bindings::keyboard(key)?;
            let action = self.mapped_action(&input)?;
            if choices && matches!(action, Action::Advance) {
                return self.choice_key(&Key::Named(NamedKey::Enter));
            }
            return Some(self.perform(action));
        }
        if matches!(self.view, View::Settings | View::Fonts) {
            return self.settings_key(key);
        }
        if self.view != View::Title {
            return None;
        }
        if self.title.pending.is_some() {
            return Some(Signal::None);
        }
        match key {
            Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown) => {
                self.title.finish();
                self.title.keyboard_focus = true;
                let count = self.title_menu_items().len();
                let offset = if matches!(key, Key::Named(NamedKey::ArrowUp)) {
                    count - 1
                } else {
                    1
                };
                self.title.selection = (self.title.selection + offset) % count;
                Some(Signal::None)
            }
            Key::Named(NamedKey::Enter | NamedKey::Space) => {
                self.title.keyboard_focus = true;
                Some(self.activate_title())
            }
            _ => None,
        }
    }
    pub(super) fn draw_title_background(&self, frame: &mut Frame) {
        // Cover the very slightly wider/taller generator output without stretching.
        let height = 1280. * 941. / 1672.;
        frame.image(
            [0., (720. - height) * 0.5, 1280., height],
            crate::render::TITLE_BACKGROUND_TEXTURE,
            1.,
        );
    }
    pub(super) fn draw_title(&mut self, frame: &mut Frame) {
        let background = self.title.phase(1200, 1500);
        frame.rect([0., 0., 1280., 720.], [1., 1., 1., 1. - background]);
        let leaving = self
            .title
            .pending
            .map_or(0., |(_, elapsed)| (elapsed as f32 / 1000.).min(1.).powi(2));
        let logo = self.title.phase(2700, 1000)
            * if self.title.pending.is_some_and(|(index, _)| {
                self.title_menu_items()
                    .get(index)
                    .is_some_and(|(_, _, action)| matches!(action, Action::Open(View::Continue)))
            }) {
                1. - leaving
            } else {
                1.
            };
        frame.image(
            [800., 88., 400., 400. * 110. / 480.],
            crate::render::TITLE_WORDMARK_TEXTURE,
            logo,
        );
        frame.image(
            [892., 185., 216., 42.],
            crate::render::TITLE_RUBY_TEXTURE,
            logo,
        );
        frame.rect([790., 243., 420., 1.], [0.12, 0.28, 0.28, logo * 0.35]);
        frame.image(
            [13., 681., 256., 32.],
            crate::render::TITLE_COPYRIGHT_TEXTURE,
            logo,
        );
        let menu = self.title.phase(3700, 1500).powi(2) * (1. - leaving);
        for (index, (id, label, _)) in self.title_menu_items().into_iter().enumerate() {
            let rect = menu_rect(index);
            let emphasis = self.title.emphasis[index];
            let color = std::array::from_fn(|channel| {
                if channel == 3 {
                    (255. * menu) as u8
                } else {
                    let normal = [50., 70., 62.][channel];
                    let active = [11., 101., 83.][channel];
                    (normal + (active - normal) * emphasis).round() as u8
                }
            });
            frame.styled_text(
                format!("title_{id}"),
                label,
                [rect[0], rect[1] + 2. - emphasis * 1.5, rect[2], 42.],
                28.,
                color,
                crate::render::TextStyle {
                    weight: glyphon::Weight::SEMIBOLD,
                    centered: true,
                    right_aligned: false,
                    tracking: 0.1,
                    scale: 1. + emphasis * 0.065,
                    outline: Some(([255, 255, 248, (230. * menu) as u8], 1.1 + emphasis * 0.2)),
                    shadow: None,
                },
            );
            if self.title.ready() {
                self.buttons.push(Button {
                    rect,
                    action: Action::TitleSelect(index),
                });
            }
        }
    }
    pub(super) fn draw_title_credits(&self, frame: &mut Frame) {
        for (index, (role, people)) in [
            (
                "翻译",
                "澄空\n同话　sanpaji　Miya\n滨北诚司　suzutan　Mirau",
            ),
            ("翻译指导", "toku（澄空）"),
            ("移植开发", "中岛浩平"),
            ("程序", "tona　生波梦"),
            ("除错", "Sekai Project, Inc.\ntoshi5　清野史康"),
            ("外事", "彩无 鼎"),
            ("监制", "丰泉香城"),
        ]
        .into_iter()
        .enumerate()
        {
            let (column, row) = if index < 3 {
                (0, index)
            } else {
                (1, index - 3)
            };
            let x = 135. + column as f32 * 530.;
            let y = if column == 0 {
                [195., 365., 475.][row]
            } else {
                195. + row as f32 * 105.
            };
            frame.text(
                format!("staff_role{index}"),
                role,
                [x, y, 460., 34.],
                20.,
                MUTED,
            );
            frame.text(
                format!("staff_people{index}"),
                people,
                [x, y + 35., 470., 90.],
                21.,
                INK,
            );
        }
    }
}
