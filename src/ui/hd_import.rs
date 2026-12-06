//! macOS's optional ZIP picker and a modal, original installation guide.
//! No game resources are read, copied, or extracted by this UI layer.
use super::{Action, Frame, INK, MUTED, Rect, Ui, View, contains, settings::SettingChange};
use crate::render::{HD_HELP_TEXTURE, hd_art};
use std::sync::mpsc;

const HELP_RECT: Rect = [80., 45., 1120., 630.];
const CLOSE_RECT: Rect = [1144., 56., 42., 42.];

#[derive(Default)]
pub(super) struct State {
    pub help: bool,
    job: Option<mpsc::Receiver<Outcome>>,
}

enum Outcome {
    #[cfg(target_os = "macos")]
    Cancelled,
    Selected(anyhow::Result<()>),
    Removed(anyhow::Result<()>),
}

impl Ui {
    pub(super) fn open_hd_help(&mut self) {
        if self.view != View::Settings || self.settings_tab != 0 || self.panel.reset.is_some() {
            return;
        }
        self.finish_slider();
        self.panel.focus = None;
        self.buttons.clear();
        self.hd_import.help = true;
    }

    pub(super) fn close_hd_help(&mut self) {
        self.hd_import.help = false;
        self.buttons.clear();
        self.panel.focus = None;
    }

    pub(super) fn hd_help_click(&mut self) {
        if contains(CLOSE_RECT, self.cursor) || !contains(HELP_RECT, self.cursor) {
            self.close_hd_help();
        }
    }

    pub(super) fn draw_hd_help(&mut self, f: &mut Frame) {
        if !self.hd_import.help { return; }
        // The modal is composed after menu transforms: hit testing and visuals
        // share the viewport, irrespective of menu animation or window scale.
        self.buttons.clear();
        self.panel.sliders.clear();
        f.begin_overlay();
        f.rect([0., 0., crate::render::W, crate::render::H], [0.04, 0.08, 0.13, 0.75]);
        f.image(HELP_RECT, HD_HELP_TEXTURE, 1.);
        let hovered = contains(CLOSE_RECT, self.cursor);
        f.rect(CLOSE_RECT, if hovered { [0.82, 0.88, 0.94, 1.] } else { [0.94, 0.95, 0.97, 0.95] });
        f.quads.last_mut().unwrap().rounding = [21., 0.];
        // Two strokes make a real close control without depending on font glyphs.
        for (start, end) in [([1157., 69.], [1173., 85.]), ([1173., 69.], [1157., 85.])] {
            let dx: f32 = end[0] - start[0];
            let dy: f32 = end[1] - start[1];
            let length = dx.hypot(dy);
            let center = [(start[0] + end[0]) / 2., (start[1] + end[1]) / 2.];
            f.rect([center[0] - length / 2., center[1] - 1.5, length, 3.], [0.12, 0.22, 0.35, 1.]);
            let q = f.quads.last_mut().unwrap();
            q.rotation = dy.atan2(dx);
            q.pivot = center;
        }
    }

    pub(super) fn draw_hd_import_controls(&mut self, f: &mut Frame, y: f32, original: bool) {
        let status = hd_art::zip_status();
        let available = hd_art::available();
        let busy = self.hd_import.job.is_some();
        let restoring = hd_art::restoring();
        let enabled = available && self.settings.hd_art;
        self.labeled_settings_toggle(f, "hd_art", [375., y, 108., 40.],
            if enabled { "开启" } else { "关闭" }, enabled,
            (!original && !busy && !restoring).then_some(Action::Setting(SettingChange::HdArt)));
        let has_zips = !status.selected.is_empty();
        self.settings_button(f, "hd_choose_zip", if has_zips { "更换资源包" } else { "选择资源包" },
            [505., y, 145., 40.], Action::HdChoose(false), !busy, false);
        self.settings_button(f, "hd_help", "?", [657., y, 40., 40.], Action::HdHelp, true, false);
        if has_zips {
            self.settings_button(f, "hd_append_zip", "补充", [705., y, 72., 40.],
                Action::HdChoose(true), !busy, false);
        }
        // A damaged record has no usable selected paths, but must remain
        // clearable without forcing the player to mount another ZIP first.
        if has_zips || status.incomplete || restoring {
            self.settings_button(f, "hd_remove_zip", "移除", [784., y, 72., 40.],
                Action::HdRemove, !busy, false);
        }
        let summary = if busy { "正在校验…".into() }
            else if restoring { "正在恢复高清包…".into() }
            else if original { "仅用于重绘美术".into() }
            else if has_zips {
                format!("{}/{} 个 ZIP · {}", status.accessible, status.selected.len(),
                    if status.incomplete { "资源不完整" } else { "完整" })
            } else if status.incomplete { "资源记录无效".into() }
            else if available { "已安装解压版".into() }
            else { "未安装高清包".into() };
        f.text("hd_zip_status", &summary, [864., y + 9., 304., 30.], 16., if busy { INK } else { MUTED });
    }

    pub(super) fn choose_hd_zips(&mut self, append: bool) {
        if self.view != View::Settings || self.settings_tab != 0 || self.hd_import.job.is_some() { return; }
        #[cfg(target_os = "macos")]
        {
            let mut dialog = rfd::FileDialog::new().set_title("选择官方高清素材 ZIP")
                .add_filter("ZIP", &["zip"]);
            if let Some(folder) = hd_art::zip_status().selected.first().and_then(|p| p.parent()) {
                if folder.is_dir() { dialog = dialog.set_directory(folder); }
            }
            let (tx, rx) = mpsc::channel();
            // As with the original-resource picker, rfd marshals the AppKit
            // panel to the main thread; archive validation runs on this worker.
            let result = std::thread::Builder::new().name("hd-zip-picker".into()).spawn(move || {
                let outcome = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| dialog.pick_files())) {
                    Ok(Some(paths)) if !paths.is_empty() => Outcome::Selected(hd_art::select_zips(paths, append)),
                    Ok(_) => Outcome::Cancelled,
                    Err(_) => Outcome::Selected(Err(anyhow::anyhow!("无法打开系统文件选择器"))),
                };
                let _ = tx.send(outcome);
            });
            match result {
                Ok(_) => self.hd_import.job = Some(rx),
                Err(error) => self.notify(format!("无法启动高清素材选择：{error}")),
            }
        }
        #[cfg(not(target_os = "macos"))]
        { let _ = append; }
    }

    pub(super) fn remove_hd_zips(&mut self) {
        if self.view != View::Settings || self.settings_tab != 0 || self.hd_import.job.is_some() { return; }
        #[cfg(target_os = "macos")]
        {
            let (tx, rx) = mpsc::channel();
            match std::thread::Builder::new().name("hd-zip-remove".into()).spawn(move || {
                let _ = tx.send(Outcome::Removed(hd_art::remove_zips()));
            }) {
                Ok(_) => self.hd_import.job = Some(rx),
                Err(error) => self.notify(format!("无法移除高清素材：{error}")),
            }
        }
    }

    pub(super) fn poll_hd_import(&mut self) {
        let Some(job) = self.hd_import.job.as_ref() else { return; };
        let outcome = match job.try_recv() {
            Ok(value) => value,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Outcome::Selected(Err(anyhow::anyhow!("高清素材校验已中断"))),
        };
        self.hd_import.job = None;
        match outcome {
            #[cfg(target_os = "macos")]
            Outcome::Cancelled => {}
            Outcome::Selected(Ok(())) => {
                self.finish_hd_selection(true, "高清素材已就绪");
            }
            Outcome::Removed(Ok(())) => {
                self.finish_hd_selection(false, "已取消 ZIP 选择（原文件保留）");
            }
            Outcome::Selected(Err(error)) | Outcome::Removed(Err(error)) => {
                self.notify(format!("高清素材操作失败：{error}"));
            }
        }
    }

    fn finish_hd_selection(&mut self, enabled: bool, message: &str) {
        self.settings.hd_art = enabled;
        match self.settings.save(&self.settings_path) {
            Ok(()) => self.notify(message),
            Err(error) => self.notify(format!("{message}；本次开关已应用，但设置保存失败：{error}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::{event::MouseButton, keyboard::{Key, NamedKey}};

    #[test]
    fn hd_selection_reports_settings_write_failure() {
        let (mut ui, path) = super::super::tests::temporary_ui("hd-save-failure");
        // A directory at the intended file path makes replacement fail even
        // when tests run as a user with elevated filesystem permissions.
        let blocked = path.join("blocked-settings");
        std::fs::create_dir_all(&blocked).unwrap();
        ui.settings_path = blocked;
        ui.finish_hd_selection(true, "高清素材已就绪");
        assert!(ui.settings.hd_art);
        assert!(ui.toast.as_ref().unwrap().0.contains("设置保存失败"));
        let _ = std::fs::remove_dir_all(path);
    }

    #[test]
    fn hd_help_modal_dismissal_and_input_isolation() {
        let (mut ui, path) = super::super::tests::temporary_ui("hd-help");
        ui.perform(Action::Open(View::Settings));
        ui.perform(Action::SettingsTab(0));
        ui.settings.no_window_animation = true;
        let prior_tab = ui.settings_tab;
        let mut controls = Frame::default();
        ui.draw_hd_import_controls(&mut controls, 332., false);
        assert!(ui.buttons.iter().any(|b| matches!(b.action, Action::HdChoose(false))));
        assert!(ui.buttons.iter().any(|b| matches!(b.action, Action::HdHelp)
            && b.rect == [657., 332., 40., 40.]));

        ui.perform(Action::HdHelp);
        assert!(ui.hd_import.help);
        let frame = ui.frame();
        assert!(frame.overlay_start.is_some());
        assert!(frame.quads.iter().any(|q| q.texture == HD_HELP_TEXTURE && q.rect == HELP_RECT));
        assert!(ui.buttons.is_empty());
        assert!(ui.panel.sliders.is_empty());

        // Underlying controls and clicks on the infographic cannot activate.
        ui.perform(Action::SettingsTab(3));
        assert_eq!(ui.settings_tab, prior_tab);
        ui.pointer_moved((500., 400.));
        ui.mouse_pressed(MouseButton::Left);
        ui.mouse_released(MouseButton::Left, &[]);
        assert!(ui.hd_import.help);
        ui.key_pressed(&Key::Named(NamedKey::Enter));
        assert!(ui.hd_import.help);

        // Click the empty backdrop, not the image.
        ui.pointer_moved((20., 20.));
        ui.mouse_released(MouseButton::Left, &[]);
        assert!(!ui.hd_import.help);
        assert_eq!(ui.view, View::Settings);

        // The real drawn close control and Escape both close the same modal.
        ui.perform(Action::HdHelp);
        ui.pointer_moved((CLOSE_RECT[0] + 10., CLOSE_RECT[1] + 10.));
        ui.mouse_released(MouseButton::Left, &[]);
        assert!(!ui.hd_import.help);
        ui.perform(Action::HdHelp);
        ui.key_pressed(&Key::Named(NamedKey::Escape));
        assert!(!ui.hd_import.help);
        assert_eq!(ui.view, View::Settings);
        assert_eq!(ui.settings_tab, prior_tab);

        let _ = std::fs::remove_dir_all(path);
    }
}
