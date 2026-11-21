//! Gameplay shortcuts shared by the settings guide and native input routing.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use winit::{
    event::MouseButton,
    keyboard::{Key, NamedKey},
};

pub const LIMIT: usize = 5;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shortcut {
    Advance,
    Hide,
    Rollback,
    Skip,
    Pause,
    Save,
    Load,
    Fullscreen,
}

impl Shortcut {
    pub const ALL: [Self; 8] = [
        Self::Advance,
        Self::Hide,
        Self::Rollback,
        Self::Skip,
        Self::Pause,
        Self::Save,
        Self::Load,
        Self::Fullscreen,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Self::Advance => "推进对话 / 确认",
            Self::Hide => "隐藏 / 显示对话框",
            Self::Rollback => "回看上一句",
            Self::Skip => "按住快进",
            Self::Pause => "暂停菜单 / 返回",
            Self::Save => "快速存档",
            Self::Load => "读取快速存档",
            Self::Fullscreen => "切换全屏",
        }
    }
    fn defaults(self) -> &'static [&'static str] {
        match self {
            Self::Advance => &["Enter", "MouseLeft", "WheelDown"],
            Self::Hide => &["Space", "H", "MouseMiddle"],
            Self::Rollback => &["←", "Backspace", "WheelUp"],
            Self::Skip => &["Ctrl"],
            Self::Pause => &["Esc", "MouseRight"],
            Self::Save => &["F5"],
            Self::Load => &["F9"],
            Self::Fullscreen => &["F11"],
        }
    }
    pub fn accepts(self, input: &str) -> bool {
        supported(input) && !(self == Self::Skip && matches!(input, "WheelUp" | "WheelDown"))
    }
}

pub fn label(input: &str) -> &str {
    match input {
        "MouseLeft" => "左键",
        "MouseRight" => "右键",
        "MouseMiddle" => "中键",
        "WheelUp" => "滚轮↑",
        "WheelDown" => "滚轮↓",
        "Backspace" => "退格",
        _ => input,
    }
}
pub fn mouse(button: MouseButton) -> Option<&'static str> {
    Some(match button {
        MouseButton::Left => "MouseLeft",
        MouseButton::Right => "MouseRight",
        MouseButton::Middle => "MouseMiddle",
        _ => return None,
    })
}
pub fn keyboard(key: &Key) -> Option<String> {
    use NamedKey::*;
    let name = match key {
        Key::Character(c) if c.len() == 1 => {
            return Some(c.to_ascii_uppercase()).filter(|s| supported(s));
        }
        Key::Named(key) => match key {
            Enter => "Enter",
            Escape => "Esc",
            Control => "Ctrl",
            Space => "Space",
            Backspace => "Backspace",
            ArrowLeft => "←",
            ArrowRight => "→",
            ArrowUp => "↑",
            ArrowDown => "↓",
            Home => "Home",
            End => "End",
            Insert => "Ins",
            Delete => "Del",
            PageUp => "PgUp",
            PageDown => "PgDn",
            F1 => "F1",
            F2 => "F2",
            F3 => "F3",
            F4 => "F4",
            F5 => "F5",
            F6 => "F6",
            F7 => "F7",
            F8 => "F8",
            F9 => "F9",
            F10 => "F10",
            F11 => "F11",
            F12 => "F12",
            _ => return None,
        },
        _ => return None,
    };
    Some(name.into())
}
pub fn supported(input: &str) -> bool {
    matches!(
        input,
        "MouseLeft"
            | "MouseRight"
            | "MouseMiddle"
            | "WheelUp"
            | "WheelDown"
            | "Enter"
            | "Esc"
            | "Ctrl"
            | "Space"
            | "Backspace"
            | "←"
            | "→"
            | "↑"
            | "↓"
            | "Home"
            | "End"
            | "Ins"
            | "Del"
            | "PgUp"
            | "PgDn"
            | "F1"
            | "F2"
            | "F3"
            | "F4"
            | "F5"
            | "F6"
            | "F7"
            | "F8"
            | "F9"
            | "F10"
            | "F11"
            | "F12"
    ) || (input.len() == 1 && "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789`-=[]\\;',./".contains(input))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Bindings(BTreeMap<Shortcut, Vec<String>>);
impl Default for Bindings {
    fn default() -> Self {
        Self(
            Shortcut::ALL
                .into_iter()
                .map(|s| (s, s.defaults().iter().map(|v| v.to_string()).collect()))
                .collect(),
        )
    }
}
impl Bindings {
    pub fn get(&self, group: Shortcut) -> &[String] {
        &self.0[&group]
    }
    pub fn owner(&self, input: &str) -> Option<(Shortcut, usize)> {
        self.0
            .iter()
            .find_map(|(&g, v)| v.iter().position(|s| s == input).map(|i| (g, i)))
    }
    pub fn is_default(&self) -> bool {
        Shortcut::ALL
            .into_iter()
            .all(|group| self.get(group) == group.defaults())
    }
    pub fn normalize(&mut self) {
        let mut seen = BTreeSet::new();
        for (&g, inputs) in &mut self.0 {
            let mut count = 0;
            inputs.retain(|s| {
                if count == LIMIT || !g.accepts(s) || !seen.insert(s.clone()) {
                    return false;
                }
                count += 1;
                true
            });
        }
        for g in Shortcut::ALL {
            self.0.entry(g).or_insert_with(|| {
                g.defaults()
                    .iter()
                    .map(|s| s.to_string())
                    .filter(|s| seen.insert(s.clone()))
                    .collect()
            });
        }
    }
    pub fn remove(&mut self, group: Shortcut, slot: usize) {
        if slot < self.get(group).len() {
            self.0.get_mut(&group).unwrap().remove(slot);
        }
    }
    pub fn assign(&mut self, group: Shortcut, slot: usize, input: &str, confirm: bool) -> bool {
        if slot >= LIMIT || slot > self.get(group).len() || !group.accepts(input) {
            return false;
        }
        let old = self.get(group).get(slot).cloned();
        if let Some((other, index)) = self.owner(input) {
            if other != group && !confirm {
                return false;
            }
            if other == group && (index == slot || old.is_none()) {
                return true;
            }
            if let Some(previous) = old.as_ref().filter(|s| other.accepts(s)) {
                self.0.get_mut(&other).unwrap()[index] = previous.clone();
            } else {
                self.remove(other, index);
            }
        }
        let inputs = self.0.get_mut(&group).unwrap();
        if slot == inputs.len() {
            inputs.push(input.into());
        } else {
            inputs[slot] = input.into();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stored_groups_keep_five_valid_inputs_and_missing_groups_inherit_available_defaults() {
        let mut bindings: Bindings = serde_json::from_str(r#"{"advance":["F9","MouseMiddle","J","J","K","L","M"],"skip":["WheelDown","M"],"pause":[]}"#).unwrap();
        bindings.normalize();
        assert_eq!(
            bindings.get(Shortcut::Advance),
            ["F9", "MouseMiddle", "J", "K", "L"]
        );
        assert_eq!(bindings.get(Shortcut::Skip), ["M"]);
        assert!(
            bindings.get(Shortcut::Load).is_empty() && bindings.get(Shortcut::Pause).is_empty()
        );
        assert_eq!(bindings.get(Shortcut::Hide), ["Space", "H"]);
        assert!(!bindings.assign(Shortcut::Advance, LIMIT, "F11", true));
        assert_eq!(bindings.owner("F11"), Some((Shortcut::Fullscreen, 0)));
    }
}
