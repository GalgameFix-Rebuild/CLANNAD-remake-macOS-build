//! Preview recorded stages on a separate clock. Commit only the destination visit.
use super::*;

const FIRST_HOLD: u64 = 230;
const TARGET_HOLD: u64 = 220;
const LANDING: u64 = 505;
const CARD_X: f32 = 96.;
const CARD_BOTTOM: f32 = 640.;
const CARD_WIDTH: f32 = 620.;
const LINE_WIDTH: f32 = CARD_WIDTH - 48.;
const LINE_SIZE: f32 = 24.;

pub(super) struct Rewind {
    from: usize,
    to: usize,
    at: usize,
    elapsed: u64,
    pace: u64,
    body_height: f32,
}

impl Rewind {
    fn new(rows: &[Row], to: usize, mode: TextMode, fonts: &crate::fonts::FontPreferences) -> Self {
        let from = rows.len() - 1;
        let body_height = rows[to..]
            .iter()
            .map(|row| {
                text::text_height(&row.lines[0], &row.lines[1], mode, LINE_WIDTH, LINE_SIZE, 1, fonts)
            })
            .fold(0., f32::max)
            .min(350.);
        Self {
            from,
            to,
            at: from,
            elapsed: 0,
            pace: (1250 / (from - to).max(1) as u64).clamp(78, 195),
            body_height,
        }
    }

    fn hold(&self) -> u64 {
        if self.at == self.to {
            TARGET_HOLD + LANDING
        } else if self.at == self.from {
            FIRST_HOLD
        } else {
            self.pace + 3usize.saturating_sub(self.at - self.to) as u64 * 48
        }
    }

    fn tick(&mut self, delta: u64) -> bool {
        self.elapsed = self.elapsed.saturating_add(delta);
        while self.elapsed >= self.hold() {
            if self.at == self.to {
                return true;
            }
            self.elapsed -= self.hold();
            self.at -= 1;
        }
        false
    }

    fn landing(&self) -> f32 {
        if self.at != self.to {
            return 0.;
        }
        let t = (self.elapsed.saturating_sub(TARGET_HOLD) as f32 / LANDING as f32).min(1.);
        t * t * (3. - 2. * t)
    }
}

impl History {
    pub(in crate::ui) fn rewinding(&self) -> bool {
        self.rewind.is_some()
    }

    pub(in crate::ui) fn tick_rewind(&mut self, delta: u64) -> bool {
        self.rewind.as_mut().is_some_and(|r| r.tick(delta))
    }
}

fn mix(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

fn mix_rect(a: Rect, b: Rect, t: f32) -> Rect {
    std::array::from_fn(|i| mix(a[i], b[i], t))
}

fn fade(mut ink: [u8; 4], alpha: f32) -> [u8; 4] {
    ink[3] = (ink[3] as f32 * alpha) as u8;
    ink
}

impl Ui {
    fn history_snapshot(&self, index: usize) -> Option<&PlaybackSnapshot> {
        self.direction_history.get(index).or_else(|| {
            (index == self.direction_history.len())
                .then_some(self.history.current.as_ref())
                .flatten()
        })
    }

    pub(in crate::ui) fn begin_history_jump(&mut self, index: usize) {
        if self.view != View::History
            || self.history.languages_open
            || index >= self.history.rows.len()
        {
            return;
        }
        self.audio.stop_preview();
        self.buttons.clear();
        self.history.rewind = Some(Rewind::new(&self.history.rows, index, self.history.mode, &self.font_preferences));
        if self.settings.no_window_animation || index + 1 == self.history.rows.len() {
            self.finish_history_jump();
        }
    }

    pub(in crate::ui) fn finish_history_jump(&mut self) {
        let Some(reel) = self.history.rewind.take() else {
            return;
        };
        let index = reel.to;
        let row = &self.history.rows[index];
        let Some(saved) = self.history_snapshot(index).cloned() else {
            return;
        };
        if let Err(err) = self.director.restore(saved, &row.id) {
            self.notify(format!("无法回到这句台词：{err}"));
            return;
        }
        if index < self.direction_history.len() {
            self.engine.rollback_to(index);
            self.direction_history.truncate(index);
        }
        self.timeline.journal.rewind(&self.director.snapshot());
        self.install_story_globals();
        self.departure = Some(self.director.snapshot());
        self.stop_skipping();
        self.automatic = false;
        self.choices = Default::default();
        self.line_changed();
        self.reveal_all = true;
        self.navigation.clear();
        self.view = View::Play;
        self.menu.change(View::Play, false);
        self.menu.tick(0, false);
        self.history = History::default();
        self.last_tick = Instant::now();
        self.submillis_us = 0;
        self.sync_audio(true);
        self.audio.resume_scene_audio();
    }

    fn draw_recorded_stage(
        &self,
        f: &mut Frame,
        snap: &PlaybackSnapshot,
        rect: Rect,
        alpha: f32,
        key: &str,
    ) {
        let start = (f.quads.len(), f.text.len());
        self.draw_story_stage(f, &snap.state, snap.now_ms, false, true);
        self.draw_story_overlays(f, &snap.state, snap.now_ms);
        let scale = (rect[2] / 1280.).max(rect[3] / 720.);
        let x = rect[0] + (rect[2] - 1280. * scale) * 0.5;
        let y = rect[1] + (rect[3] - 720. * scale) * 0.5;
        for q in &mut f.quads[start.0..] {
            q.rect = [
                x + q.rect[0] * scale,
                y + q.rect[1] * scale,
                q.rect[2] * scale,
                q.rect[3] * scale,
            ];
            q.pivot = [x + q.pivot[0] * scale, y + q.pivot[1] * scale];
            q.rounding = q.rounding.map(|v| v * scale);
            q.tint[3] *= alpha;
            q.bottom_tint[3] *= alpha;
        }
        for t in &mut f.text[start.1..] {
            t.id.insert_str(0, key);
            t.rect[0] = x + t.rect[0] * scale;
            t.rect[1] = y + t.rect[1] * scale;
            t.presentation_scale *= scale;
            t.clip = t
                .clip
                .map(|[cx, cy, w, h]| [x + cx * scale, y + cy * scale, w * scale, h * scale]);
            t.color = fade(t.color, alpha);
        }
    }

    pub(in crate::ui) fn draw_history_rewind(&mut self, f: &mut Frame) {
        let reel = self.history.rewind.as_ref().unwrap();
        let snap = self
            .history_snapshot(reel.at)
            .expect("backlog row has a recorded stage");
        let landing = reel.landing();
        let sheet = mix_rect(SHEET, [0., 0., 1280., 720.], landing);
        f.frost = Some((f.quads.len(), f.text.len(), 1. - landing));
        f.underlay_clip = Some(sheet);
        let mut alpha = 1.;
        if reel.at < reel.from && reel.elapsed < 110 {
            let previous = self.history_snapshot(reel.at + 1).unwrap();
            if previous.state.resource != snap.state.resource
                || previous.state.portraits != snap.state.portraits
                || previous.state.effects.composition != snap.state.effects.composition
            {
                self.draw_recorded_stage(f, previous, sheet, 1., "reel.out.");
                alpha = (reel.elapsed as f32 / reel.hold().min(110) as f32).min(1.);
            }
        }
        self.draw_recorded_stage(f, snap, sheet, alpha, "reel.in.");
        f.menu_underlay_end = Some((f.quads.len(), f.text.len()));

        let row = &self.history.rows[reel.at];
        let mode = self.history.mode;
        let p = primary_index(mode);
        let story = text::story_dialogue_blocks(
            &row.lines[0],
            &row.lines[1],
            self.settings.text_mode,
            row.size, &f.fonts,
        );
        let band = story[0].rect[1] - 16.;
        let band_alpha = landing * self.settings.window_opacity;
        f.vertical_gradient(
            [0., band - 36., 1280., 36.],
            [0.025, 0.065, 0.14, 0.],
            [0.025, 0.065, 0.14, band_alpha],
        );
        f.rect(
            [0., band, 1280., 720. - band],
            [0.025, 0.065, 0.14, band_alpha],
        );

        let card_height = reel.body_height + 108.;
        let y = CARD_BOTTOM - card_height;
        let x = CARD_X + 24.;
        let paper = 1. - landing;
        let rect = [CARD_X, y, CARD_WIDTH, card_height];
        f.rect(
            [rect[0] + 2., y + 4., CARD_WIDTH, card_height],
            [0.05, 0.10, 0.08, 0.14 * paper],
        );
        f.quads.last_mut().unwrap().rounding = [20., 0.];
        f.rect(rect, [0.94, 0.96, 0.91, 0.96 * paper]);
        f.quads.last_mut().unwrap().rounding = [20., 0.];
        return_arrow(f, x, y + 24., [0.20, 0.40, 0.30, paper]);
        f.text(
            "reel.target",
            format!("回溯至第 {} 条", reel.to + 1),
            [x + 24., y + 13., 265., 25.],
            14.,
            fade(QUIET, paper),
        );
        let name = if row.names[p].is_empty() {
            if p == 1 { "地の文" } else { "旁白" }
        } else {
            &row.names[p]
        };
        f.text(
            "reel.name",
            name,
            [x, y + 39., LINE_WIDTH, 26.],
            16.,
            fade(ROSE, paper),
        );
        f.text.last_mut().unwrap().font = mode.primary();
        let body_y = y + 63.;
        let height =
            text::text_height(&row.lines[0], &row.lines[1], mode, LINE_WIDTH, LINE_SIZE, 1, &f.fonts)
                .min(reel.body_height);
        let mut lines = text::language_blocks(
            &row.lines[0],
            &row.lines[1],
            mode,
            [x, body_y, LINE_WIDTH, height],
            LINE_SIZE,
            1, &f.fonts,
        );
        lines.sort_by_key(|line| line.target != mode.primary());
        let mut line_y = body_y;
        for (i, line) in lines.iter().enumerate() {
            let mut rect = line.rect;
            rect[1] = line_y;
            line_y += rect[3] + 6.;
            let ink = if i == 0 { PAPER_INK } else { QUIET };
            let dest = story.iter().find(|b| b.target == line.target);
            let (rect, size, color) = if let Some(dest) = dest {
                let color = std::array::from_fn(|i| {
                    mix(ink[i] as f32, [242., 246., 254., 255.][i], landing) as u8
                });
                (
                    mix_rect(rect, dest.rect, landing),
                    mix(line.size, dest.size, landing),
                    color,
                )
            } else {
                (rect, line.size, fade(ink, paper))
            };
            f.text(format!("reel.line{i}"), &line.text, rect, size, color);
            f.text.last_mut().unwrap().font = line.target;
            f.text.last_mut().unwrap().font_size_is_final = true;
        }
        if landing > 0. {
            for line in &story {
                if lines.iter().all(|b| b.target != line.target) {
                    f.text(
                        "reel.translation",
                        &line.text,
                        line.rect,
                        line.size,
                        fade([242, 246, 254, 255], landing),
                    );
                    f.text.last_mut().unwrap().font = line.target;
                    f.text.last_mut().unwrap().font_size_is_final = true;
                }
            }
        }

        let footer = CARD_BOTTOM - 34.;
        f.text(
            "reel.position",
            format!("第 {} 条", reel.at + 1),
            [x, footer, 94., 26.],
            14.,
            fade(QUIET, paper),
        );
        let track = [x + 91., footer + 12., LINE_WIDTH - 186., 1.5];
        f.rect(track, [0.34, 0.46, 0.39, 0.24 * paper]);
        let remaining = (reel.at - reel.to) as f32 / (reel.from - reel.to).max(1) as f32;
        f.rect(
            [track[0], track[1], track[2] * remaining, track[3]],
            [0.18, 0.43, 0.32, paper],
        );
        let skip = [x + LINE_WIDTH - 86., footer - 4., 86., 32.];
        control(
            f,
            "reel.skip",
            "跳过回溯",
            [skip[0], footer - 1., skip[2], 26.],
            fade(
                if contains(skip, self.cursor) {
                    PAPER_INK
                } else {
                    QUIET
                },
                paper,
            ),
        );
        self.buttons.push(Button {
            rect: skip,
            action: Action::FinishHistoryJump,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clannad_remake::direction::Gate;
    use winit::event::MouseButton;

    #[test]
    fn rewind_replays_recorded_stages_then_resumes_at_the_original_gate() {
        let (mut ui, dir) = crate::ui::tests::temporary_ui("history-rewind-stages");
        ui.perform(Action::Jump("hill.00640".into()));
        let first = ui.director.snapshot();
        ui.perform(Action::Advance);
        while let Gate::Time { until_ms, .. } = ui.director.gate {
            let cues = ui.director.tick(until_ms - ui.director.now_ms);
            ui.apply_cues(cues);
        }
        assert_eq!(ui.engine.node().id, "hill.breeze");
        let latest = ui.director.snapshot();
        assert_ne!(latest.state.resource, first.state.resource);
        ui.perform(Action::Open(View::History));
        ui.menu.tick(500, true);
        ui.perform(Action::HistoryLanguage(TextMode::Japanese));
        ui.frame();
        let rect = ui
            .buttons
            .iter()
            .find(|b| matches!(b.action, Action::HistoryJump(0)))
            .unwrap()
            .rect;
        ui.pointer_moved((rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5));
        ui.mouse_released(MouseButton::Left, &[]);
        assert!(ui.history.rewinding());
        let before = ui.frame();
        assert!(
            before
                .text
                .iter()
                .any(|t| t.id == "reel.position" && t.value == "第 2 条")
        );
        assert!(
            !ui.history
                .tick_rewind(FIRST_HOLD + TARGET_HOLD + LANDING / 2)
        );
        let landing = ui.frame();
        assert!(
            landing
                .text
                .iter()
                .any(|t| t.id == "reel.position" && t.value == "第 1 条")
        );
        assert!(
            landing
                .text
                .iter()
                .any(|t| t.id == "reel.line0" && t.font == FontTarget::Japanese)
        );
        assert!(
            landing
                .text
                .iter()
                .any(|t| t.id == "reel.translation" && t.font == FontTarget::Game)
        );
        assert!(landing.underlay_clip.unwrap()[0] < SHEET[0]);
        assert_eq!(ui.director.snapshot(), latest);
        assert_eq!(ui.engine.node().id, "hill.breeze");
        ui.last_tick -= std::time::Duration::from_millis(LANDING);
        ui.update();
        assert_eq!(ui.view, View::Play);
        assert!(ui.complete());
        assert_eq!(ui.director.snapshot(), first);
        assert_eq!(ui.engine.node().id, "hill.00640");
        assert!(ui.direction_history.is_empty());
        assert!(!ui.menu.closing());
        ui.perform(Action::Advance);
        while let Gate::Time { until_ms, .. } = ui.director.gate {
            let cues = ui.director.tick(until_ms - ui.director.now_ms);
            ui.apply_cues(cues);
        }
        assert_eq!(ui.engine.node().id, "hill.breeze");
        assert_eq!(ui.direction_history, vec![first]);
        if dir.exists() {
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn rewind_from_pause_can_skip_rechoose_and_round_trip_a_save() {
        let (mut ui, dir) = crate::ui::tests::temporary_ui("history-rewind-choice");
        ui.perform(Action::Jump("chapter1.02520".into()));
        let prompt = ui.director.snapshot();
        ui.perform(Action::Advance);
        assert_eq!(ui.director.choice_options().len(), 2);
        // Legacy saves may keep the choice but omit the current line's bookmark.
        ui.save(2);
        let mut old_save = persistence::read_snapshot(&ui.slot(2)).unwrap();
        old_save.direction_pending = None;
        persistence::write_snapshot(&ui.slot(2), &old_save).unwrap();
        ui.load(2);
        assert_eq!(ui.director.choice_options().len(), 2);
        // The live gate now holds a choice; its backlog row must restore the spoken prompt.
        ui.perform(Action::Open(View::History));
        ui.perform(Action::HistoryJump(0));
        assert_eq!(ui.director.snapshot(), prompt);
        ui.perform(Action::Advance);
        ui.perform(Action::Choice(0));
        assert_eq!(ui.engine.node().id, "chapter1.02900");
        ui.perform(Action::Open(View::Pause));
        ui.perform(Action::Open(View::History));
        ui.perform(Action::HistoryJump(0));
        ui.key_pressed(&Key::Named(NamedKey::Escape));
        assert_eq!(ui.view, View::Play);
        assert!(ui.navigation.is_empty());
        assert_eq!(ui.director.snapshot(), prompt);
        ui.perform(Action::Advance);
        ui.perform(Action::Choice(1));
        assert_ne!(ui.engine.node().id, "chapter1.02900");
        ui.save(1);
        let chosen = ui.director.snapshot();
        ui.perform(Action::Jump("hill.girl".into()));
        ui.load(1);
        assert_eq!(ui.director.snapshot(), chosen);
        ui.settings.no_window_animation = true;
        ui.perform(Action::Open(View::History));
        ui.perform(Action::HistoryJump(0));
        assert_eq!(ui.director.snapshot(), prompt);
        assert_eq!(ui.view, View::Play);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
