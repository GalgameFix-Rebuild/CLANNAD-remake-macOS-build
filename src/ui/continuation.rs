use super::*;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Checkpoint {
    group: usize,
    label: String,
    detail: String,
    node_id: String,
}
static CHECKPOINTS: LazyLock<Vec<Checkpoint>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/story/checkpoints.json"))
        .expect("chapter checkpoints")
});

impl Ui {
    /// Inspection entries must not replace the player's normal continue slot.
    pub fn autosave(&mut self) {
        if !self.review_mode && self.director.state.message.is_some() {
            self.save(0);
        }
    }

    pub(super) fn review_page_count(&self) -> usize {
        CHECKPOINTS
            .iter()
            .filter(|c| c.group == self.review_group)
            .count()
            .div_ceil(6)
    }

    pub(super) fn draw_continuation(&mut self, f: &mut Frame) {
        self.button(
            f,
            "resume_last",
            "继续上次",
            [110., 175., 220., 46.],
            Action::Continue,
            self.slot(0).exists(),
            true,
        );
        self.button(
            f,
            "browse_saves",
            "读取存档",
            [350., 175., 190., 46.],
            Action::Open(View::Load),
            true,
            false,
        );
        f.text(
            "review_note",
            "选择下方段落检查；正常游戏进度会保留。",
            [600., 184., 550., 32.],
            17.,
            MUTED,
        );
        for (i, label) in ["第一章 · 4月14日", "第二章 · 前两个场景", "分支检查"]
            .iter()
            .enumerate()
        {
            let rect = [110. + i as f32 * 350., 235., 330., 41.];
            if self.review_group == i {
                f.rect(rect, [0.72, 0.80, 0.82, 0.35]);
            }
            self.button(
                f,
                &format!("review_group{i}"),
                label,
                rect,
                Action::ReviewGroup(i),
                true,
                false,
            );
        }
        let entries: Vec<_> = CHECKPOINTS
            .iter()
            .filter(|c| c.group == self.review_group)
            .skip(self.review_page * 6)
            .take(6)
            .collect();
        for (i, entry) in entries.iter().enumerate() {
            let x = 110. + (i % 2) as f32 * 535.;
            let y = 298. + (i / 2) as f32 * 92.;
            let rect = [x, y, 515., 80.];
            let hover = contains(rect, self.cursor);
            f.rect(rect, [0.17, 0.31, 0.40, if hover { 0.17 } else { 0.065 }]);
            let node = self
                .engine
                .story
                .nodes
                .iter()
                .find(|n| n.id == entry.node_id)
                .expect("checkpoint node");
            if let Some(art) = clannad_remake::assets::art(&node.background) {
                f.image([x + 8., y + 8., 112., 63.], art.texture, 1.);
            } else {
                let scene = if node.background.is_empty() {
                    node.scene
                } else {
                    resource_scene(&node.background)
                };
                f.image(
                    [x + 8., y + 8., 112., 63.],
                    crate::render::scene_texture(scene),
                    1.,
                );
            }
            f.text(
                format!("checkpoint{i}"),
                &entry.label,
                [x + 138., y + 10., 365., 32.],
                23.,
                if hover { ROSE } else { INK },
            );
            f.text(
                format!("checkpoint_detail{i}"),
                &entry.detail,
                [x + 138., y + 45., 365., 27.],
                15.,
                MUTED,
            );
            self.buttons.push(Button {
                rect,
                action: Action::Jump(entry.node_id.clone()),
            });
        }
        let pages = self.review_page_count();
        self.button(
            f,
            "review_prev",
            "上一页",
            [110., 590., 160., 43.],
            Action::ReviewPage(-1),
            self.review_page > 0,
            false,
        );
        f.text(
            "review_page",
            format!("{} / {}", self.review_page + 1, pages),
            [545., 600., 160., 30.],
            18.,
            MUTED,
        );
        self.button(
            f,
            "review_next",
            "下一页",
            [1000., 590., 160., 43.],
            Action::ReviewPage(1),
            self.review_page + 1 < pages,
            false,
        );
    }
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
    fn continue_lists_all_checkpoints_and_nested_back_returns_to_hub() {
        let (mut ui, _) = ui("navigation");
        ui.perform(Action::Open(View::Continue));
        assert!(ui.title_background());
        for group in 0..3 {
            ui.perform(Action::ReviewGroup(group));
            let mut shown = 0;
            for _ in 0..ui.review_page_count() {
                ui.frame();
                shown += ui
                    .buttons
                    .iter()
                    .filter(|b| matches!(b.action, Action::Jump(_)))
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
            ui.perform(Action::Jump(c.node_id.clone()));
            assert_eq!(ui.engine.node().id, c.node_id);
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
}
