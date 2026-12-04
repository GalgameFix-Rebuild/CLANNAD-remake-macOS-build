//! Startup availability checks: actual local files plus the player's original installation.
//! Reads small headers and indexes without extracting audio.
use super::{music, original::OriginalAudio, sources};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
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

pub fn check(directory: Option<PathBuf>, force: bool) -> Job {
    let (sender, receiver) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let cancellation = Arc::clone(&cancel);
    std::thread::spawn(move || {
        let outcome = verify(
            sources::local_roots(),
            directory,
            force,
            &cancellation,
            |progress| {
                let _ = sender.send(Event::Progress(progress.clone()));
            },
        );
        if !cancellation.load(Ordering::Relaxed) {
            let _ = sender.send(Event::Finished(outcome));
        }
    });
    Job { receiver, cancel }
}

fn verify(
    roots: Vec<PathBuf>,
    directory: Option<PathBuf>,
    force: bool,
    cancel: &AtomicBool,
    mut report: impl FnMut(&Progress),
) -> Result<Verified, Progress> {
    let required = requirements();
    verify_required(roots, directory, force, cancel, &mut report, &required)
}
fn verify_required(
    roots: Vec<PathBuf>,
    directory: Option<PathBuf>,
    force: bool,
    cancel: &AtomicBool,
    mut report: impl FnMut(&Progress),
    required: &[Required],
) -> Result<Verified, Progress> {
    let local = sources::Sources::verified(roots.clone(), None, false, None);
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
                scope.spawn(move || {
                    for item in chunk {
                        if cancel.load(Ordering::Relaxed) {
                            break;
                        }
                        let result = local.local_path(&item.paths).and_then(|path| {
                            path.map(|path| {
                                check_local(&path).map_err(|error| {
                                    io::Error::new(
                                        error.kind(),
                                        format!("{}：{error}", path.display()),
                                    )
                                })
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
                    Ok(Some(())) => progress.done[item.group] += 1,
                    Ok(None) => missing.push(item),
                    Err(error) => record(&mut progress, format!("本地音频 {}：{error}", item.id)),
                }
                if index % 256 == 0 {
                    report(&progress);
                }
            }
        });
        missing.sort_unstable_by(|a, b| (a.group, &a.id).cmp(&(b.group, &b.id)));
    }
    if cancel.load(Ordering::Relaxed) {
        progress.message = "检查已取消".into();
        return Err(progress);
    }
    if !progress.errors.is_empty() {
        progress.message = "本地音频存在损坏或读取错误，请修复相应文件。".into();
        return Err(progress);
    }
    if missing.is_empty() {
        return Ok(Verified {
            // Retain a supplied fallback lazily, without touching the original directory.
            sources: sources::Sources::verified(roots, directory, false, None),
            root: None,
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
    for (index, item) in missing.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            progress.message = "检查已取消".into();
            return Err(progress);
        }
        progress.active = Some(item.group);
        let check = match item.group {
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
            _ => check_movie(&original, cancel),
        };
        match check {
            Ok(()) => progress.done[item.group] += 1,
            Err(error) => record(
                &mut progress,
                format!("{}／{}：{error}", LABELS[item.group], item.id),
            ),
        }
        if index % 256 == 0 || index + 1 == missing.len() {
            report(&progress);
        }
    }
    progress.active = None;
    if !progress.errors.is_empty() {
        progress.message = "资源核验未通过，请展开详情检查缺失、损坏或版本问题。".into();
        return Err(progress);
    }
    Ok(Verified {
        sources: sources::Sources::verified(roots, Some(root.clone()), force, Some(original)),
        root: Some(root),
    })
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
fn check_movie(original: &OriginalAudio, cancel: &AtomicBool) -> io::Result<()> {
    let path = original.opening_path()?;
    let mut child = Command::new("ffmpeg")
        .args(["-nostdin", "-v", "error", "-threads", "1", "-i"])
        .arg(path)
        .args(["-map", "0:a:0", "-t", "0", "-f", "null", "-"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| io::Error::other(format!("片头音轨检查需要可用的 FFmpeg：{e}")))?;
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

pub fn install(verified: Verified) {
    sources::install(verified.sources);
}
#[cfg(test)]
pub(crate) fn test_verified(root: PathBuf) -> Verified {
    Verified {
        sources: sources::Sources::verified(Vec::new(), Some(root.clone()), false, None),
        root: Some(root),
    }
}
pub fn check_headless(directory: Option<PathBuf>, force: bool) -> anyhow::Result<()> {
    let job = check(directory, force);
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
#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    version: u32,
    original_directory: PathBuf,
}
pub fn remembered(path: &Path) -> Result<Option<PathBuf>, String> {
    let saved: Option<Saved> = crate::settings::read_json(path).map_err(|e| e.to_string())?;
    Ok(saved
        .filter(|s| s.version == 1)
        .map(|s| s.original_directory))
}
pub fn remember(path: &Path, root: &Path) -> Result<(), String> {
    crate::settings::write_json(
        path,
        &Saved {
            version: 1,
            original_directory: root.to_path_buf(),
        },
    )
    .map_err(|e| e.to_string())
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
        #[cfg(not(target_os = "linux"))]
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
fn steam_installs(cancel: &AtomicBool) -> Result<Vec<PathBuf>, String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or("无法定位 Steam 的用户目录。")?;
    let mut roots = vec![
        home.join(".steam/steam"),
        home.join(".local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
    ];
    if let Some(data) = std::env::var_os("XDG_DATA_HOME") {
        roots.push(PathBuf::from(data).join("Steam"));
    }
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
        let result = verify(Vec::new(), None, false, &cancel, |_| {});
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
        fs::remove_dir_all(base).unwrap();
    }
}
