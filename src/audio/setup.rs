//! Startup availability checks: actual local files plus the player's original installation.
//! Optionally import verified containers into the game directory.
mod background;
mod import;
pub use background::BackgroundImport;
mod index;
mod record;
pub use record::{Saved, remember, remembered};
use super::{music, original::OriginalAudio, sources};
use index::{Index, Stamp};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};

pub const LABELS: [&str; 4] = ["音乐", "角色语音", "音效与环境声", "片头音轨"];
#[derive(Clone, Default, Debug)]
pub struct Progress {
    pub done: [usize; 4],
    pub total: [usize; 4],
    pub active: Option<usize>,
    pub errors: Vec<String>,
    pub message: String,
}
pub struct Verified {
    pub(super) sources: sources::Sources,
    pub root: Option<PathBuf>,
    plan: Option<background::Plan>,
}
pub enum Event {
    Progress(Progress),
    Finished(Result<Verified, Progress>),
    Found(Result<Vec<PathBuf>, String>),
    Picked(Result<Option<PathBuf>, String>),
}
pub struct Job {
    pub receiver: mpsc::Receiver<Event>,
    pub cancel: Arc<AtomicBool>,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

struct Required {
    group: usize,
    id: String,
    paths: Vec<String>,
}
fn requirements() -> Vec<Required> {
    let mut required = Vec::new();
    for spec in music::specifications() {
        required.push(Required {
            group: if spec.resource == "OP00" { 3 } else { 0 },
            id: spec.resource.clone(),
            paths: vec![spec.asset.clone()],
        });
    }
    for &id in super::VOICE_IDS {
        required.push(Required {
            group: 1,
            id: id.into(),
            paths: vec![format!("assets/audio/voice-{id}.ogg")],
        });
    }
    let mut effects: BTreeSet<_> = super::EFFECT_IDS.iter().copied().collect();
    effects.extend(["TRET", "S00"]);
    for id in effects {
        required.push(Required {
            group: 2,
            id: id.into(),
            paths: super::effect_paths(id),
        });
    }
    required.sort_by_key(|r| r.group);
    required
}

const INDEX_FILE: &str = "audio-validation-v1.json";

/// A portable private test folder can keep the player's own original data
/// beside the signed app. This is only a discovery hint: every resource still
/// goes through the ordinary startup verifier, and no files are copied.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn adjacent_original_directory(executable: &Path) -> Option<PathBuf> {
    let macos = executable.parent().filter(|path| path.ends_with("MacOS"))?;
    let contents = macos.parent().filter(|path| path.ends_with("Contents"))?;
    let app = contents.parent().filter(|path| path.extension() == Some(std::ffi::OsStr::new("app")))?;
    let root = app.parent()?.join("OriginalData");
    fs::symlink_metadata(&root).ok().filter(|metadata| metadata.is_dir())?;
    root.canonicalize().ok()
}

pub fn startup_directory(saved: Option<PathBuf>) -> Option<PathBuf> {
    if saved
        .as_ref()
        .is_none_or(|p| p.ends_with(Path::new(import::FOLDER).join("current")))
    {
        let store = import::store().ok();
        // Preserve previous imports for reading, without writing into the app
        // or silently moving files. New imports always target user data.
        #[cfg(target_os = "macos")]
        let legacy = import::legacy_store().ok();
        #[cfg(not(target_os = "macos"))]
        let legacy: Option<PathBuf> = None;
        return import::select_current(saved, store.as_deref(), legacy.as_deref());
    }
    saved
}

pub fn clean_interrupted_import() {
    if let Ok(store) = import::store()
        && store.join(import::STAGING).exists()
    {
        std::thread::spawn(move || import::cleanup(&store));
    }
}

pub fn check(directory: Option<PathBuf>, force: bool, copy: bool, config: Option<&Path>) -> Job {
    let (sender, receiver) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let cancellation = Arc::clone(&cancel);
    let cache = config.map(|path| path.with_file_name(INDEX_FILE));
    std::thread::spawn(move || {
        let outcome = (|| {
            #[cfg(target_os = "macos")]
            let store = match import::store() {
                Ok(store) => Some(store),
                Err(error) if !copy => {
                    // Optional acceleration must not prevent direct, read-only
                    // use of a valid original installation.
                    eprintln!("无法定位用户导入目录：{error}");
                    None
                }
                Err(error) => return Err(failure("无法定位用户导入目录", error)),
            };
            #[cfg(not(target_os = "macos"))]
            let store = Some(import::store().map_err(|e| failure("无法定位 remake 目录", e))?);
            if let Some(store) = &store {
                import::cleanup(store);
            }
            run_check(
                sources::local_roots(),
                directory,
                force,
                if copy { store.as_deref() } else { None },
                cache.as_deref(),
                &cancellation,
                |progress| {
                    let _ = sender.send(Event::Progress(progress.clone()));
                },
                &requirements(),
            )
        })();
        if !cancellation.load(Ordering::Relaxed) {
            let _ = sender.send(Event::Finished(outcome));
        }
    });
    Job { receiver, cancel }
}
fn failure(message: &str, error: impl ToString) -> Progress {
    Progress {
        message: message.into(),
        errors: vec![error.to_string()],
        ..Default::default()
    }
}
#[cfg(test)]
fn verify_required(
    roots: Vec<PathBuf>,
    directory: Option<PathBuf>,
    force: bool,
    cancel: &AtomicBool,
    report: impl FnMut(&Progress),
    required: &[Required],
) -> Result<Verified, Progress> {
    run_check(
        roots, directory, force, None, None, cancel, report, required,
    )
}
fn run_check(
    roots: Vec<PathBuf>,
    directory: Option<PathBuf>,
    force: bool,
    destination: Option<&Path>,
    cache_path: Option<&Path>,
    cancel: &AtomicBool,
    mut report: impl FnMut(&Progress),
    required: &[Required],
) -> Result<Verified, Progress> {
    let local = sources::Sources::verified(roots.clone(), None, false, None);
    let mut cache = cache_path.map(Index::load).unwrap_or_default();
    if let Some(root) = &directory
        && cache.source.as_ref() != Some(root)
        && root.ends_with(Path::new(import::FOLDER).join("current"))
    {
        cache = Index::load(&root.join(INDEX_FILE));
    }
    let mut next = Index::default();
    let mut progress = Progress {
        message: "正在检查本地音频…".into(),
        ..Default::default()
    };
    for item in required {
        progress.total[item.group] += 1;
    }
    report(&progress);
    let mut missing = Vec::new();
    if force {
        missing.extend(required);
    } else {
        // Loose installations can contain over 42,000 small files. Overlap the
        // header reads on cold storage while keeping work and open files bounded.
        let workers = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
        let chunk_size = required.len().div_ceil(workers).max(1);
        std::thread::scope(|scope| {
            let (sender, receiver) = mpsc::channel();
            let local = &local;
            for chunk in required.chunks(chunk_size) {
                let sender = sender.clone();
                let cache = &cache;
                scope.spawn(move || {
                    for item in chunk {
                        if cancel.load(Ordering::Relaxed) {
                            break;
                        }
                        let result = local.local_path(&item.paths).and_then(|path| {
                            path.map(|path| {
                                let stamp = Stamp::read(&path)?;
                                if cache.local.get(&path) != Some(&stamp) {
                                    check_local(&path)
                                        .and_then(|()| stamp.ensure_same(&path))
                                        .map_err(|e| {
                                            io::Error::new(
                                                e.kind(),
                                                format!("{}：{e}", path.display()),
                                            )
                                        })?;
                                }
                                Ok::<_, io::Error>((path, stamp))
                            })
                            .transpose()
                        });
                        if sender.send((item, result)).is_err() {
                            break;
                        }
                    }
                });
            }
            drop(sender);
            for (index, (item, result)) in receiver.iter().enumerate() {
                progress.active = Some(item.group);
                match result {
                    Ok(Some((path, stamp))) => {
                        next.local.insert(path, stamp);
                        progress.done[item.group] += 1;
                    }
                    Ok(None) => missing.push(item),
                    Err(error) => record(&mut progress, format!("本地音频 {}：{error}", item.id)),
                }
                if index % 256 == 0 {
                    report(&progress);
                }
            }
        });
    }
    missing.sort_unstable_by(|a, b| (a.group, &a.id).cmp(&(b.group, &b.id)));
    if cancel.load(Ordering::Relaxed) {
        progress.message = "检查已取消".into();
        return Err(progress);
    }
    if !progress.errors.is_empty() {
        progress.message = "本地音频存在损坏或读取错误，请修复相应文件。".into();
        return Err(progress);
    }
    if missing.is_empty() {
        save_index(cache_path, &cache, &next);
        return Ok(Verified {
            // Retain a supplied fallback lazily, without touching the original directory.
            sources: sources::Sources::verified(roots, directory, false, None),
            root: None,
            plan: None,
        });
    }
    let Some(directory) = directory else {
        progress.message = "请选择原版游戏安装目录。".into();
        progress.active = None;
        return Err(progress);
    };
    progress.message = "正在定位原版音频资源…".into();
    report(&progress);
    let root = match directory.canonicalize().and_then(|path| {
        if path.is_dir() {
            Ok(path)
        } else {
            Err(io::Error::other("请选择文件夹，而不是文件"))
        }
    }) {
        Ok(root) => root,
        Err(error) => {
            progress.message = "原版游戏位置无法访问，请重新选择。".into();
            record(&mut progress, format!("{}：{error}", directory.display()));
            return Err(progress);
        }
    };
    next.source = Some(root.clone());
    let original = match OriginalAudio::open_cancellable(&root, cancel) {
        Ok(original) => original,
        Err(error) => {
            progress.message = "无法识别所选目录中的原版资源。".into();
            record(&mut progress, error.to_string());
            return Err(progress);
        }
    };
    progress.message = "正在核验原版音频…".into();
    report(&progress);
    // Verify each physical container once. A voice archive serves many dialogue bindings.
    let mut groups = BTreeMap::new();
    for item in missing {
        if cancel.load(Ordering::Relaxed) {
            return Err(failure("检查已取消", "已停止当前核验"));
        }
        match original.resource_file(item.group, &item.id) {
            Ok((name, path)) => groups
                .entry((item.group, name))
                .or_insert_with(|| (path, Vec::new()))
                .1
                .push(item),
            Err(e) => record(
                &mut progress,
                format!("{}／{}：{e}", LABELS[item.group], item.id),
            ),
        }
    }
    let mut files = Vec::new();
    for ((group, name), (path, items)) in groups {
        let checked = (|| -> io::Result<_> {
            import::interrupted(cancel)?;
            let stamp = Stamp::read(path)?;
            let mut signature = Sha256::new();
            for item in &items {
                signature.update(item.id.as_bytes());
                signature.update([0]);
            }
            if group == 0 {
                signature.update(include_str!("../../assets/audio/music-loops.json").as_bytes());
            }
            let entry = (stamp.clone(), format!("{:x}", signature.finalize()));
            // The file's stamp cannot establish that external FFmpeg still
            // exists or works after a user changes their Homebrew installation.
            if cache.original.get(path) != Some(&entry) || (cfg!(target_os = "macos") && group == 3)
            {
                for item in &items {
                    import::interrupted(cancel)?;
                    check_binding(&original, item, cancel)
                        .map_err(|e| io::Error::new(e.kind(), format!("{}：{e}", item.id)))?;
                }
                stamp.ensure_same(path)?;
            }
            next.original.insert(path.to_owned(), entry);
            Ok(import::Input {
                path: path.to_owned(),
                name,
                stamp,
                movie: group == 3,
            })
        })();
        progress.active = Some(group);
        match checked {
            Ok(file) => {
                files.push(file);
                progress.done[group] += items.len();
            }
            Err(e) => record(
                &mut progress,
                format!("{}／{}：{e}", LABELS[group], path.display()),
            ),
        }
        report(&progress);
    }
    progress.active = None;
    if !progress.errors.is_empty() {
        progress.message = "资源核验未通过，请展开详情检查缺失、损坏或版本问题。".into();
        return Err(progress);
    }
    save_index(cache_path, &cache, &next);
    let plan = destination
        .filter(|store| store.join("current").canonicalize().ok().as_ref() != Some(&root))
        .map(|store| background::Plan {
            store: store.to_owned(),
            source: root.clone(),
            roots: roots.clone(),
            force,
            files,
            index: next,
        });
    Ok(Verified {
        sources: sources::Sources::verified(roots, Some(root.clone()), force, Some(original)),
        root: Some(root),
        plan,
    })
}

fn save_index(path: Option<&Path>, old: &Index, new: &Index) {
    if old != new
        && let Some(path) = path
        && let Err(e) = new.save(path)
    {
        eprintln!("音频核验索引未能保存：{e}");
    }
}
fn check_binding(original: &OriginalAudio, item: &Required, cancel: &AtomicBool) -> io::Result<()> {
    match item.group {
        0 => original
            .check_nwa(&item.id, true)
            .and_then(|(channels, rate, frames)| {
                let spec = music::specifications()
                    .iter()
                    .find(|s| s.resource == item.id)
                    .unwrap();
                if channels == spec.channels
                    && rate == spec.sample_rate
                    && frames == spec.frame_count
                {
                    Ok(())
                } else {
                    Err(io::Error::other("音轨长度、采样率或声道与受支持版本不符"))
                }
            }),
        1 => original.contains_voice(&item.id).and_then(|found| {
            if found {
                Ok(())
            } else {
                Err(io::Error::other("缺少语音编号"))
            }
        }),
        2 => original.check_nwa(&item.id, false).map(|_| ()),
        _ => check_movie_path(original.opening_path()?, cancel),
    }
}

fn record(progress: &mut Progress, error: String) {
    if progress.errors.len() < 128 {
        progress.errors.push(error);
    }
}
fn check_local(path: &Path) -> io::Result<()> {
    let mut file = File::open(path)?;
    let size = file.metadata()?.len();
    let mut header = [0; 12];
    file.read_exact(&mut header)?;
    if (header.starts_with(b"OggS") && header[4] == 0 && size >= 27)
        || (header.starts_with(b"RIFF")
            && &header[8..] == b"WAVE"
            && size >= 44
            && u64::from(u32::from_le_bytes(header[4..8].try_into().unwrap())) + 8 <= size)
    {
        Ok(())
    } else {
        Err(io::Error::other("无法识别 Ogg／WAV 音频头"))
    }
}
#[cfg(target_os = "macos")]
fn check_movie_path(path: &Path, cancel: &AtomicBool) -> io::Result<()> {
    // Selection already validates actual decoding of a sample from this file.
    super::original::ffmpeg(path, cancel, super::original::FfmpegPurpose::Decode).map(|_| ())
}

#[cfg(not(target_os = "macos"))]
fn check_movie_path(path: &Path, cancel: &AtomicBool) -> io::Result<()> {
    use std::{process::Stdio, time::Instant};
    let mut child = super::original::ffmpeg(path, cancel, super::original::FfmpegPurpose::Decode)?
        .args(["-nostdin", "-v", "error", "-threads", "1", "-i"])
        .arg(path)
        .args(["-map", "0:a:0", "-t", "0", "-f", "null", "-"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| io::Error::other(format!("无法启动片头音轨读取工具：{e}")))?;
    let started = Instant::now();
    loop {
        if cancel.load(Ordering::Relaxed) || started.elapsed() > Duration::from_secs(15) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::other("片头音轨检查已取消或超时"));
        }
        if let Some(status) = child.try_wait()? {
            return if status.success() {
                Ok(())
            } else {
                Err(io::Error::other("片头影片没有可解析的音轨"))
            };
        }
        std::thread::sleep(Duration::from_millis(15));
    }
}

impl Verified {
    pub fn will_import(&self) -> bool {
        self.plan.is_some()
    }
}
pub fn install(verified: Verified) -> BackgroundImport {
    sources::install(verified.sources);
    BackgroundImport::new(verified.plan)
}
#[cfg(test)]
pub(crate) fn test_verified(root: PathBuf) -> Verified {
    Verified {
        sources: sources::Sources::verified(Vec::new(), Some(root.clone()), false, None),
        root: Some(root),
        plan: None,
    }
}
pub fn check_headless(directory: Option<PathBuf>, force: bool) -> anyhow::Result<()> {
    let directory = if force {
        directory
    } else {
        directory.or_else(|| startup_directory(None))
    };
    let job = check(directory, force, false, None);
    loop {
        match job.receiver.recv_timeout(Duration::from_secs(60))? {
            Event::Finished(Ok(verified)) => {
                install(verified);
                println!("audio_setup result=passed embedded_original_fallback=disabled");
                return Ok(());
            }
            Event::Finished(Err(progress)) => {
                anyhow::bail!("{}\n{}", progress.message, progress.errors.join("\n"))
            }
            _ => {}
        }
    }
}
pub fn normalize_path(text: &str) -> Result<PathBuf, String> {
    let text = text.trim();
    let text = if text.len() >= 2
        && ((text.starts_with('"') && text.ends_with('"'))
            || (text.starts_with('\'') && text.ends_with('\'')))
    {
        &text[1..text.len() - 1]
    } else {
        text
    };
    if text.is_empty() || text.contains(['\0', '\r', '\n']) {
        return Err("请输入有效的安装目录路径。".into());
    }
    if let Some(rest) = text.strip_prefix("~/") {
        let home = std::env::var_os("HOME").ok_or("无法定位用户目录，请输入完整路径。")?;
        return Ok(PathBuf::from(home).join(rest));
    }
    Ok(PathBuf::from(text))
}

pub fn find_steam() -> Job {
    let (sender, receiver) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let cancellation = Arc::clone(&cancel);
    std::thread::spawn(move || {
        let result = steam_installs(&cancellation);
        if !cancellation.load(Ordering::Relaxed) {
            let _ = sender.send(Event::Found(result));
        }
    });
    Job { receiver, cancel }
}
pub fn choose_directory(
    initial: Option<PathBuf>,
    parent: Option<Arc<winit::window::Window>>,
) -> Job {
    let (sender, receiver) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let cancellation = Arc::clone(&cancel);
    // Winit exposes the AppKit window handle only on the main thread. Prepare
    // the parented dialog here (called from the UI) before starting its worker.
    // Rfd dispatches the synchronous macOS panel back to the AppKit main thread.
    #[cfg(target_os = "macos")]
    let dialog = {
        let mut dialog = rfd::FileDialog::new().set_title("请选择原版游戏安装目录");
        if let Some(window) = &parent {
            dialog = dialog.set_parent(window.as_ref());
        }
        if let Some(path) = initial.filter(|p| p.is_dir()) {
            dialog = dialog.set_directory(path);
        }
        dialog
    };
    std::thread::spawn(move || {
        #[cfg(target_os = "linux")]
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut dialog = rfd::FileDialog::new().set_title("请选择原版游戏安装目录");
            if let Some(window) = &parent {
                dialog = dialog.set_parent(window.as_ref());
            }
            if let Some(path) = initial.filter(|p| p.is_dir()) {
                dialog = dialog.set_directory(path);
            }
            dialog.pick_folder()
        }))
        .map_err(|_| "无法打开系统文件夹选择器，请手动输入或粘贴路径。".into());
        #[cfg(target_os = "macos")]
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            // Keep the native window alive until the dialog has closed.
            let _parent = parent;
            dialog.pick_folder()
        }))
        .map_err(|_| "无法打开系统文件夹选择器，请手动输入或粘贴路径。".into());
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        let result: Result<Option<PathBuf>, String> = {
            let _ = (initial, parent);
            Err("当前平台的系统文件夹选择尚未接入，请手动输入路径。".into())
        };
        if !cancellation.load(Ordering::Relaxed) {
            let _ = sender.send(Event::Picked(result));
        }
    });
    Job { receiver, cancel }
}

#[derive(Debug)]
enum Value {
    Text(String),
    Map(Vec<(String, Value)>),
}
impl Value {
    fn get(&self, name: &str) -> Option<&Value> {
        if let Self::Map(items) = self {
            items
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v)
        } else {
            None
        }
    }
    fn text(&self) -> Option<&str> {
        if let Self::Text(s) = self {
            Some(s)
        } else {
            None
        }
    }
}
fn vdf(text: &str) -> Result<Value, String> {
    let mut tokens = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        if c == '/' && chars.peek() == Some(&'/') {
            for c in chars.by_ref() {
                if c == '\n' {
                    break;
                }
            }
            continue;
        }
        if matches!(c, '{' | '}') {
            tokens.push(c.to_string());
            continue;
        }
        if c != '"' {
            return Err("Steam 安装记录格式无法识别。".into());
        }
        let mut value = String::new();
        let mut ended = false;
        while let Some(c) = chars.next() {
            if c == '"' {
                ended = true;
                break;
            }
            if c == '\\' && chars.peek().is_some_and(|c| matches!(c, '\\' | '"')) {
                value.push(chars.next().unwrap());
            } else {
                value.push(c);
            }
        }
        if !ended {
            return Err("Steam 安装记录不完整。".into());
        }
        tokens.push(format!("\0{value}"));
    }
    fn parse(
        tokens: &[String],
        at: &mut usize,
        depth: usize,
        nested: bool,
    ) -> Result<Value, String> {
        if depth > 16 {
            return Err("Steam 安装记录嵌套过深。".into());
        }
        let mut items = Vec::new();
        while let Some(token) = tokens.get(*at) {
            if token == "}" {
                if !nested {
                    return Err("Steam 安装记录括号无效。".into());
                }
                *at += 1;
                return Ok(Value::Map(items));
            }
            let key = token
                .strip_prefix('\0')
                .ok_or("Steam 安装记录键名无效。")?
                .to_string();
            *at += 1;
            let token = tokens.get(*at).ok_or("Steam 安装记录缺少内容。")?;
            *at += 1;
            let value = if token == "{" {
                parse(tokens, at, depth + 1, true)?
            } else {
                Value::Text(
                    token
                        .strip_prefix('\0')
                        .ok_or("Steam 安装记录值无效。")?
                        .into(),
                )
            };
            items.push((key, value));
        }
        if nested {
            return Err("Steam 安装记录不完整。".into());
        }
        Ok(Value::Map(items))
    }
    parse(&tokens, &mut 0, 0, false)
}
fn read_vdf(path: &Path) -> Result<Value, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(2 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > 2 * 1024 * 1024 {
        return Err("Steam 安装记录过大。".into());
    }
    vdf(std::str::from_utf8(&bytes).map_err(|e| e.to_string())?)
}
fn steam_roots(home: &Path, xdg_data: Option<PathBuf>, macos: bool) -> Vec<PathBuf> {
    let mut roots = vec![
        home.join(".steam/steam"),
        home.join(".local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
    ];
    if macos {
        roots.insert(0, home.join("Library/Application Support/Steam"));
    }
    if let Some(data) = xdg_data {
        roots.push(data.join("Steam"));
    }
    roots
}
fn steam_installs(cancel: &AtomicBool) -> Result<Vec<PathBuf>, String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or("无法定位 Steam 的用户目录。")?;
    let roots = steam_roots(
        &home,
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from),
        cfg!(target_os = "macos"),
    );
    let mut libraries = BTreeSet::new();
    for root in roots {
        if let Ok(path) = root.canonicalize() {
            libraries.insert(path);
        }
        for config in [
            root.join("steamapps/libraryfolders.vdf"),
            root.join("config/libraryfolders.vdf"),
        ] {
            if !config.exists() {
                continue;
            }
            let parsed = read_vdf(&config)?;
            if let Some(Value::Map(items)) = parsed.get("libraryfolders") {
                for (key, value) in items {
                    if !key.bytes().all(|b| b.is_ascii_digit()) {
                        continue;
                    }
                    if let Some(path) = value
                        .text()
                        .or_else(|| value.get("path").and_then(Value::text))
                    {
                        if let Ok(path) = Path::new(path).canonicalize() {
                            libraries.insert(path);
                        }
                    }
                }
            }
        }
    }
    let mut found = BTreeSet::new();
    for library in libraries {
        let apps = library.join("steamapps");
        let Ok(entries) = fs::read_dir(&apps) else {
            continue;
        };
        for (index, entry) in entries.enumerate() {
            if cancel.load(Ordering::Relaxed) {
                return Err("自动查找已取消。".into());
            }
            if index >= 4096 {
                return Err("Steam 游戏库记录过多，请手动选择目录。".into());
            }
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !name.starts_with("appmanifest_") || !name.ends_with(".acf") {
                continue;
            }
            let parsed = read_vdf(&entry.path())?;
            let Some(app) = parsed.get("AppState") else {
                continue;
            };
            let Some(dir) = app.get("installdir").and_then(Value::text) else {
                continue;
            };
            let name = app.get("name").and_then(Value::text).unwrap_or("");
            if !name.eq_ignore_ascii_case("CLANNAD") && !dir.eq_ignore_ascii_case("CLANNAD") {
                continue;
            }
            if !Path::new(dir)
                .components()
                .all(|c| matches!(c, std::path::Component::Normal(_)))
            {
                continue;
            }
            if let Ok(path) = apps.join("common").join(dir).canonicalize() {
                if path.is_dir() {
                    found.insert(path);
                }
            }
        }
    }
    Ok(found.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adjacent_original_directory_requires_real_app_and_user_data_folder() {
        let root = std::env::temp_dir().join(format!("clannad-adjacent-original-{}", std::process::id()));
        let exe = root.join("Example Game.app/Contents/MacOS/program");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        assert!(adjacent_original_directory(&exe).is_none());
        let data = root.join("OriginalData");
        fs::create_dir(&data).unwrap();
        assert_eq!(adjacent_original_directory(&exe), Some(data.canonicalize().unwrap()));
        assert!(adjacent_original_directory(&root.join("program")).is_none());
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            fs::remove_dir(&data).unwrap();
            symlink(root.join("Example Game.app"), &data).unwrap();
            assert!(adjacent_original_directory(&exe).is_none());
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn paths_preserve_unicode_spaces_and_are_not_shell_commands() {
        assert_eq!(
            normalize_path(" \"/games/中文 目录/CLANNAD\" ").unwrap(),
            PathBuf::from("/games/中文 目录/CLANNAD")
        );
        assert_eq!(
            normalize_path("/games/$(whoami)").unwrap(),
            PathBuf::from("/games/$(whoami)")
        );
        assert!(normalize_path("\"\"").is_err());
        assert!(normalize_path("a\nb").is_err());
    }
    #[test]
    fn steam_roots_include_native_macos_path_and_preserve_linux_candidates() {
        let home = Path::new("/home/player");
        let xdg = Some(PathBuf::from("/custom data"));
        let linux = steam_roots(home, xdg.clone(), false);
        assert_eq!(
            linux,
            [
                home.join(".steam/steam"),
                home.join(".local/share/Steam"),
                home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
                PathBuf::from("/custom data/Steam"),
            ]
        );
        let macos = steam_roots(home, xdg, true);
        assert_eq!(macos[0], home.join("Library/Application Support/Steam"));
        assert_eq!(&macos[1..], linux.as_slice());
    }
    #[test]
    fn vdf_accepts_steam_libraries_and_rejects_truncation() {
        let parsed = vdf(
            r#""libraryfolders" { "0" { "path" "/games/Steam Library" "apps" { "324160" "1" } } }"#,
        )
        .unwrap();
        assert_eq!(
            parsed
                .get("libraryfolders")
                .unwrap()
                .get("0")
                .unwrap()
                .get("path")
                .and_then(Value::text),
            Some("/games/Steam Library")
        );
        assert!(vdf(r#""AppState" { "installdir" "CLANNAD""#).is_err());
    }
    #[test]
    fn embedded_originals_do_not_bypass_the_setup_gate() {
        let cancel = AtomicBool::new(false);
        let result = verify_required(Vec::new(), None, false, &cancel, |_| {}, &requirements());
        let Err(progress) = result else {
            panic!("embedded bytes bypassed startup");
        };
        assert!(progress.done.iter().all(|n| *n == 0));
        assert!(progress.total[1] > 40_000);
        assert_eq!(progress.message, "请选择原版游戏安装目录。");
    }
    #[test]
    fn every_story_and_conditional_voice_has_external_binding_metadata() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let story: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(root.join("assets/story/opening.json")).unwrap(),
        )
        .unwrap();
        for node in story["nodes"].as_array().unwrap() {
            if let Some(id) = node["voice"].as_str() {
                assert!(super::super::voice_bound(id), "missing voice metadata {id}");
            }
        }
        let score: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(root.join("assets/direction/opening.json")).unwrap(),
        )
        .unwrap();
        for step in score["steps"].as_array().unwrap() {
            if step["kind"] == "voice" {
                let id = step["clip_id"].as_str().unwrap();
                assert!(
                    super::super::voice_bound(id),
                    "missing conditional voice metadata {id}"
                );
            }
        }
    }
    #[test]
    fn mixed_local_and_original_sources_only_require_the_missing_resource() {
        let base =
            std::env::temp_dir().join(format!("clannad-audio-setup-mixed-{}", std::process::id()));
        fs::create_dir_all(base.join("local/assets/audio")).unwrap();
        fs::create_dir_all(base.join("original/任意/音效")).unwrap();
        let mut ogg = vec![0; 27];
        ogg[..4].copy_from_slice(b"OggS");
        fs::write(base.join("local/assets/audio/local.ogg"), ogg).unwrap();
        let mut nwa = vec![0u8; 46];
        nwa[..2].copy_from_slice(&1u16.to_le_bytes());
        nwa[2..4].copy_from_slice(&16u16.to_le_bytes());
        nwa[4..8].copy_from_slice(&22050u32.to_le_bytes());
        nwa[8..12].copy_from_slice(&(-1i32).to_le_bytes());
        nwa[20..24].copy_from_slice(&2u32.to_le_bytes());
        nwa[28..32].copy_from_slice(&1u32.to_le_bytes());
        fs::write(base.join("original/任意/音效/TRET.NWA"), nwa).unwrap();
        let items = vec![
            Required {
                group: 2,
                id: "S00".into(),
                paths: vec!["assets/audio/local.ogg".into()],
            },
            Required {
                group: 2,
                id: "TRET".into(),
                paths: vec!["assets/audio/missing.wav".into()],
            },
        ];
        let cancel = AtomicBool::new(false);
        let result = verify_required(
            vec![base.join("local")],
            Some(base.join("original")),
            false,
            &cancel,
            |_| {},
            &items,
        );
        assert!(result.is_ok());
        let result = verify_required(
            vec![base.join("local")],
            Some(base.join("original")),
            true,
            &cancel,
            |_| {},
            &items,
        );
        assert!(result.is_err());
        let result = verify_required(
            vec![base.join("local")],
            Some(base.join("not-an-install")),
            false,
            &cancel,
            |_| {},
            &items[..1],
        );
        assert!(result.is_ok());
        assert!(result.ok().unwrap().root.is_none());
        let store = base.join(import::FOLDER);
        let run_import = || {
            run_check(
                vec![base.join("local")],
                Some(base.join("original")),
                false,
                Some(&store),
                None,
                &cancel,
                |_| {},
                &items,
            )
            .unwrap()
        };
        let ready = run_import();
        assert!(
            ready
                .sources
                .original()
                .unwrap()
                .unwrap()
                .effect("TRET")
                .unwrap()
                .starts_with(b"RIFF")
        );
        assert!(!store.exists());
        drop(ready);
        let plan = run_import().plan.unwrap();
        let config = base.join("player/audio-sources.json");
        remember(&config, &plan.source, true).unwrap();
        let imported = plan.copy(&cancel, &config).unwrap();
        fs::remove_dir_all(base.join("original")).unwrap();
        let provider = imported.original().unwrap().unwrap();
        assert!(provider.effect("TRET").unwrap().starts_with(b"RIFF"));
        assert!(!store.join("current/S00.nwa").exists());
        let live = store.join("current").canonicalize().unwrap();
        let saved = remembered(&config).unwrap().unwrap();
        assert_eq!(saved.original_directory, live);
        assert!(!saved.import_requested);
        let restarted = run_check(
            vec![base.join("local")],
            Some(live.clone()),
            false,
            Some(&store),
            None,
            &cancel,
            |_| {},
            &items,
        )
        .unwrap();
        assert_eq!(restarted.root, Some(live));
        assert!(!restarted.will_import());
        fs::remove_dir_all(base).unwrap();
    }
}
