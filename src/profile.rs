//! Original permanent story flags shared by new games and After Story.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const AFTER_REQUIREMENTS: [&str; 12] = [
    "@渚シナリオをクリアした",
    "@風子シナリオをクリアした",
    "@智代シナリオをクリアした",
    "@杏シナリオをクリアした",
    "@ことみシナリオをクリアした",
    "@有紀寧シナリオをクリアした",
    "@春原・芽衣シナリオをクリアした",
    "@椋・勝平シナリオをクリアした",
    "@美佐枝シナリオをクリアした",
    "@幸村シナリオをクリアした",
    "@有紀寧の光ゲットした",
    "@美佐枝の光ゲットした",
];

#[derive(Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub flags: HashMap<String, i32>,
}
impl Progress {
    pub fn normalize(&mut self, allowed: &[String]) {
        self.flags
            .retain(|key, value| allowed.contains(key) && value.unsigned_abs() <= 1_000_000);
    }
    pub fn after_story_unlocked(&self) -> bool {
        AFTER_REQUIREMENTS
            .iter()
            .all(|key| self.flags.get(*key) == Some(&1))
    }
    pub fn title_mode(&self) -> i32 {
        if self.after_story_unlocked() {
            2
        } else if AFTER_REQUIREMENTS[..10]
            .iter()
            .any(|key| self.flags.get(*key) == Some(&1))
        {
            1
        } else {
            0
        }
    }
    pub fn start_flags(&self) -> HashMap<String, i32> {
        let mut flags = self.flags.clone();
        if !flags.is_empty() {
            flags.insert("@タイトル＿モード".into(), self.title_mode());
        }
        flags
    }
    pub fn observe(&mut self, flags: &HashMap<String, i32>, allowed: &[String]) -> bool {
        let mut changed = false;
        for key in allowed {
            if let Some(&value) = flags.get(key) {
                if value.unsigned_abs() <= 1_000_000 && self.flags.get(key) != Some(&value) {
                    self.flags.insert(key.clone(), value);
                    changed = true;
                }
            }
        }
        changed
    }
    pub fn import_legacy(&mut self, flags: &HashMap<String, i32>, allowed: &[String]) {
        for key in allowed {
            if let Some(&value) = flags.get(key) {
                if value.unsigned_abs() <= 1_000_000
                    && (value != 0 || !self.flags.contains_key(key))
                {
                    self.flags
                        .entry(key.clone())
                        .and_modify(|old| *old = (*old).max(value))
                        .or_insert(value);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn after01_unlock_uses_the_twelve_original_requirements_and_keeps_spent_light() {
        let mut profile = Progress::default();
        for key in AFTER_REQUIREMENTS {
            profile.flags.insert(key.into(), 1);
        }
        assert!(profile.after_story_unlocked());
        let mut incomplete = profile.flags.clone();
        incomplete.remove(AFTER_REQUIREMENTS[11]);
        assert!(!Progress { flags: incomplete }.after_story_unlocked());
        let allowed = vec!["@光".to_string(), "@ヒトデは親父にあげた".to_string()];
        assert!(profile.observe(
            &HashMap::from([("@光".into(), 7), ("@ヒトデは親父にあげた".into(), 1)]),
            &allowed
        ));
        assert!(profile.observe(
            &HashMap::from([("@光".into(), 6), ("@ヒトデは親父にあげた".into(), 0)]),
            &allowed
        ));
        assert_eq!(profile.flags["@光"], 6);
        assert_eq!(profile.flags["@ヒトデは親父にあげた"], 0);
    }
}
