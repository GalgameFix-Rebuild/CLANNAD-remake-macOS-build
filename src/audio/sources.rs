//! Prefer loose local audio. Discover the original game only when a file is missing.
use super::original::OriginalAudio;
use std::{
    borrow::Cow,
    collections::BTreeMap,
    fs::File,
    io::{self, Read},
    path::{Component, Path, PathBuf},
    sync::{Arc, Mutex, OnceLock, RwLock},
};

static SOURCES: OnceLock<RwLock<Arc<Sources>>> = OnceLock::new();
static FAILURE: Mutex<Option<String>> = Mutex::new(None);
const MAX_BYTES: u64 = 256 * 1024 * 1024;

pub(super) fn configure(original: Option<PathBuf>, force_original: bool) -> io::Result<()> {
    if force_original && original.is_none() {
        return Err(io::Error::other(
            "强制原版或原版检查模式需要 --original-audio 原版目录",
        ));
    }
    let sources = Sources::new(local_roots(), original, force_original);
    if force_original {
        sources.original()?;
    }
    eprintln!(
        "audio mode={} original={} embedded_original_fallback={}",
        if force_original {
            "original-only"
        } else {
            "local-first"
        },
        if sources.original_path.is_some() {
            "configured"
        } else {
            "not-configured"
        },
        "disabled",
    );
    install(sources);
    Ok(())
}

pub(super) fn current() -> Arc<Sources> {
    Arc::clone(
        &SOURCES
            .get_or_init(|| RwLock::new(Arc::new(Sources::new(local_roots(), None, false))))
            .read()
            .unwrap_or_else(|e| e.into_inner()),
    )
}

pub(super) fn install(sources: Sources) {
    let sources = Arc::new(sources);
    let shared = SOURCES.get_or_init(|| RwLock::new(Arc::clone(&sources)));
    *shared.write().unwrap_or_else(|e| e.into_inner()) = sources;
    let _ = take_failure();
}

pub(super) fn failed(kind: &str, id: &str, error: &dyn std::fmt::Display) {
    if matches!(kind, "voice" | "music" | "effect") {
        let mut failure = FAILURE.lock().unwrap_or_else(|e| e.into_inner());
        if failure.is_none() {
            *failure = Some(format!("音频资源无法读取：{kind}/{id}\n{error}"));
        }
    }
}

pub(crate) fn take_failure() -> Option<String> {
    FAILURE.lock().unwrap_or_else(|e| e.into_inner()).take()
}

pub(super) fn local_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            roots.push(parent.to_path_buf());
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        if !roots.contains(&cwd) {
            roots.push(cwd);
        }
    }
    roots
}

pub(super) struct Sources {
    roots: Vec<PathBuf>,
    original_path: Option<PathBuf>,
    original: OnceLock<Result<OriginalAudio, String>>,
    force_original: bool,
    selected: Mutex<BTreeMap<(String, String), String>>,
}

impl Sources {
    pub(super) fn verified(
        roots: Vec<PathBuf>,
        path: Option<PathBuf>,
        force: bool,
        provider: Option<OriginalAudio>,
    ) -> Self {
        let sources = Self::new(roots, path, force);
        if let Some(provider) = provider {
            let _ = sources.original.set(Ok(provider));
        }
        sources
    }
    pub(super) fn new(
        roots: Vec<PathBuf>,
        original_path: Option<PathBuf>,
        force_original: bool,
    ) -> Self {
        Self {
            roots,
            original_path,
            original: OnceLock::new(),
            force_original,
            selected: Mutex::new(BTreeMap::new()),
        }
    }

    pub(super) fn original_only(&self) -> bool {
        self.force_original
    }

    pub(super) fn original(&self) -> io::Result<Option<&OriginalAudio>> {
        let Some(path) = &self.original_path else {
            return Ok(None);
        };
        match self.original.get_or_init(|| {
            OriginalAudio::open(path).map_err(|e| format!("{}: {e}", path.display()))
        }) {
            Ok(provider) => Ok(Some(provider)),
            Err(error) => Err(io::Error::other(error.clone())),
        }
    }

    pub(super) fn selected(&self, kind: &str, id: &str) -> Option<String> {
        self.selected
            .lock()
            .ok()?
            .get(&(kind.into(), id.into()))
            .cloned()
    }

    fn remember(&self, kind: &str, id: &str, location: String) -> io::Result<()> {
        self.selected
            .lock()
            .map_err(|_| io::Error::other("Audio source lock poisoned"))?
            .insert((kind.into(), id.into()), location);
        Ok(())
    }

    pub(super) fn local_path(&self, paths: &[String]) -> io::Result<Option<PathBuf>> {
        for relative in paths {
            let relative = Path::new(relative);
            if !relative
                .components()
                .all(|c| matches!(c, Component::Normal(_)))
            {
                return Err(io::Error::other("Invalid local audio path"));
            }
            for root in &self.roots {
                let path = root.join(relative);
                let metadata = match std::fs::metadata(&path) {
                    Ok(metadata) => metadata,
                    Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                    Err(error) => {
                        return Err(io::Error::new(
                            error.kind(),
                            format!("{}: {error}", path.display()),
                        ));
                    }
                };
                if !metadata.is_file() {
                    return Err(io::Error::other("Local audio path is not a file"));
                }
                if metadata.len() > MAX_BYTES {
                    return Err(io::Error::other("Local audio exceeds limit"));
                }
                return Ok(Some(path));
            }
        }
        Ok(None)
    }

    pub(super) fn contains(
        &self,
        kind: &str,
        local_paths: &[String],
        embedded_available: bool,
        in_original: impl FnOnce(&OriginalAudio) -> io::Result<bool>,
    ) -> io::Result<bool> {
        let standalone = matches!(kind, "anime" | "generated");
        if !self.force_original || standalone {
            if self.local_path(local_paths)?.is_some() {
                return Ok(true);
            }
        }
        if !standalone {
            if let Some(provider) = self.original()? {
                return in_original(provider);
            }
        }
        Ok(standalone && embedded_available)
    }

    pub(super) fn load(
        &self,
        kind: &str,
        id: &str,
        local_paths: &[String],
        embedded: Option<&'static [u8]>,
        from_original: impl FnOnce(&OriginalAudio) -> io::Result<Vec<u8>>,
    ) -> io::Result<Cow<'static, [u8]>> {
        let standalone = matches!(kind, "anime" | "generated");
        if !self.force_original || standalone {
            if let Some(path) = self.local_path(local_paths)? {
                let mut bytes = Vec::new();
                File::open(&path)?
                    .take(MAX_BYTES + 1)
                    .read_to_end(&mut bytes)?;
                if bytes.len() as u64 > MAX_BYTES {
                    return Err(io::Error::other("Local audio exceeds limit"));
                }
                self.remember(kind, id, path.display().to_string())?;
                return Ok(Cow::Owned(bytes));
            }
        }
        if !standalone {
            if let Some(provider) = self.original()? {
                let bytes = from_original(provider)?;
                self.remember(
                    kind,
                    id,
                    provider.location(
                        if id == "OP00" { "movie" } else { kind },
                        if id == "OP00" { "OP00_HIGH" } else { id },
                    ),
                )?;
                return Ok(Cow::Owned(bytes));
            }
        }
        // Only independently supplied sounds may use embedded bytes.
        if standalone {
            if let Some(bytes) = embedded {
                self.remember(
                    kind,
                    id,
                    format!(
                        "embedded:{}",
                        local_paths.first().map(String::as_str).unwrap_or(id)
                    ),
                )?;
                return Ok(Cow::Borrowed(bytes));
            }
        }
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Missing audio: {kind}/{id}; no original audio fallback available"),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        sync::atomic::{AtomicUsize, Ordering},
    };

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn fixture(name: &str) -> Fixture {
        let root =
            std::env::temp_dir().join(format!("clannad-source-test-{}-{name}", std::process::id()));
        fs::create_dir_all(root.join("assets/audio")).unwrap();
        Fixture(root)
    }

    #[test]
    fn local_file_wins_without_accessing_an_invalid_original_directory() {
        let root = fixture("local-first");
        fs::write(root.0.join("assets/audio/title.ogg"), b"local").unwrap();
        let sources = Sources::new(
            vec![root.0.clone()],
            Some(root.0.join("does-not-exist")),
            false,
        );
        let calls = AtomicUsize::new(0);
        let bytes = sources
            .load(
                "music",
                "BGM30",
                &["assets/audio/title.ogg".into()],
                Some(b"embedded"),
                |_| {
                    calls.fetch_add(1, Ordering::Relaxed);
                    Ok(b"original".to_vec())
                },
            )
            .unwrap();
        assert_eq!(bytes.as_ref(), b"local");
        assert_eq!(calls.load(Ordering::Relaxed), 0);
        assert!(sources.original.get().is_none());
        assert!(
            sources
                .selected("music", "BGM30")
                .unwrap()
                .ends_with("title.ogg")
        );
    }

    #[test]
    fn availability_uses_local_first_without_reading_original_archives() {
        let root = fixture("availability");
        fs::write(root.0.join("assets/audio/voice-000.ogg"), b"local").unwrap();
        let sources = Sources::new(vec![root.0.clone()], Some(root.0.join("missing")), false);
        assert!(
            sources
                .contains(
                    "voice",
                    &["assets/audio/voice-000.ogg".into()],
                    false,
                    |_| unreachable!()
                )
                .unwrap()
        );
        assert!(sources.original.get().is_none());
        assert!(
            sources
                .contains(
                    "voice",
                    &["assets/audio/missing.ogg".into()],
                    true,
                    |_| unreachable!()
                )
                .is_err()
        );
    }

    #[test]
    fn generated_sounds_remain_independent_of_original_only_mode() {
        let root = fixture("generated");
        let sources = Sources::new(vec![root.0.clone()], Some(root.0.join("missing")), true);
        let paths = ["assets/audio/menu-hover.wav".into()];
        assert!(
            sources
                .contains("generated", &paths, true, |_| unreachable!())
                .unwrap()
        );
        assert_eq!(
            sources
                .load(
                    "generated",
                    "MENU_HOVER",
                    &paths,
                    Some(b"own sound"),
                    |_| unreachable!()
                )
                .unwrap()
                .as_ref(),
            b"own sound"
        );
        assert!(sources.original.get().is_none());
    }

    #[test]
    fn forced_mode_bypasses_local_and_embedded_files() {
        let root = fixture("force");
        fs::write(root.0.join("assets/audio/title.ogg"), b"local").unwrap();
        let sources = Sources::new(vec![root.0.clone()], Some(root.0.join("missing")), true);
        assert!(
            sources
                .load(
                    "music",
                    "BGM30",
                    &["assets/audio/title.ogg".into()],
                    Some(b"embedded"),
                    |_| Ok(vec![])
                )
                .is_err()
        );
        assert!(sources.original.get().is_some());
    }

    #[test]
    fn missing_local_file_uses_the_indexed_original_resource() {
        let root = fixture("original-fallback");
        let install = root.0.join("install/资料/音乐");
        fs::create_dir_all(&install).unwrap();
        let mut nwa = vec![0u8; 44];
        nwa[..2].copy_from_slice(&1u16.to_le_bytes());
        nwa[2..4].copy_from_slice(&16u16.to_le_bytes());
        nwa[4..8].copy_from_slice(&44100u32.to_le_bytes());
        nwa[8..12].copy_from_slice(&(-1i32).to_le_bytes());
        nwa[20..24].copy_from_slice(&2u32.to_le_bytes());
        nwa[28..32].copy_from_slice(&1u32.to_le_bytes());
        nwa.extend([1, 2]);
        fs::write(install.join("bgm30.NWA"), &nwa).unwrap();
        fs::write(install.join("S00.nwa"), &nwa).unwrap();
        fs::write(install.join("z0414.ovk"), 0u32.to_le_bytes()).unwrap();
        let sources = Sources::new(vec![root.0.clone()], Some(root.0.join("install")), false);
        let bytes = sources
            .load(
                "music",
                "BGM30",
                &["assets/audio/title.ogg".into()],
                Some(b"embedded"),
                |p| p.music("BGM30"),
            )
            .unwrap();
        assert!(bytes.starts_with(b"RIFF"));
        assert!(
            sources
                .selected("music", "BGM30")
                .unwrap()
                .ends_with("bgm30.NWA")
        );
    }

    #[test]
    fn embedded_originals_are_rejected_and_unsafe_or_unreadable_paths_fail() {
        let root = fixture("legacy");
        let sources = Sources::new(vec![root.0.clone()], None, false);
        assert!(
            sources
                .load(
                    "voice",
                    "000",
                    &["assets/audio/missing.ogg".into()],
                    Some(b"legacy"),
                    |_| unreachable!()
                )
                .is_err()
        );
        assert!(
            sources
                .load(
                    "voice",
                    "000",
                    &["../outside.ogg".into()],
                    Some(b"legacy"),
                    |_| unreachable!()
                )
                .is_err()
        );
        fs::create_dir(root.0.join("assets/audio/directory.ogg")).unwrap();
        assert!(
            sources
                .load(
                    "voice",
                    "000",
                    &["assets/audio/directory.ogg".into()],
                    Some(b"legacy"),
                    |_| unreachable!()
                )
                .is_err()
        );
    }
}
