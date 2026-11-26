//! Inline capture on the system page and the corresponding gameplay inputs.
use super::{Action, Signal, Ui, View};
use crate::bindings::{self, Shortcut};
use std::collections::HashSet;
use winit::{
    event::MouseButton,
    keyboard::{Key, NamedKey, PhysicalKey},
};

#[derive(Clone, Debug)]
pub(super) struct Edit {
    pub group: Shortcut,
    pub slot: usize,
    pub conflict: Option<String>,
    pub focused_tool: Option<usize>,
    pub hint: &'static str,
}
#[derive(Clone, Debug)]
pub enum BindingAction {
    Edit(Shortcut, usize),
    Input(String),
    Cancel,
    Remove,
    Confirm,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HeldInput {
    Key(PhysicalKey),
    Mouse(MouseButton),
}

#[derive(Default)]
pub(super) struct InputState {
    pub edit: Option<Edit>,
    pub held: HashSet<HeldInput>,
    /// Presses used for fast-forward. Ignore the matching releases over other controls.
    pub skip_clicks: HashSet<MouseButton>,
}

impl Ui {
    pub(super) fn edit_binding(&mut self, action: BindingAction) {
        if self.view != View::Settings || self.settings_tab != 4 || self.panel.reset.is_some() {
            return;
        }
        match action {
            BindingAction::Edit(group, slot) => {
                if slot >= bindings::LIMIT || slot > self.settings.bindings.get(group).len() {
                    return;
                }
                self.settings_design.shortcut = group as usize;
                self.inputs.edit = Some(Edit {
                    group,
                    slot,
                    conflict: None,
                    focused_tool: None,
                    hint: "直接输入，或点图上的键位。按 Esc 取消。",
                });
            }
            BindingAction::Cancel => self.inputs.edit = None,
            BindingAction::Remove => {
                if let Some(edit) = self.inputs.edit.take() {
                    self.settings.bindings.remove(edit.group, edit.slot);
                    self.save_settings();
                }
            }
            BindingAction::Input(input) => {
                if let Some(edit) = self.inputs.edit.as_mut() {
                    if edit.conflict.is_some() {
                        return;
                    }
                    if !edit.group.accepts(&input) {
                        edit.hint = "快进需要按住一个键，请按键盘键或鼠标键。";
                        return;
                    }
                    if self
                        .settings
                        .bindings
                        .owner(&input)
                        .is_some_and(|(other, _)| other != edit.group)
                    {
                        edit.conflict = Some(input);
                        edit.focused_tool = Some(1);
                        return;
                    }
                    self.settings
                        .bindings
                        .assign(edit.group, edit.slot, &input, false);
                    self.inputs.edit = None;
                    self.save_settings();
                } else if let Some((group, slot)) = self.settings.bindings.owner(&input) {
                    self.edit_binding(BindingAction::Edit(group, slot));
                }
            }
            BindingAction::Confirm => {
                if let Some(Edit {
                    group,
                    slot,
                    conflict: Some(input),
                    ..
                }) = self.inputs.edit.take()
                {
                    self.settings.bindings.assign(group, slot, &input, true);
                    self.save_settings();
                }
            }
        }
    }
    pub(super) fn capture_key(&mut self, key: &Key) -> bool {
        let Some(edit) = self.inputs.edit.as_mut() else {
            return false;
        };
        let action = match key {
            Key::Named(NamedKey::Escape) => BindingAction::Cancel,
            Key::Named(NamedKey::Tab) => {
                let count = if edit.conflict.is_some()
                    || edit.slot < self.settings.bindings.get(edit.group).len()
                {
                    2
                } else {
                    1
                };
                edit.focused_tool = Some(edit.focused_tool.map_or(0, |i| (i + 1) % count));
                return true;
            }
            Key::Named(NamedKey::Enter | NamedKey::Space) if edit.focused_tool.is_some() => {
                match edit.focused_tool {
                    Some(1) if edit.conflict.is_some() => BindingAction::Confirm,
                    Some(1) => BindingAction::Remove,
                    _ => BindingAction::Cancel,
                }
            }
            Key::Named(NamedKey::Enter) if edit.conflict.is_some() => BindingAction::Confirm,
            _ if edit.conflict.is_some() => return true,
            _ => match bindings::keyboard(key) {
                Some(input) => BindingAction::Input(input),
                None => {
                    edit.hint = "请使用单个按键、鼠标键或滚轮。按 Esc 取消。";
                    return true;
                }
            },
        };
        self.edit_binding(action);
        true
    }
    pub fn release_input(&mut self, input: HeldInput) {
        if self.inputs.held.remove(&input) {
            self.set_skip_held(!self.inputs.held.is_empty());
        }
    }
    pub fn clear_held_inputs(&mut self) {
        self.cg_gallery.clear_compare();
        self.inputs.held.clear();
        self.set_skip_held(false);
    }
    pub fn hold_skip_input(&mut self, key: &str, input: HeldInput) -> bool {
        if self.view != View::Play
            || self.settings.bindings.owner(key).map(|v| v.0) != Some(Shortcut::Skip)
        {
            return false;
        }
        self.inputs.held.insert(input);
        self.set_skip_held(true);
        true
    }
    pub(super) fn mapped_action(&self, input: &str) -> Option<Action> {
        let group = self.settings.bindings.owner(input)?.0;
        Some(match group {
            Shortcut::Advance if input == "WheelDown" && !self.settings.wheel_advance => {
                return None;
            }
            Shortcut::Advance => Action::Advance,
            Shortcut::Hide => Action::ToggleDialogue,
            Shortcut::Skip => return None,
            Shortcut::Pause => Action::Open(View::Pause),
            Shortcut::Rollback => Action::Rollback,
            Shortcut::Save => Action::Save(0),
            Shortcut::Load => Action::Load(0),
            Shortcut::Fullscreen => Action::Fullscreen,
        })
    }
    pub fn key_pressed(&mut self, key: &Key) -> Signal {
        if let Some(signal) = self.menu_key(key) {
            return signal;
        }
        if self.view == View::Play {
            return Signal::None;
        }
        if matches!(key, Key::Named(NamedKey::Escape)) {
            self.escape();
            return Signal::None;
        }
        let Some(input) = bindings::keyboard(key) else {
            return Signal::None;
        };
        match self.mapped_action(&input) {
            Some(a @ (Action::Fullscreen | Action::Load(_))) => self.perform(a),
            Some(Action::Open(View::Pause)) => {
                self.escape();
                Signal::None
            }
            Some(Action::Advance) if !matches!(key, Key::Named(NamedKey::Enter)) => self
                .menu_key(&Key::Named(NamedKey::Enter))
                .unwrap_or(Signal::None),
            _ => Signal::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::temporary_ui;
    use super::*;
    use crate::settings::Settings;

    #[test]
    fn capture_combines_devices_checks_capacity_and_persists_only_confirmed_changes() {
        let (mut ui, path) = temporary_ui("inline-bindings");
        ui.perform(Action::Jump("hill.question".into()));
        ui.perform(Action::Open(View::Settings));
        ui.perform(Action::SettingsTab(4));
        ui.settings.no_window_animation = true;
        ui.menu.tick(1000, false);
        let save = Shortcut::Save;
        ui.edit_binding(BindingAction::Edit(save, 1));
        ui.mouse_released(MouseButton::Middle, &[]);
        assert_eq!(
            ui.inputs.edit.as_ref().unwrap().conflict.as_deref(),
            Some("MouseMiddle")
        );
        ui.key_pressed(&Key::Named(NamedKey::Escape));
        assert_eq!(
            ui.settings.bindings.owner("MouseMiddle").unwrap().0,
            Shortcut::Hide
        );
        ui.edit_binding(BindingAction::Edit(save, 1));
        ui.mouse_released(MouseButton::Middle, &[]);
        ui.edit_binding(BindingAction::Confirm);
        for (i, k) in ["J", "K", "L"].iter().enumerate() {
            ui.edit_binding(BindingAction::Edit(save, i + 2));
            ui.key_pressed(&Key::Character((*k).into()));
        }
        ui.edit_binding(BindingAction::Edit(save, 5));
        assert!(ui.inputs.edit.is_none());
        assert_eq!(
            ui.settings.bindings.get(save),
            ["F5", "MouseMiddle", "J", "K", "L"]
        );
        ui.edit_binding(BindingAction::Edit(save, 4));
        ui.wheel(-1.);
        ui.edit_binding(BindingAction::Confirm);
        assert_eq!(
            ui.settings.bindings.owner("L").unwrap().0,
            Shortcut::Advance
        );
        ui.edit_binding(BindingAction::Edit(save, 2));
        ui.edit_binding(BindingAction::Remove);
        assert_eq!(
            Settings::load(&path.join("settings.json"))
                .unwrap()
                .bindings
                .get(save),
            ["F5", "MouseMiddle", "K", "WheelDown"]
        );
        ui.edit_binding(BindingAction::Edit(Shortcut::Skip, 1));
        ui.wheel(1.);
        assert!(ui.inputs.edit.as_ref().unwrap().conflict.is_none());
        ui.key_pressed(&Key::Character("q".into()));
        ui.perform(Action::Back);
        let key = HeldInput::Key(PhysicalKey::Code(winit::keyboard::KeyCode::KeyQ));
        let ctrl = HeldInput::Key(PhysicalKey::Code(winit::keyboard::KeyCode::ControlLeft));
        assert!(ui.hold_skip_input("Q", key) && ui.hold_skip_input("Ctrl", ctrl));
        ui.release_input(key);
        assert!(ui.skip_held);
        ui.release_input(ctrl);
        assert!(!ui.skip_held);
        ui.settings.wheel_advance = false;
        assert!(matches!(
            ui.mapped_action("WheelDown"),
            Some(Action::Save(0))
        ));
        assert!(matches!(
            ui.mapped_action("MouseMiddle"),
            Some(Action::Save(0))
        ));
        std::fs::remove_dir_all(path).ok();
    }
}
