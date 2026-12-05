//! Original CG album order, including the script's non-alphabetical variations.
mod layout;
use super::*;
use crate::render::scene_texture;
use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
    sync::LazyLock,
    time::Duration,
};
use winit::keyboard::{Key, NamedKey};

const VISIBLE: usize = 8;
const INTERVAL: u64 = 4000;
const DISSOLVE: u64 = 190;
const COMPARE: Rect = [24., 649., 160., 51.];

#[derive(Deserialize)]
struct Group {
    title: &'static str,
    section: &'static str,
    frames: Vec<&'static str>,
    dark: u16,
}
struct Picture {
    texture: usize,
    size: [f32; 2],
    tile: usize,
}
struct Album {
    groups: Vec<Group>,
    pictures: HashMap<&'static str, Picture>,
    by_texture: HashMap<usize, &'static str>,
}
static ALBUM: LazyLock<Album> = LazyLock::new(|| {
    let groups: Vec<Group> =
        serde_json::from_str(include_str!("../../assets/cg-gallery/catalog.json"))
            .expect("CG catalog");
    let mut pictures = HashMap::new();
    let mut by_texture = HashMap::new();
    for (tile, &id) in groups.iter().flat_map(|g| &g.frames).enumerate() {
        let (texture, size) = match clannad_remake::assets::art(id) {
            Some(art) => (art.texture, art.size),
            None => (scene_texture(resource_scene(id)), [1672., 941.]),
        };
        pictures.insert(
            id,
            Picture {
                texture,
                size,
                tile,
            },
        );
        by_texture.insert(texture, id);
    }
    Album {
        groups,
        pictures,
        by_texture,
    }
});

#[derive(Clone, Debug)]
pub enum Control {
    Group(usize),
    Frame(usize),
    Step(isize),
    Rotate,
    Enlarge,
    Clean,
}

pub(super) struct State {
    group: usize,
    frame: usize,
    offset: usize,
    playing: bool,
    elapsed: u64,
    clock: u64,
    previous: Option<&'static str>,
    fade: u64,
    full: bool,
    clean: bool,
    compare_mouse: bool,
    compare_key: bool,
    last_frame: Option<usize>,
    folder: PathBuf,
    seen: HashSet<&'static str>,
    retry: Option<Instant>,
}

impl State {
    pub(super) fn load(dir: &Path) -> Self {
        let mut s = Self {
            group: 0,
            frame: 0,
            offset: 0,
            playing: true,
            elapsed: 0,
            clock: 0,
            previous: None,
            fade: DISSOLVE,
            full: false,
            clean: false,
            compare_mouse: false,
            compare_key: false,
            last_frame: None,
            folder: dir.join("seen-cg"),
            seen: HashSet::new(),
            retry: None,
        };
        s.refresh_seen();
        s
    }
    fn refresh_seen(&mut self) {
        if let Ok(files) = fs::read_dir(&self.folder) {
            for file in files.flatten() {
                if let Some((id, _)) = file
                    .file_name()
                    .to_str()
                    .and_then(|name| ALBUM.pictures.get_key_value(name))
                {
                    self.seen.insert(*id);
                }
            }
        }
    }
    pub(super) fn observe_stage(&mut self, f: &Frame) {
        if self
            .retry
            .is_some_and(|t| t.elapsed() < Duration::from_secs(5))
        {
            return;
        }
        for q in f.quads.iter().rev() {
            if q.tint[3] <= 0.001 {
                continue;
            }
            if let Some(&id) = ALBUM.by_texture.get(&q.texture) {
                if !self.seen.contains(id) {
                    // One immutable marker per resource also merges sightings from other instances.
                    if let Err(e) = fs::create_dir_all(&self.folder)
                        .and_then(|_| fs::File::create(self.folder.join(id)))
                    {
                        eprintln!("无法保存 CG 鉴赏记录 {id}：{e}");
                        self.retry = Some(Instant::now());
                        return;
                    }
                    self.seen.insert(id);
                }
            }
            if q.texture == 0
                && q.shape == 0.
                && q.tint[3] >= 1.
                && q.bottom_tint[3] >= 1.
                && q.original.is_none()
                && q.rect[0] <= if f.original_pack.is_some() { 160. } else { 0. }
                && q.rect[1] <= 0.
                && q.rect[0] + q.rect[2]
                    >= if f.original_pack.is_some() {
                        1120.
                    } else {
                        1280.
                    }
                && q.rect[1] + q.rect[3] >= 720.
            {
                break;
            }
        }
    }
    fn current(&self) -> &'static Group {
        &ALBUM.groups[self.group]
    }
    fn id(&self) -> &'static str {
        self.current().frames[self.frame]
    }
    fn shown(&self) -> usize {
        if self.compare_key || self.compare_mouse {
            self.last_frame.unwrap_or(self.frame)
        } else {
            self.frame
        }
    }
    pub(super) fn enter(&mut self, animate: bool) {
        self.refresh_seen();
        self.full = false;
        self.clean = false;
        self.clear_compare();
        self.playing = animate;
        self.elapsed = 0;
        self.previous = None;
        self.last_frame = None;
        self.reveal();
    }
    fn reveal(&mut self) {
        self.offset = self
            .offset
            .clamp(self.group.saturating_sub(VISIBLE - 1), self.group);
    }
    fn select(&mut self, index: usize) {
        if index >= ALBUM.groups.len() {
            return;
        }
        if index != self.group {
            self.previous = Some(self.id());
            self.fade = 0;
            self.group = index;
            self.frame = 0;
            self.last_frame = None;
            self.elapsed = 0;
            self.clear_compare();
        }
        self.reveal();
    }
    fn select_frame(&mut self, index: usize) {
        if index >= self.current().frames.len() {
            return;
        }
        self.elapsed = 0;
        self.clear_compare();
        if index != self.frame {
            self.previous = Some(self.id());
            self.fade = 0;
            self.last_frame = Some(self.frame);
            self.frame = index;
        }
    }
    fn step(&mut self, delta: isize) {
        let len = self.current().frames.len() as isize;
        self.select_frame((self.frame as isize + delta).rem_euclid(len) as usize);
    }
    fn scroll(&mut self, delta: isize) {
        self.offset = self
            .offset
            .saturating_add_signed(delta)
            .min(ALBUM.groups.len().saturating_sub(VISIBLE));
    }
    pub(super) fn tick(&mut self, ms: u64, animate: bool) {
        if self.playing && !self.full && self.current().frames.len() > 1 {
            self.elapsed = self.elapsed.saturating_add(ms);
            if self.elapsed >= INTERVAL {
                self.step(1);
            }
        }
        if animate {
            self.clock = self.clock.saturating_add(ms);
        }
        self.fade = if animate {
            self.fade.saturating_add(ms).min(DISSOLVE)
        } else {
            DISSOLVE
        };
        if self.fade == DISSOLVE {
            self.previous = None;
        }
    }
    pub(super) fn back(&mut self) -> bool {
        self.clear_compare();
        if self.clean {
            self.clean = false;
            true
        } else if self.full {
            self.full = false;
            self.last_frame = None;
            self.elapsed = 0;
            self.previous = None;
            true
        } else {
            false
        }
    }
    pub(super) fn release_mouse(&mut self) -> bool {
        std::mem::take(&mut self.compare_mouse)
    }
    pub(super) fn clear_compare(&mut self) {
        self.compare_mouse = false;
        self.compare_key = false;
    }
}
impl Ui {
    pub(super) fn gallery_control(&mut self, c: Control) {
        if self.view != View::CgGallery {
            return;
        }
        let s = &mut self.cg_gallery;
        match c {
            Control::Group(i) => s.select(i),
            Control::Frame(i) => {
                if !s.full {
                    s.playing = false;
                }
                s.select_frame(i);
            }
            Control::Step(d) => {
                if !s.full {
                    s.playing = false;
                }
                s.step(d);
            }
            Control::Rotate => {
                s.playing = !s.playing;
                s.elapsed = 0;
            }
            Control::Enlarge => {
                s.full = true;
                s.last_frame = None;
                s.clear_compare();
                s.previous = None;
            }
            Control::Clean => {
                s.clean = !s.clean;
                s.clear_compare();
            }
        }
    }
    pub(super) fn gallery_wheel(&mut self, y: f32) {
        let step = if y > 0. { -1 } else { 1 };
        if self.cg_gallery.full {
            self.gallery_control(Control::Step(step));
        } else if self.cursor.0 < layout::RAIL {
            self.cg_gallery.scroll(step * 3);
        }
    }
    pub(super) fn gallery_compare_press(&mut self) -> bool {
        let s = &mut self.cg_gallery;
        if self.view == View::CgGallery
            && s.full
            && !s.clean
            && s.last_frame.is_some()
            && contains(COMPARE, self.cursor)
        {
            s.compare_mouse = true;
            return true;
        }
        false
    }
    pub fn gallery_hit(&self, pointer: (f32, f32)) -> bool {
        self.view == View::CgGallery
            && self
                .buttons
                .iter()
                .any(|button| contains(button.rect, pointer))
    }
    pub fn release_gallery_space(&mut self) {
        self.cg_gallery.compare_key = false;
    }
    pub(super) fn gallery_key(&mut self, key: &Key) -> Option<Signal> {
        let s = &mut self.cg_gallery;
        let Key::Named(k) = key else { return None };
        let action = match k {
            NamedKey::Escape => return Some(self.perform(Action::Back)),
            NamedKey::Space if s.full => {
                s.compare_key = s.last_frame.is_some();
                return Some(Signal::None);
            }
            NamedKey::Space => Control::Rotate,
            NamedKey::Enter if s.full => Control::Clean,
            NamedKey::Enter => Control::Enlarge,
            NamedKey::ArrowLeft => Control::Step(-1),
            NamedKey::ArrowRight => Control::Step(1),
            NamedKey::ArrowDown if !s.full => {
                Control::Group((s.group + 1).min(ALBUM.groups.len() - 1))
            }
            NamedKey::ArrowUp if !s.full => Control::Group(s.group.saturating_sub(1)),
            NamedKey::PageDown if !s.full => {
                Control::Group((s.group + VISIBLE).min(ALBUM.groups.len() - 1))
            }
            NamedKey::PageUp if !s.full => Control::Group(s.group.saturating_sub(VISIBLE)),
            NamedKey::Home if !s.full => Control::Group(0),
            NamedKey::End if !s.full => Control::Group(ALBUM.groups.len() - 1),
            _ => return None,
        };
        self.gallery_control(action);
        Some(Signal::None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gallery_catalog_variations_browse_and_persist_only_story_sightings() {
        assert_eq!(ALBUM.groups.len(), 68);
        assert_eq!(ALBUM.pictures.len(), 174);
        assert_eq!(ALBUM.by_texture.len(), 174);
        assert_eq!(ALBUM.groups[10].frames, ["FGNG17B", "FGNG17A", "FGNG17D"]);
        assert_eq!(ALBUM.groups[38].frames, ["FGFU05", "FGFU06A", "FGFU06B"]);
        let path = std::env::temp_dir().join(format!(
            "cg-gallery-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut s = State::load(&path);
        s.enter(true);
        s.tick(INTERVAL, true);
        assert_eq!(s.frame, 1);
        s.full = true;
        s.select_frame(4);
        s.compare_key = true;
        assert_eq!(s.shown(), 1);
        s.clear_compare();
        assert_eq!(s.shown(), 4);
        s.clean = true;
        assert!(s.back());
        assert!(s.full);
        assert!(s.back());
        assert!(!s.full);
        s.select(67);
        s.scroll(500);
        assert_eq!(s.offset, 60);
        s.tick(INTERVAL, true);
        assert_eq!(s.frame, 0);
        assert!(s.seen.is_empty());
        assert!(!s.folder.exists());
        let mut stage = Frame::default();
        stage.image([0., 0., 1280., 720.], ALBUM.pictures["FGNG01B"].texture, 1.);
        stage.rect([0., 0., 1280., 720.], [0., 0., 0., 1.]);
        s.observe_stage(&stage);
        assert!(s.seen.is_empty());
        stage.quads.pop();
        s.observe_stage(&stage);
        let restored = State::load(&path);
        assert_eq!(restored.seen, HashSet::from(["FGNG01B"]));
        fs::remove_dir_all(path).unwrap();
    }
}
