//! Read-only audio provider for the supported official Chinese game resources.
//! NWA/OVK format reference: Jirehlov/SiglusSceneScriptUtility, sound.py (0BSD).
//! No extraction directories, Python runtime, or original-game executables are used.
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, atomic::AtomicBool},
    time::SystemTime,
};

type Result<T> = io::Result<T>;
const MAX_AUDIO_BYTES: usize = 256 * 1024 * 1024;
const OPENING_DECODE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

/// Drain stdout concurrently with the child so neither a full pipe nor a
/// decoder that stops producing output can block a normal read indefinitely.
fn read_audio_child(
    mut child: std::process::Child,
    limit: usize,
    timeout: std::time::Duration,
) -> Result<Vec<u8>> {
    use std::{sync::mpsc, time::{Duration, Instant}};
    let result = (|| {
        let stdout = child.stdout.take().ok_or_else(|| invalid("Missing FFmpeg stdout"))?;
        let (tx, rx) = mpsc::sync_channel(1);
        std::thread::Builder::new().name("opening-audio-reader".into()).spawn(move || {
            let mut data = Vec::new();
            let result = stdout.take(limit as u64 + 1).read_to_end(&mut data).map(|_| data);
            let _ = tx.send(result);
        })?;
        let started = Instant::now();
        let mut output = None;
        loop {
            if started.elapsed() >= timeout {
                return Err(io::Error::new(io::ErrorKind::TimedOut, "Original movie audio decode timed out"));
            }
            if output.is_none() {
                match rx.recv_timeout(Duration::from_millis(15).min(timeout.saturating_sub(started.elapsed()))) {
                    Ok(result) => {
                        let data = result?;
                        if data.len() > limit {
                            return Err(invalid("Original movie audio exceeds limit"));
                        }
                        output = Some(data);
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => return Err(invalid("FFmpeg audio reader stopped")),
                }
            } else {
                std::thread::sleep(Duration::from_millis(15).min(timeout.saturating_sub(started.elapsed())));
            }
            if let Some(status) = child.try_wait()? {
                if !status.success() {
                    return Err(invalid("FFmpeg could not decode original OP00 audio"));
                }
                if let Some(data) = output.take() {
                    return Ok(data);
                }
            }
        }
    })();
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

#[derive(Clone, Copy)]
pub(super) enum FfmpegPurpose {
    Decode,
    Import,
}

/// The Finder does not inherit a login shell's Homebrew PATH. Prefer a
/// packaged helper, then standard Homebrew locations, and finally each PATH
/// entry. Do not let an earlier executable shadow a later working candidate.
#[cfg(any(target_os = "macos", all(test, unix)))]
fn macos_ffmpeg_candidates(
    exe: Option<&Path>,
    brew_prefixes: &[&Path],
    path: Option<&std::ffi::OsStr>,
) -> Vec<PathBuf> {
    use std::{collections::BTreeSet, os::unix::fs::PermissionsExt};
    let mut paths = Vec::new();
    let mut seen = BTreeSet::new();
    let mut add = |path: PathBuf| {
        if fs::metadata(&path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
            // Different symlink paths can have different launch contexts
            // (for example, wrapper scripts). Only deduplicate identical paths.
            && seen.insert(path.clone())
        {
            paths.push(path);
        }
    };
    if let Some(macos) = exe.and_then(Path::parent).filter(|p| p.ends_with("MacOS"))
        && let Some(contents) = macos.parent().filter(|p| p.ends_with("Contents"))
        && let Some(bundle) = contents
            .parent()
            .filter(|p| p.extension() == Some(std::ffi::OsStr::new("app")))
    {
        let helper = contents.join("Helpers/ffmpeg");
        // A packaged helper must resolve inside this bundle, unlike Homebrew's
        // conventional symlinks into its Cellar.
        if let (Ok(actual), Ok(bundle)) = (helper.canonicalize(), bundle.canonicalize())
            && actual.starts_with(bundle)
        {
            add(helper);
        }
    }
    for prefix in brew_prefixes {
        for relative in [
            "opt/ffmpeg-full/bin/ffmpeg",
            "opt/ffmpeg/bin/ffmpeg",
            "bin/ffmpeg",
        ] {
            add(prefix.join(relative));
        }
    }
    if let Some(path) = path {
        let cwd = std::env::current_dir().ok();
        for dir in std::env::split_paths(path) {
            // Use explicit paths, not another implicit PATH search when a
            // relative (or empty) PATH component is encountered.
            if dir.is_absolute() {
                add(dir.join("ffmpeg"));
            } else if let Some(cwd) = &cwd {
                add(cwd.join(dir).join("ffmpeg"));
            }
        }
    }
    paths
}

#[cfg(any(target_os = "macos", all(test, unix)))]
fn probe_ffmpeg(
    candidate: &Path,
    movie: &Path,
    purpose: FfmpegPurpose,
    cancel: &AtomicBool,
    timeout: std::time::Duration,
) -> Result<()> {
    use std::{
        process::{Command, Stdio},
        sync::atomic::Ordering,
        time::{Duration, Instant},
    };
    if cancel.load(Ordering::Relaxed) {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "片头音轨检查已取消"));
    }
    let mut command = Command::new(candidate);
    command
        .args(["-nostdin", "-v", "error", "-xerror", "-threads", "1", "-i"])
        .arg(movie)
        .args([
            "-map", "0:a:0", "-vn", "-frames:a", "1", "-abort_on", "empty_output",
        ]);
    // Exercise the required codec/muxer, not just `-version`: an executable
    // with the wrong architecture, missing libraries or insufficient codec
    // support must not mask the next candidate.
    match purpose {
        FfmpegPurpose::Decode => command.args([
            "-ac", "2", "-ar", "48000", "-c:a", "pcm_s16le", "-f", "wav",
        ]),
        FfmpegPurpose::Import => command.args(["-c:a", "copy", "-map_metadata", "-1", "-f", "asf"]),
    };
    let started = Instant::now();
    let mut child = command
        .arg("pipe:1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    loop {
        let waited = child.try_wait();
        if let Ok(Some(status)) = waited {
            return if status.success() {
                Ok(())
            } else {
                Err(io::Error::other(format!("退出状态 {status}")))
            };
        }
        let canceled = cancel.load(Ordering::Relaxed);
        if canceled || started.elapsed() >= timeout || waited.is_err() {
            // Null streams avoid pipe backpressure, and always reap a failed
            // or timed-out child before trying another candidate.
            let _ = child.kill();
            let _ = child.wait();
            waited?;
            return if canceled {
                Err(io::Error::new(io::ErrorKind::Interrupted, "片头音轨检查已取消"))
            } else {
                Err(io::Error::new(io::ErrorKind::TimedOut, "工具探测超时"))
            };
        }
        std::thread::sleep(Duration::from_millis(15));
    }
}

#[cfg(any(target_os = "macos", all(test, unix)))]
fn select_ffmpeg(
    candidates: &[PathBuf],
    movie: &Path,
    purpose: FfmpegPurpose,
    cancel: &AtomicBool,
    per_candidate: std::time::Duration,
    total: std::time::Duration,
) -> Result<PathBuf> {
    use std::{sync::atomic::Ordering, time::Instant};
    let started = Instant::now();
    let mut failures = Vec::new();
    for candidate in candidates {
        if cancel.load(Ordering::Relaxed) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "片头音轨检查已取消"));
        }
        let remaining = total.saturating_sub(started.elapsed());
        if remaining.is_zero() {
            failures.push("已达到工具探测总时限".to_string());
            break;
        }
        match probe_ffmpeg(candidate, movie, purpose, cancel, per_candidate.min(remaining)) {
            Ok(()) => return Ok(candidate.clone()),
            Err(error) if cancel.load(Ordering::Relaxed) => return Err(error),
            Err(error) => {
                eprintln!("audio ffmpeg_rejected={candidate:?}: {error}");
                if failures.len() < 12 {
                    failures.push(format!("{}：{error}", candidate.display()));
                }
            }
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "片头音轨检查已取消"));
    }
    let details = if failures.is_empty() {
        "应用内 Helpers、Homebrew 及 PATH 中未找到可执行工具".into()
    } else {
        failures.join("；")
    };
    Err(io::Error::other(format!(
        "找不到能读取片头音轨的 FFmpeg。请确认 {} 可以正常播放，并安装或修复兼容本机的 FFmpeg（例如 brew install ffmpeg）。检查结果：{details}",
        movie.display()
    )))
}

/// Native helpers are discovered regardless of the launch directory. Source
/// builds can still use FFmpeg already on PATH. On macOS selection exercises
/// the requested operation on one audio frame before handing back a command.
pub(super) fn ffmpeg(
    path: &Path,
    cancel: &AtomicBool,
    purpose: FfmpegPurpose,
) -> Result<std::process::Command> {
    #[cfg(target_os = "linux")]
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let bundled = dir.join("tools/ffmpeg");
        if bundled.is_file() {
            return Ok(std::process::Command::new(bundled));
        }
    }
    #[cfg(target_os = "macos")]
    {
        use std::time::Duration;
        let prefixes = if cfg!(target_arch = "aarch64") {
            [Path::new("/opt/homebrew"), Path::new("/usr/local")]
        } else {
            [Path::new("/usr/local"), Path::new("/opt/homebrew")]
        };
        let exe = std::env::current_exe().ok();
        let candidates = macos_ffmpeg_candidates(
            exe.as_deref(),
            &prefixes,
            std::env::var_os("PATH").as_deref(),
        );
        let selected = select_ffmpeg(
            &candidates,
            path,
            purpose,
            cancel,
            Duration::from_secs(3),
            Duration::from_secs(15),
        )?;
        eprintln!("audio ffmpeg_selected={selected:?}");
        Ok(std::process::Command::new(selected))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (path, cancel, purpose);
        Ok(std::process::Command::new("ffmpeg"))
    }
}

pub struct OriginalAudio {
    music: BTreeMap<String, PathBuf>,
    effects: BTreeMap<String, PathBuf>,
    voices: BTreeMap<String, PathBuf>,
    movies: BTreeMap<String, PathBuf>,
    tables: Mutex<BTreeMap<String, Arc<VoiceTable>>>,
}

#[derive(Clone, Debug)]
struct VoiceEntry {
    offset: u64,
    size: usize,
}

struct VoiceTable {
    bytes: u64,
    modified: SystemTime,
    entries: BTreeMap<u32, VoiceEntry>,
}

impl OriginalAudio {
    pub fn open(root: &Path) -> Result<Self> {
        Self::open_cancellable(root, &std::sync::atomic::AtomicBool::new(false))
    }

    pub fn open_cancellable(root: &Path, cancel: &std::sync::atomic::AtomicBool) -> Result<Self> {
        let root = root.canonicalize()?;
        let files = scan_cancellable(&root, cancel)?;
        if files.music.is_empty()
            && files.effects.is_empty()
            && files.voices.is_empty()
            && files.movies.is_empty()
        {
            return Err(invalid(
                "安装目录内未找到完整的 NWA 配乐／音效与 zNNNN.ovk 语音资源；请选择受支持的官方中文版安装目录",
            ));
        }
        eprintln!(
            "audio original_scan root={root:?} music={} effects={} voice_archives={} movies={}",
            files.music.len(),
            files.effects.len(),
            files.voices.len(),
            files.movies.len()
        );
        Ok(Self {
            music: files.music,
            effects: files.effects,
            voices: files.voices,
            movies: files.movies,
            tables: Mutex::new(BTreeMap::new()),
        })
    }

    /// Validate the staged copy before the atomic directory swap. Rebase its
    /// indexed paths to the future live directory without opening that path:
    /// a provider-open error must not discard the previously published import.
    #[cfg(any(target_os = "macos", test))]
    pub(super) fn open_for_publish(
        staging: &Path, live: &Path, cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<Self> {
        let staging = staging.canonicalize()?;
        let parent = live.parent().ok_or_else(|| invalid("Missing import parent"))?.canonicalize()?;
        let name = live.file_name().ok_or_else(|| invalid("Missing live import name"))?;
        let live = parent.join(name);
        if staging.parent() != Some(parent.as_path()) || staging == live {
            return Err(invalid("Invalid staged import destination"));
        }
        let mut provider = Self::open_cancellable(&staging, cancel)?;
        for paths in [&mut provider.music, &mut provider.effects, &mut provider.voices, &mut provider.movies] {
            for path in paths.values_mut() {
                let relative = path.strip_prefix(&staging)
                    .map_err(|_| invalid("Imported resource outside staging directory"))?;
                *path = live.join(relative);
            }
        }
        Ok(provider)
    }

    pub fn music(&self, resource: &str) -> Result<Vec<u8>> {
        self.nwa(&self.music, resource)
    }

    pub fn effect(&self, resource: &str) -> Result<Vec<u8>> {
        self.nwa(&self.effects, resource)
    }

    /// Check headers and offset bounds without decoding every PCM sample.
    pub fn check_nwa(&self, id: &str, music: bool) -> Result<(u16, u32, usize)> {
        let path = lookup(if music { &self.music } else { &self.effects }, id)?;
        let mut file = File::open(path)?;
        let len = file.metadata()?.len();
        let mut header = [0; 44];
        file.read_exact(&mut header)?;
        let channels = u16::from_le_bytes(header[..2].try_into().unwrap());
        let rate = u32_at(&header, 4)?;
        let mode = u32_at(&header, 8)? as i32;
        let count = u32_at(&header, 16)? as usize;
        let samples = u32_at(&header, 28)? as usize;
        let size = u32_at(&header, 20)? as usize;
        if !matches!(channels, 1 | 2)
            || u16::from_le_bytes(header[2..4].try_into().unwrap()) != 16
            || !(8000..=192000).contains(&rate)
            || samples == 0
            || size > MAX_AUDIO_BYTES
            || size != samples * 2
            || !samples.is_multiple_of(channels as usize)
        {
            return Err(invalid(format!("{id} 的 NWA 音频头无效")));
        }
        if mode == -1 {
            if len != 44 + size as u64 {
                return Err(invalid(format!("{id} 的 PCM 数据不完整")));
            }
        } else {
            let end = 44u64 + count as u64 * 4;
            let unit = u32_at(&header, 32)? as usize;
            let last = u32_at(&header, 36)? as usize;
            if !(0..=5).contains(&mode)
                || count == 0
                || count > 100_000
                || end > len
                || len != u64::from(u32_at(&header, 24)?)
                || u32_at(&header, 12)? > 1
                || (count - 1)
                    .checked_mul(unit)
                    .and_then(|v| v.checked_add(last))
                    != Some(samples)
            {
                return Err(invalid(format!("{id} 的 NWA 索引不完整")));
            }
            let mut previous = 0;
            for _ in 0..count {
                let mut bytes = [0; 4];
                file.read_exact(&mut bytes)?;
                let offset = u64::from(u32::from_le_bytes(bytes));
                if offset < end || offset >= len || offset <= previous {
                    return Err(invalid(format!("{id} 的音频块越界")));
                }
                previous = offset;
            }
        }
        Ok((channels, rate, samples / channels as usize))
    }

    /// Map a gameplay binding to the physical source file; many voice bindings share an OVK.
    pub(super) fn resource_file(&self, group: usize, id: &str) -> Result<(String, &Path)> {
        let (name, path) = match group {
            0 => (format!("{id}.nwa"), lookup(&self.music, id)?),
            1 => {
                let (bank, _) = voice_key(id)?;
                (format!("{bank}.ovk"), lookup(&self.voices, &bank)?)
            }
            2 => (format!("{id}.nwa"), lookup(&self.effects, id)?),
            _ => ("OP00_HIGH.wmv".into(), lookup(&self.movies, "OP00_HIGH")?),
        };
        Ok((name, path))
    }

    pub fn opening_path(&self) -> Result<&Path> {
        lookup(&self.movies, "OP00_HIGH").map(PathBuf::as_path)
    }

    fn nwa(&self, files: &BTreeMap<String, PathBuf>, resource: &str) -> Result<Vec<u8>> {
        let path = lookup(files, resource)?;
        let mut file = File::open(path)?;
        let size = usize::try_from(file.metadata()?.len()).map_err(|_| invalid("NWA too large"))?;
        if !(44..=MAX_AUDIO_BYTES).contains(&size) {
            return Err(invalid("Invalid NWA file size"));
        }
        let mut data = Vec::with_capacity(size);
        file.by_ref().take(size as u64 + 1).read_to_end(&mut data)?;
        if data.len() != size {
            return Err(invalid("NWA changed while reading"));
        }
        decode_nwa(&data).map_err(|e| invalid(format!("{}: {e}", path.display())))
    }

    /// Validate the indexed voice entry without loading or decoding its audio payload.
    /// Playback rechecks the archive's length and modification time before each read.
    pub fn contains_voice(&self, id: &str) -> Result<bool> {
        let (bank, number) = voice_key(id)?;
        let Some(path) = self.voices.get(&bank) else {
            return Ok(false);
        };
        let mut tables = self
            .tables
            .lock()
            .map_err(|_| invalid("Voice index lock poisoned"))?;
        if !tables.contains_key(&bank) {
            let table = read_voice_table(&mut File::open(path)?)?;
            tables.insert(bank.clone(), Arc::new(table));
        }
        Ok(tables[&bank].entries.contains_key(&number))
    }

    pub fn voice(&self, id: &str) -> Result<Vec<u8>> {
        let (bank, number) = voice_key(id)?;
        let path = lookup(&self.voices, &bank)?;
        let mut file = File::open(path)?;
        let metadata = file.metadata()?;
        let modified = metadata.modified()?;
        let table = {
            let mut tables = self
                .tables
                .lock()
                .map_err(|_| invalid("Voice index lock poisoned"))?;
            if !tables
                .get(&bank)
                .is_some_and(|t| t.bytes == metadata.len() && t.modified == modified)
            {
                let table = read_voice_table(&mut file)?;
                tables.insert(bank.clone(), Arc::new(table));
            }
            Arc::clone(&tables[&bank])
        };
        let entry = table
            .entries
            .get(&number)
            .ok_or_else(|| invalid(format!("Missing original voice: {id}")))?;
        file.seek(SeekFrom::Start(entry.offset))?;
        let mut data = vec![0; entry.size];
        file.read_exact(&mut data)?;
        // Some supported archives obfuscate every Ogg byte with one XOR value.
        let key = data[0] ^ b'O';
        for byte in &mut data {
            *byte ^= key;
        }
        if !data.starts_with(b"OggS") {
            return Err(invalid(format!("Invalid OVK Ogg payload: {id}")));
        }
        let after = file.metadata()?;
        if after.len() != table.bytes || after.modified()? != table.modified {
            return Err(invalid("OVK changed while reading"));
        }
        Ok(data)
    }

    pub fn location(&self, kind: &str, resource: &str) -> String {
        match kind {
            "voice" => voice_key(resource).ok().and_then(|(bank, number)| {
                self.voices
                    .get(&bank)
                    .map(|p| format!("{}#{number}", p.display()))
            }),
            "movie" => self
                .movies
                .get(&resource.to_ascii_uppercase())
                .map(|p| p.display().to_string()),
            "music" => self
                .music
                .get(&resource.to_ascii_uppercase())
                .map(|p| p.display().to_string()),
            "effect" => self
                .effects
                .get(&resource.to_ascii_uppercase())
                .map(|p| p.display().to_string()),
            _ => None,
        }
        .unwrap_or_else(|| format!("original:missing:{kind}/{resource}"))
    }

    /// Read only the original movie's audio into memory; no media cache is written.
    pub fn opening_soundtrack(&self) -> Result<Vec<u8>> {
        use std::process::Stdio;
        let path = lookup(&self.movies, "OP00_HIGH")?;
        let child = ffmpeg(path, &AtomicBool::new(false), FfmpegPurpose::Decode)?
            .args(["-nostdin", "-v", "error", "-threads", "1", "-i"])
            .arg(path)
            .args([
                "-map",
                "0:a:0",
                "-vn",
                "-ac",
                "2",
                "-ar",
                "48000",
                "-c:a",
                "pcm_s16le",
                "-f",
                "wav",
                "pipe:1",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut data = read_audio_child(child, MAX_AUDIO_BYTES, OPENING_DECODE_TIMEOUT)?;
        if data.len() < 44 {
            return Err(invalid("FFmpeg could not decode original OP00 audio"));
        }
        // Streaming WAV headers use unknown lengths. Rewrite lengths to permit exact seeking.
        fix_streaming_wav(&mut data)?;
        Ok(data)
    }
}

fn voice_key(id: &str) -> Result<(String, u32)> {
    // Earlier opening clips use 000, 020, ... 240, explicitly bound to z0414.ovk.
    if id.len() == 3 && id.bytes().all(|b| b.is_ascii_digit()) {
        let number: u32 = id.parse().map_err(|_| invalid("Invalid voice alias"))?;
        if number <= 240 && number.is_multiple_of(20) {
            return Ok(("Z0414".into(), number));
        }
    }
    if id.len() != 9 || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalid("Voice ID must contain 9 digits"));
    }
    let number: u32 = id.parse().map_err(|_| invalid("Invalid voice ID"))?;
    Ok((format!("Z{:04}", number / 100_000), number % 100_000))
}

fn lookup<'a>(files: &'a BTreeMap<String, PathBuf>, resource: &str) -> Result<&'a PathBuf> {
    if resource.is_empty()
        || !resource
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_')
    {
        return Err(invalid("Invalid original audio resource name"));
    }
    files
        .get(&resource.to_ascii_uppercase())
        .ok_or_else(|| invalid(format!("Missing original audio: {resource}")))
}

#[derive(Default)]
struct AudioIndex {
    music: BTreeMap<String, PathBuf>,
    effects: BTreeMap<String, PathBuf>,
    voices: BTreeMap<String, PathBuf>,
    movies: BTreeMap<String, PathBuf>,
}

fn scan_cancellable(root: &Path, cancel: &std::sync::atomic::AtomicBool) -> Result<AudioIndex> {
    let mut files = AudioIndex::default();
    let mut pending = vec![(root.to_path_buf(), 0)];
    let mut count = 0;
    while let Some((directory, depth)) = pending.pop() {
        for entry in fs::read_dir(&directory)? {
            if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(io::Error::new(io::ErrorKind::Interrupted, "扫描已取消"));
            }
            let entry = entry?;
            count += 1;
            if count > 100_000 {
                return Err(invalid("扫描目录过大，请选择更具体的游戏安装目录"));
            }
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_dir() {
                if entry.file_name() == ".git" {
                    continue;
                }
                if depth >= 16 {
                    return Err(invalid("资源目录嵌套过深，请选择更具体的游戏安装目录"));
                }
                pending.push((path, depth + 1));
                continue;
            }
            // Do not follow directory symlinks or leave the selected installation.
            if !kind.is_file() && !(kind.is_symlink() && path.is_file()) {
                continue;
            }
            let extension = path
                .extension()
                .map(|e| e.to_string_lossy().to_ascii_lowercase())
                .unwrap_or_default();
            let id = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_uppercase();
            let target = match extension.as_str() {
                "nwa" if id.starts_with("BGM") => &mut files.music,
                "nwa" => &mut files.effects,
                "ovk"
                    if id.len() == 5
                        && id.starts_with('Z')
                        && id[1..].bytes().all(|b| b.is_ascii_digit()) =>
                {
                    &mut files.voices
                }
                "wmv" | "omv" => &mut files.movies,
                _ => continue,
            };
            let path = path.canonicalize()?;
            if !path.starts_with(root) {
                return Err(invalid(
                    "Original resource is outside the selected installation",
                ));
            }
            if let Some(previous) = target.get(&id) {
                if previous != &path {
                    return Err(invalid(format!(
                        "原版资源编号 {id} 存在多份文件：{}；{}。请选择包含单份游戏的目录",
                        previous.display(),
                        path.display()
                    )));
                }
            } else {
                target.insert(id, path);
            }
        }
    }
    Ok(files)
}

fn read_voice_table(file: &mut File) -> Result<VoiceTable> {
    file.seek(SeekFrom::Start(0))?;
    let metadata = file.metadata()?;
    let mut count = [0; 4];
    file.read_exact(&mut count)?;
    let count = u32::from_le_bytes(count) as usize;
    let end = 4 + count
        .checked_mul(16)
        .ok_or_else(|| invalid("OVK table overflow"))?;
    if count > 100_000 || end as u64 > metadata.len() {
        return Err(invalid("Invalid OVK table size"));
    }
    let mut entries = BTreeMap::new();
    let mut spans = Vec::with_capacity(count);
    for _ in 0..count {
        let mut row = [0; 16];
        file.read_exact(&mut row)?;
        let size = u32_at(&row, 0)? as usize;
        let offset = u32_at(&row, 4)? as u64;
        let number = u32_at(&row, 8)?;
        if !(4..=MAX_AUDIO_BYTES).contains(&size)
            || offset < end as u64
            || offset + size as u64 > metadata.len()
            || number >= 100_000
        {
            return Err(invalid("Invalid OVK entry bounds or number"));
        }
        if entries
            .insert(number, VoiceEntry { offset, size })
            .is_some()
        {
            return Err(invalid("Duplicate OVK voice number"));
        }
        spans.push((offset, offset + size as u64));
    }
    spans.sort_unstable();
    if spans.windows(2).any(|p| p[0].1 > p[1].0) {
        return Err(invalid("Overlapping OVK entries"));
    }
    if let Some(entry) = entries.values().next() {
        file.seek(SeekFrom::Start(entry.offset))?;
        let mut magic = [0; 4];
        file.read_exact(&mut magic)?;
        let key = magic[0] ^ b'O';
        if magic.map(|b| b ^ key) != *b"OggS" {
            return Err(invalid("OVK 音频数据格式无法识别"));
        }
    }
    Ok(VoiceTable {
        bytes: metadata.len(),
        modified: metadata.modified()?,
        entries,
    })
}

fn u32_at(data: &[u8], offset: usize) -> Result<u32> {
    let bytes = data
        .get(offset..offset + 4)
        .ok_or_else(|| invalid("Truncated audio header"))?;
    Ok(u32::from_le_bytes(bytes.try_into().unwrap()))
}

struct Bits<'a> {
    data: &'a [u8],
    position: usize,
}
impl Bits<'_> {
    fn get(&mut self, count: usize) -> Result<i32> {
        if self.position + count > self.data.len() * 8 {
            return Err(invalid("Truncated NWA bitstream"));
        }
        let mut value = 0;
        for i in 0..count {
            value |=
                i32::from((self.data[(self.position + i) / 8] >> ((self.position + i) % 8)) & 1)
                    << i;
        }
        self.position += count;
        Ok(value)
    }
}

pub fn decode_nwa(data: &[u8]) -> Result<Vec<u8>> {
    if data.len() < 44 {
        return Err(invalid("Truncated NWA header"));
    }
    let channels = u16::from_le_bytes(data[..2].try_into().unwrap());
    let bits = u16::from_le_bytes(data[2..4].try_into().unwrap());
    let rate = u32_at(data, 4)?;
    let mode = u32_at(data, 8)? as i32;
    let zeros = u32_at(data, 12)?;
    let count = u32_at(data, 16)? as usize;
    let size = u32_at(data, 20)? as usize;
    let samples = u32_at(data, 28)? as usize;
    if !matches!(channels, 1 | 2)
        || bits != 16
        || !(8000..=192000).contains(&rate)
        || size > MAX_AUDIO_BYTES
        || size != samples * 2
        || !samples.is_multiple_of(channels as usize)
    {
        return Err(invalid("Unsupported or inconsistent NWA PCM header"));
    }
    let mut wav = Vec::with_capacity(44 + size);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + size as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt \x10\0\0\0\x01\0");
    wav.extend_from_slice(&channels.to_le_bytes());
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&(rate * channels as u32 * 2).to_le_bytes());
    wav.extend_from_slice(&(channels * 2).to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(size as u32).to_le_bytes());
    if mode == -1 {
        if data.len() != 44 + size {
            return Err(invalid("Truncated or oversized raw NWA"));
        }
        wav.extend_from_slice(&data[44..]);
        return Ok(wav);
    }
    let unit = u32_at(data, 32)? as usize;
    let last = u32_at(data, 36)? as usize;
    let last_size = u32_at(data, 40)? as usize;
    let table_end = 44
        + count
            .checked_mul(4)
            .ok_or_else(|| invalid("NWA table overflow"))?;
    let total = count
        .checked_sub(1)
        .and_then(|n| n.checked_mul(unit))
        .and_then(|n| n.checked_add(last));
    if !(0..=5).contains(&mode)
        || zeros > 1
        || count == 0
        || total != Some(samples)
        || table_end > data.len()
        || u32_at(data, 24)? as usize != data.len()
    {
        return Err(invalid("Invalid compressed NWA header"));
    }
    let modifier = match mode {
        0 => 5,
        1 => 4,
        2 => 3,
        _ => mode + 3,
    };
    let (width, shift, escape_width, escape_shift) = match modifier {
        3 => (3, 5, 6, 11),
        4 => (4, 4, 7, 10),
        5 => (5, 3, 8, 9),
        6 => (6, 2, 8, 9),
        7 => (7, 2, 8, 9),
        _ => (8, 2, 8, 9),
    };
    for block in 0..count {
        let start = u32_at(data, 44 + block * 4)? as usize;
        let end = if block + 1 == count {
            start
                .checked_add(last_size)
                .ok_or_else(|| invalid("NWA block overflow"))?
        } else {
            u32_at(data, 48 + block * 4)? as usize
        };
        if start < table_end || end <= start || end > data.len() {
            return Err(invalid("Invalid NWA block bounds"));
        }
        let chunk = &data[start..end];
        let header = channels as usize * 2;
        if chunk.len() < header {
            return Err(invalid("Truncated NWA channel predictors"));
        }
        let mut predictors = [0i32; 2];
        for (channel, predictor) in predictors.iter_mut().enumerate().take(channels as usize) {
            *predictor =
                i16::from_le_bytes(chunk[channel * 2..channel * 2 + 2].try_into().unwrap()) as i32;
        }
        let mut reader = Bits {
            data: chunk,
            position: header * 8,
        };
        let mut repeat = 0;
        for sample in 0..if block + 1 == count { last } else { unit } {
            let value = &mut predictors[sample % channels as usize];
            if repeat > 0 {
                repeat -= 1;
            } else {
                let code = reader.get(3)?;
                if code == 0 && zeros != 0 {
                    repeat = reader.get(1)?;
                    if repeat == 1 {
                        repeat = reader.get(2)?;
                        if repeat == 3 {
                            repeat = reader.get(8)?;
                        }
                    }
                } else if code > 0 {
                    if code == 7 && reader.get(1)? == 1 {
                        *value = 0;
                    } else {
                        let (width, shift) = if code == 7 {
                            (escape_width, escape_shift)
                        } else {
                            (width, shift + code - 1)
                        };
                        let delta = reader.get(width)?;
                        let sign = 1 << (width - 1);
                        let magnitude = (delta & (sign - 1)) << shift;
                        *value = if delta & sign != 0 {
                            value.wrapping_sub(magnitude)
                        } else {
                            value.wrapping_add(magnitude)
                        };
                    }
                }
            }
            wav.extend_from_slice(&(*value as i16).to_le_bytes());
        }
    }
    if wav.len() != size + 44 {
        return Err(invalid("NWA decoded length mismatch"));
    }
    Ok(wav)
}

fn fix_streaming_wav(data: &mut [u8]) -> Result<()> {
    if !data.starts_with(b"RIFF") || data.get(8..12) != Some(b"WAVE") {
        return Err(invalid("Invalid movie WAV"));
    }
    let riff = u32::try_from(data.len() - 8).map_err(|_| invalid("Movie WAV too large"))?;
    data[4..8].copy_from_slice(&riff.to_le_bytes());
    let mut offset = 12;
    while offset + 8 <= data.len() {
        if &data[offset..offset + 4] == b"data" {
            let size = u32::try_from(data.len() - offset - 8).unwrap();
            data[offset + 4..offset + 8].copy_from_slice(&size.to_le_bytes());
            return Ok(());
        }
        let size = u32_at(data, offset + 4)? as usize;
        offset = offset
            .checked_add(8 + size + size % 2)
            .ok_or_else(|| invalid("WAV chunk overflow"))?;
    }
    Err(invalid("Missing movie WAV data chunk"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn opening_audio_child_enforces_size_exit_and_total_deadline() {
        use std::{process::{Command, Stdio}, time::{Duration, Instant}};
        let spawn = |script: &str| Command::new("sh")
            .args(["-c", script])
            .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null())
            .spawn().unwrap();
        assert_eq!(
            read_audio_child(spawn("printf wave"), 16, Duration::from_secs(2)).unwrap(),
            b"wave"
        );
        assert_eq!(
            read_audio_child(spawn("printf wave"), 2, Duration::from_secs(2)).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert!(read_audio_child(spawn("exit 3"), 16, Duration::from_secs(2)).is_err());
        let start = Instant::now();
        assert_eq!(
            read_audio_child(spawn("printf wave; exec sleep 30"), 16, Duration::from_millis(200))
                .unwrap_err().kind(),
            io::ErrorKind::TimedOut
        );
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[cfg(unix)]
    fn helper_placeholder(path: &Path, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"synthetic path fixture; never executed").unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn macos_helper_discovery_prefers_bundle_then_brew_and_ignores_nonexecutables() {
        let root = std::env::temp_dir().join(format!(
            "macos-helper-test-{}-priority",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        let root = Fixture(root);
        let exe = root.0.join("Example App.app/Contents/MacOS/program");
        let helper = root.0.join("Example App.app/Contents/Helpers/ffmpeg");
        let brew = root.0.join("homebrew");
        let full = brew.join("opt/ffmpeg-full/bin/ffmpeg");
        let normal = brew.join("opt/ffmpeg/bin/ffmpeg");
        let bin = brew.join("bin/ffmpeg");
        let other = root.0.join("other-prefix");
        let other_bin = other.join("bin/ffmpeg");
        let prefixes = [brew.as_path(), other.as_path()];
        for path in [&helper, &full, &normal, &bin, &other_bin] {
            helper_placeholder(path, 0o755);
        }
        for path in [&helper, &full, &normal, &bin, &other_bin] {
            assert_eq!(
                macos_ffmpeg_candidates(Some(&exe), &prefixes, None).first(),
                Some(path)
            );
            helper_placeholder(path, 0o644);
        }
        assert!(macos_ffmpeg_candidates(Some(&exe), &prefixes, None).is_empty());
        fs::remove_file(&bin).unwrap();
        fs::create_dir(&bin).unwrap();
        assert!(macos_ffmpeg_candidates(None, &prefixes, None).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn macos_helper_discovery_rejects_bundle_escape_and_allows_homebrew_symlinks() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!(
            "macos-helper-test-{}-links",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        let root = Fixture(root);
        let exe = root.0.join("Example.app/Contents/MacOS/program");
        let helper = root.0.join("Example.app/Contents/Helpers/ffmpeg");
        let external = root.0.join("cellar/ffmpeg");
        helper_placeholder(&external, 0o755);
        fs::create_dir_all(helper.parent().unwrap()).unwrap();
        symlink(&external, &helper).unwrap();
        let brew = root.0.join("homebrew");
        let bin = brew.join("bin/ffmpeg");
        fs::create_dir_all(bin.parent().unwrap()).unwrap();
        symlink(&external, &bin).unwrap();

        assert!(macos_ffmpeg_candidates(Some(&exe), &[], None).is_empty());
        assert_eq!(macos_ffmpeg_candidates(Some(&exe), &[&brew], None), vec![bin]);

        let standalone = root.0.join("standalone/Contents/MacOS/program");
        let unbundled = root.0.join("standalone/Contents/Helpers/ffmpeg");
        helper_placeholder(&unbundled, 0o755);
        assert!(macos_ffmpeg_candidates(Some(&standalone), &[], None).is_empty());
    }

    #[cfg(unix)]
    fn helper_script(path: &Path, script: &str) {
        helper_placeholder(path, 0o755);
        fs::write(path, format!("#!/bin/sh\n{script}\n")).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn ffmpeg_fallback_checks_every_path_candidate_and_reaps_timeouts() {
        use std::{
            sync::atomic::AtomicBool,
            time::{Duration, Instant},
        };
        let f = fixture("ffmpeg-fallback");
        let exe = f.0.join("Example.app/Contents/MacOS/program");
        let helper = f.0.join("Example.app/Contents/Helpers/ffmpeg");
        let brew = f.0.join("homebrew");
        let brew_ffmpeg = brew.join("bin/ffmpeg");
        let path1 = f.0.join("first-path");
        let path2 = f.0.join("second-path");
        let missing_loader = brew.join("opt/ffmpeg/bin/ffmpeg");
        let p1 = path1.join("ffmpeg");
        let p2 = path2.join("ffmpeg");
        // Wrong executable format or missing interpreter, nonzero status,
        // and a hung process all yield to a working candidate.
        helper_placeholder(&helper, 0o755);
        helper_placeholder(&missing_loader, 0o755);
        fs::write(&missing_loader, b"#!/nonexistent-ffmpeg-interpreter\n").unwrap();
        helper_script(&brew_ffmpeg, "exit 77");
        helper_script(&p1, "while :; do :; done");
        helper_script(&p2, "exit 0");
        let path = std::env::join_paths([&path1, &path1, &path2]).unwrap();
        let candidates = macos_ffmpeg_candidates(Some(&exe), &[&brew], Some(&path));
        assert_eq!(
            candidates,
            vec![helper, missing_loader, brew_ffmpeg, p1, p2.clone()]
        );

        let cancel = AtomicBool::new(false);
        let start = Instant::now();
        let timeout = Duration::from_millis(300);
        let total = Duration::from_secs(3);
        let selected = select_ffmpeg(
            &candidates,
            &f.0.join("synthetic.wmv"),
            FfmpegPurpose::Decode,
            &cancel,
            timeout,
            total,
        )
        .unwrap();
        assert_eq!(selected, p2);
        assert!(start.elapsed() < total);
        let error = select_ffmpeg(
            &candidates[..4],
            &f.0.join("synthetic.wmv"),
            FfmpegPurpose::Decode,
            &cancel,
            timeout,
            total,
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("brew install ffmpeg"));
        assert!(error.contains("77"));
        assert!(error.contains("超时"));
        assert!(error.contains("synthetic.wmv"));
        let error = select_ffmpeg(
            &[],
            &f.0.join("synthetic.wmv"),
            FfmpegPurpose::Decode,
            &cancel,
            timeout,
            total,
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("未找到可执行工具"));
    }

    #[cfg(unix)]
    #[test]
    fn ffmpeg_fallback_cancellation_and_total_deadline() {
        use std::{
            sync::atomic::{AtomicBool, Ordering},
            time::{Duration, Instant},
        };
        let f = fixture("ffmpeg-cancel");
        let slow = f.0.join("slow/ffmpeg");
        let later = f.0.join("later/ffmpeg");
        helper_script(&slow, "while :; do :; done");
        helper_script(&later, "exit 0");
        let candidates = vec![slow, later];
        let cancel = AtomicBool::new(false);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                std::thread::sleep(Duration::from_millis(100));
                cancel.store(true, Ordering::Relaxed);
            });
            let started = Instant::now();
            let error = select_ffmpeg(
                &candidates,
                &f.0.join("synthetic.wmv"),
                FfmpegPurpose::Decode,
                &cancel,
                Duration::from_secs(5),
                Duration::from_secs(8),
            )
            .unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::Interrupted);
            assert!(started.elapsed() < Duration::from_secs(3));
        });
        cancel.store(false, Ordering::Relaxed);
        let error = select_ffmpeg(
            &candidates,
            &f.0.join("synthetic.wmv"),
            FfmpegPurpose::Decode,
            &cancel,
            Duration::from_secs(5),
            Duration::from_millis(200),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("总时限"));
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "requires a real FFmpeg on PATH; synthetic audio only"]
    fn ffmpeg_fallback_real_synthetic_audio() {
        use std::{process::Command, sync::atomic::AtomicBool, time::Duration};
        let f = fixture("ffmpeg-real");
        let ffmpeg = std::env::split_paths(&std::env::var_os("PATH").unwrap())
            .map(|dir| dir.join("ffmpeg"))
            .find(|path| path.is_file())
            .expect("install FFmpeg to run this synthetic test");
        let wav = f.0.join("silence.wav");
        let movie = f.0.join("silence.wmv");
        let broken = f.0.join("broken/ffmpeg");
        helper_script(&broken, "exit 1");
        // A short, generated PCM clip; no original files or game assets.
        let size = 44100u32 * 2 / 2;
        let mut nwa = vec![0u8; 44 + size as usize];
        nwa[..2].copy_from_slice(&1u16.to_le_bytes());
        nwa[2..4].copy_from_slice(&16u16.to_le_bytes());
        nwa[4..8].copy_from_slice(&44100u32.to_le_bytes());
        nwa[8..12].copy_from_slice(&(-1i32).to_le_bytes());
        nwa[20..24].copy_from_slice(&size.to_le_bytes());
        nwa[28..32].copy_from_slice(&(size / 2).to_le_bytes());
        fs::write(&wav, decode_nwa(&nwa).unwrap()).unwrap();
        assert!(
            Command::new(&ffmpeg)
                .args(["-nostdin", "-v", "error", "-i"])
                .arg(&wav)
                .args(["-c:a", "wmav2", "-f", "asf"])
                .arg(&movie)
                .status()
                .unwrap()
                .success()
        );
        let candidates = vec![broken, ffmpeg.clone()];
        for purpose in [FfmpegPurpose::Decode, FfmpegPurpose::Import] {
            let selected = select_ffmpeg(
                &candidates,
                &movie,
                purpose,
                &AtomicBool::new(false),
                Duration::from_secs(5),
                Duration::from_secs(10),
            )
            .unwrap();
            assert_eq!(selected, ffmpeg);
        }
        fs::write(&movie, b"not an audio file").unwrap();
        assert!(select_ffmpeg(
            &candidates,
            &movie,
            FfmpegPurpose::Decode,
            &AtomicBool::new(false),
            Duration::from_secs(5),
            Duration::from_secs(10),
        )
        .is_err());
    }

    #[test]
    fn voice_numbers_and_unsafe_resource_names() {
        assert_eq!(voice_key("041400260").unwrap(), ("Z0414".into(), 260));
        assert_eq!(voice_key("800000760").unwrap(), ("Z8000".into(), 760));
        for id in ["41400260", "04140026x", "../BGM01", ""] {
            assert!(voice_key(id).is_err());
        }
        assert_eq!(voice_key("000").unwrap(), ("Z0414".into(), 0));
        assert_eq!(voice_key("240").unwrap(), ("Z0414".into(), 240));
        assert!(voice_key("001").is_err());
        assert!(voice_key("260").is_err());
        let files = BTreeMap::new();
        assert!(lookup(&files, "../BGM01").is_err());
        assert!(decode_nwa(&[0; 43]).is_err());
    }

    #[test]
    fn raw_pcm_and_truncation() {
        let mut data = vec![0; 44];
        data[..2].copy_from_slice(&1u16.to_le_bytes());
        data[2..4].copy_from_slice(&16u16.to_le_bytes());
        data[4..8].copy_from_slice(&44100u32.to_le_bytes());
        data[8..12].copy_from_slice(&(-1i32).to_le_bytes());
        data[20..24].copy_from_slice(&4u32.to_le_bytes());
        data[28..32].copy_from_slice(&2u32.to_le_bytes());
        data.extend_from_slice(&[0, 128, 255, 127]);
        let wav = decode_nwa(&data).unwrap();
        assert_eq!(&wav[44..], &[0, 128, 255, 127]);
        assert_eq!(u32_at(&wav, 40).unwrap(), 4);
        data.pop();
        assert!(decode_nwa(&data).is_err());
        data[20..24].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(decode_nwa(&data).is_err());
    }

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn fixture(name: &str) -> Fixture {
        let path = std::env::temp_dir().join(format!(
            "clannad-original-test-{}-{name}",
            std::process::id()
        ));
        for dir in ["BGM", "Wav", "Koe"] {
            fs::create_dir_all(path.join(dir)).unwrap();
        }
        for file in ["BGM/BGM01.NWA", "Wav/S00.nwa"] {
            fs::write(path.join(file), [0u8; 44]).unwrap();
        }
        let mut bytes = Vec::new();
        bytes.extend(1u32.to_le_bytes());
        for value in [8u32, 20, 260, 0] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(b"OggStest");
        fs::write(path.join("Koe/Z0414.OVK"), bytes).unwrap();
        Fixture(path)
    }

    #[test]
    fn case_insensitive_lookup_and_missing_files() {
        let f = fixture("case");
        let audio = OriginalAudio::open(&f.0).unwrap();
        assert!(audio.contains_voice("041400260").unwrap());
        assert!(!audio.contains_voice("041400261").unwrap());
        assert!(!audio.contains_voice("999900000").unwrap());
        assert_eq!(audio.voice("041400260").unwrap(), b"OggStest");
        for id in ["041400261", "04140026x", "../BGM01"] {
            assert!(audio.voice(id).is_err());
        }
        assert!(audio.music("../BGM01").is_err());
        assert!(audio.music("MISSING").is_err());
        fs::remove_file(f.0.join("Koe/Z0414.OVK")).unwrap();
        assert!(audio.voice("041400260").is_err());
    }

    #[test]
    fn invalid_archive_bounds_and_payload_are_rejected() {
        for (tag, offset, size) in [
            ("header", 4u32, 8u32),
            ("past-end", 999, 8),
            ("short", 20, 3),
        ] {
            let f = fixture(tag);
            let path = f.0.join("Koe/Z0414.OVK");
            let mut bytes = fs::read(&path).unwrap();
            bytes[4..8].copy_from_slice(&size.to_le_bytes());
            bytes[8..12].copy_from_slice(&offset.to_le_bytes());
            fs::write(path, bytes).unwrap();
            assert!(
                OriginalAudio::open(&f.0)
                    .unwrap()
                    .voice("041400260")
                    .is_err()
            );
        }
        let f = fixture("payload");
        let path = f.0.join("Koe/Z0414.OVK");
        let mut bytes = fs::read(&path).unwrap();
        bytes[20..].copy_from_slice(b"bad-data");
        fs::write(path, bytes).unwrap();
        assert!(
            OriginalAudio::open(&f.0)
                .unwrap()
                .voice("041400260")
                .is_err()
        );
    }

    #[test]
    fn changed_archives_and_ambiguous_directories_are_rejected() {
        let f = fixture("stale");
        let audio = OriginalAudio::open(&f.0).unwrap();
        assert!(audio.voice("041400260").is_ok());
        fs::write(f.0.join("Koe/Z0414.OVK"), [0u8; 8]).unwrap();
        assert!(audio.voice("041400260").is_err());
        let f = fixture("collision");
        fs::create_dir(f.0.join("bgm")).unwrap();
        fs::write(f.0.join("bgm/bgm01.nwa"), [0u8; 44]).unwrap();
        assert!(OriginalAudio::open(&f.0).is_err());
        let f = fixture("empty");
        fs::remove_file(f.0.join("BGM/BGM01.NWA")).unwrap();
        assert!(OriginalAudio::open(&f.0).unwrap().contains_voice("041400260").unwrap());
        fs::remove_file(f.0.join("Wav/S00.nwa")).unwrap();
        fs::remove_file(f.0.join("Koe/Z0414.OVK")).unwrap();
        assert!(OriginalAudio::open(&f.0).is_err());
    }

    #[test]
    fn discovers_renamed_nested_resource_directories() {
        let f = fixture("nested");
        fs::create_dir_all(f.0.join("GameData/资料/音频")).unwrap();
        fs::rename(f.0.join("BGM"), f.0.join("GameData/资料/音频/音乐")).unwrap();
        fs::rename(f.0.join("Wav"), f.0.join("GameData/资料/音频/效果")).unwrap();
        fs::rename(f.0.join("Koe"), f.0.join("GameData/资料/音频/人物")).unwrap();
        let audio = OriginalAudio::open(&f.0).unwrap();
        assert!(audio.contains_voice("041400260").unwrap());
        assert!(!audio.contains_voice("041400261").unwrap());
        assert!(!audio.contains_voice("999900000").unwrap());
        assert_eq!(audio.voice("041400260").unwrap(), b"OggStest");
        assert!(audio.location("voice", "041400260").contains("人物"));
        assert!(audio.location("music", "BGM01").contains("音乐"));
        assert!(audio.location("effect", "S00").contains("效果"));
    }

    #[test]
    #[ignore = "needs CLANNAD_ORIGINAL_GAME_DIR and CLANNAD_AUDIO_REFERENCE"]
    fn official_audio_matches_existing_lossless_reference() {
        let root = PathBuf::from(std::env::var_os("CLANNAD_ORIGINAL_GAME_DIR").unwrap());
        let reference = PathBuf::from(std::env::var_os("CLANNAD_AUDIO_REFERENCE").unwrap());
        let provider = OriginalAudio::open(&root).unwrap();
        let mut nwa_count = 0;
        for (files, folder) in [(&provider.music, "bgm"), (&provider.effects, "sfx")] {
            for (id, path) in files {
                let actual = provider.nwa(files, id).unwrap();
                let target = reference
                    .join(folder)
                    .join(path.file_stem().unwrap())
                    .with_extension("wav");
                let expected = fs::read(&target).unwrap();
                assert!(actual == expected, "NWA PCM differs: {}", path.display());
                nwa_count += 1;
            }
        }
        let mut voice_count = 0;
        for (bank, path) in &provider.voices {
            let table = read_voice_table(&mut File::open(path).unwrap()).unwrap();
            let number: u32 = bank[1..].parse().unwrap();
            for entry in table.entries.keys() {
                let id = format!("{:09}", number * 100_000 + entry);
                let actual = provider.voice(&id).unwrap();
                let target = reference.join("voice").join(format!(
                    "{}_{}.ogg",
                    path.file_stem().unwrap().to_string_lossy(),
                    entry
                ));
                let expected = fs::read(&target).unwrap();
                assert!(actual == expected, "OVK payload differs: {id}");
                voice_count += 1;
            }
        }
        println!(
            "Original audio verified: {nwa_count} NWA files, {voice_count} OVK clips in {} archives",
            provider.voices.len()
        );
    }
}
