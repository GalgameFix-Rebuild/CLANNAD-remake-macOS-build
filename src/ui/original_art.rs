//! Select the artwork source independently of an optional local audio import.
use super::{Frame, Ui};
use crate::{
    audio::setup,
    render::{
        Rect,
        original_art::{Pack, fit},
    },
};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
};

#[derive(Default)]
pub(super) struct Selection {
    pub pack: Option<Arc<Pack>>,
    candidate: Option<PathBuf>,
    scan: Option<mpsc::Receiver<(PathBuf, anyhow::Result<Pack>)>>,
    picker: Option<setup::Job>,
    choose_on_failure: bool,
}

impl Selection {
    pub(super) fn busy(&self) -> bool {
        self.scan.is_some() || self.picker.is_some()
    }
}

impl Ui {
    pub(crate) fn artwork_directory(&mut self, directory: Option<&Path>) {
        if let Some(root) = directory.filter(|p| !p.ends_with("assets/audio/imported/current")) {
            self.artwork.candidate = Some(root.to_owned());
        }
    }
    pub(crate) fn resume_artwork(&mut self) {
        // A completed audio import may make the audio configuration point at its
        // own copy on the next launch. Keep the installation for future art switches.
        if self.settings.original_art_directory.is_none()
            && let Some(root) = &self.artwork.candidate
        {
            self.settings.original_art_directory = Some(root.clone());
            self.save_settings();
        }
        if self.settings.original_art {
            self.select_original_art(false);
        }
    }
    pub(super) fn select_original_art(&mut self, interactive: bool) {
        if self.artwork.scan.is_some() || self.artwork.picker.is_some() {
            return;
        }
        if self.artwork.pack.is_some() {
            self.settings.original_art = true;
            self.save_settings();
            return;
        }
        let path = self
            .settings
            .original_art_directory
            .clone()
            .filter(|p| p.is_dir())
            .or_else(|| self.artwork.candidate.clone());
        if let Some(path) = path {
            self.scan_artwork(path, interactive);
        } else if interactive {
            self.artwork.picker = Some(setup::choose_directory(None, None));
        } else {
            self.artwork_error("请选择原版游戏目录以使用原版美术".into());
        }
    }
    fn scan_artwork(&mut self, path: PathBuf, choose_on_failure: bool) {
        let (tx, rx) = mpsc::channel();
        self.artwork.choose_on_failure = choose_on_failure;
        self.artwork.scan = Some(rx);
        std::thread::spawn(move || {
            let pack = Pack::open(&path);
            let _ = tx.send((path, pack));
        });
    }
    fn artwork_error(&mut self, message: String) {
        self.settings.original_art = false;
        self.artwork.pack = None;
        self.save_settings();
        self.notify(message);
    }
    pub(super) fn poll_artwork(&mut self) {
        if let Some(setup::Event::Picked(result)) = self
            .artwork
            .picker
            .as_ref()
            .and_then(|j| j.receiver.try_recv().ok())
        {
            self.artwork.picker = None;
            match result {
                Ok(Some(path)) => self.scan_artwork(path, false),
                Ok(None) => {}
                Err(e) => self.notify(e),
            }
        }
        if let Some((path, result)) = self.artwork.scan.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.artwork.scan = None;
            match result {
                Ok(pack) => {
                    self.artwork.pack = Some(Arc::new(pack));
                    self.settings.original_art_directory = Some(path);
                    self.settings.original_art = true;
                    self.save_settings();
                }
                Err(e) => {
                    self.artwork_error(format!("原版美术不可用：{e}"));
                    if self.artwork.choose_on_failure {
                        self.artwork.picker = Some(setup::choose_directory(Some(path), None));
                    }
                }
            }
        }
        let error = self
            .artwork
            .pack
            .as_ref()
            .and_then(|pack| pack.failure.lock().unwrap().take());
        if let Some(error) = error {
            self.artwork_error(format!("原版美术读取失败，已恢复重绘：{error}"));
        }
    }
    pub(super) fn cancel_artwork_selection(&mut self) {
        self.artwork.scan = None;
        self.artwork.picker = None;
        self.settings.original_art = false;
    }
}

impl Frame {
    pub(super) fn picture_in(
        &mut self,
        id: &str,
        texture: usize,
        bounds: Rect,
        standard_size: [f32; 2],
        alpha: f32,
    ) -> Rect {
        let original = self.original_pack.as_ref().and_then(|p| p.picture(id));
        let rect = fit(bounds, original.map_or(standard_size, |(_, size)| size));
        self.image(rect, texture, alpha);
        self.quads.last_mut().unwrap().original = original.map(|(k, _)| k);
        rect
    }

    /// A backdrop is fitted to the original logical canvas, while a sprite retains its
    /// transparent canvas and native size. Direction code adds stage offsets afterwards.
    pub(super) fn story_image(
        &mut self,
        id: &str,
        texture: usize,
        rect: Rect,
        alpha: f32,
        sprite: bool,
    ) {
        self.image(rect, texture, alpha);
        let Some(pack) = &self.original_pack else {
            return;
        };
        let Some((key, size)) = pack.picture(id) else {
            return;
        };
        let q = self.quads.last_mut().unwrap();
        let [x, y, w, h] = if sprite {
            [(1280. - size[0]) * 0.5, 960. - size[1], size[0], size[1]]
        } else {
            fit([0., 0., 1280., 960.], size)
        };
        q.rect = [x, y * 0.75, w, h * 0.75];
        q.original = Some(key);
    }

    /// The ordinary stage already uses 720 vertical units and 1280 horizontal units.
    pub(super) fn pillarbox_stage(&mut self, start: (usize, usize)) {
        let Some(pack) = &self.original_pack else {
            return;
        };
        for q in &mut self.quads[start.0..] {
            q.rect[0] = 160. + q.rect[0] * 0.75;
            q.rect[2] *= 0.75;
            q.pivot[0] = 160. + q.pivot[0] * 0.75;
            // Calendar vignettes, graphic captions and other directed layers also use
            // chapter textures. Keep their effect bounds, fitting the entire original.
            if q.original.is_none()
                && let Some(art) = clannad_remake::assets::CHAPTER_ART
                    .first()
                    .and_then(|first| q.texture.checked_sub(first.texture))
                    .and_then(|n| clannad_remake::assets::CHAPTER_ART.get(n))
                && let Some(key) = pack.key(art.resource)
                && let Some(size) = pack.size(key)
            {
                q.rect = fit(q.rect, size);
                q.original = Some(key);
            }
        }
        for t in &mut self.text[start.1..] {
            t.rect[0] = 160. + t.rect[0] * 0.75;
            t.rect[2] *= 0.75;
            let clip = t.clip.unwrap_or([0., 0., 1280., 720.]);
            let left = (160. + 0.75 * clip[0]).max(160.);
            let right = (160. + 0.75 * (clip[0] + clip[2])).min(1120.);
            t.clip = Some([left, clip[1], (right - left).max(0.), clip[3]]);
        }
        self.rect([0., 0., 160., 720.], [0., 0., 0., 1.]);
        self.rect([1120., 0., 160., 720.], [0., 0., 0., 1.]);
    }
}
