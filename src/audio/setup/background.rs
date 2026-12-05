//! Optional copying starts after the first playable frame. The verified source stays live meanwhile.
use super::{
    INDEX_FILE, OriginalAudio, check_movie_path, import,
    index::{Index, Stamp},
    remember, remembered, sources,
};
use std::{
    io,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
};

pub(super) struct Plan {
    pub store: PathBuf,
    pub source: PathBuf,
    pub roots: Vec<PathBuf>,
    pub force: bool,
    pub files: Vec<import::Input>,
    pub index: Index,
}
#[cfg(target_os = "macos")]
fn request_current(config: &Path, source: &Path) -> bool {
    remembered(config).is_ok_and(|saved| saved.is_some_and(|saved| {
        saved.import_requested && saved.original_directory == source
    }))
}

impl Plan {
    pub(super) fn copy(self, cancel: &AtomicBool, config: &Path) -> io::Result<sources::Sources> {
        let stage = import::Staging::new(&self.store)?;
        import::copy_files(&stage, &self.files, cancel)?;
        let live = stage.destination();
        let staging = stage.path();
        let mut imported = Index {
            source: Some(live.clone()),
            local: self.index.local,
            ..Default::default()
        };
        for file in &self.files {
            import::interrupted(cancel)?;
            let target = staging.join(&file.name);
            if file.movie {
                check_movie_path(&target, cancel)?;
            }
            imported.original.insert(
                live.join(&file.name),
                (
                    Stamp::read(&target)?,
                    self.index.original[&file.path].1.clone(),
                ),
            );
        }
        imported.save(&staging.join(INDEX_FILE))?;
        #[cfg(target_os = "macos")]
        let provider = OriginalAudio::open_for_publish(&staging, &live, cancel)?;
        import::interrupted(cancel)?;
        // Another open game may already have selected a different source.
        // On macOS, do not replace an existing import when the request
        // record is missing or unreadable either.
        #[cfg(target_os = "macos")]
        if !request_current(config, &self.source) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "资源来源已更改"));
        }
        #[cfg(not(target_os = "macos"))]
        if let Ok(Some(saved)) = remembered(config)
            && (!saved.import_requested || saved.original_directory != self.source)
        {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "资源来源已更改"));
        }
        #[cfg(target_os = "macos")]
        stage.publish_checked(|| {
            import::interrupted(cancel)?;
            if !request_current(config, &self.source) {
                return Err(io::Error::new(io::ErrorKind::Interrupted, "资源来源已更改"));
            }
            import::interrupted(cancel)
        })?;
        #[cfg(not(target_os = "macos"))]
        stage.publish()?;
        #[cfg(not(target_os = "macos"))]
        let provider = OriginalAudio::open(&live)?;
        // macOS retains the import lock through this update; do not overwrite
        // a newer source selection observed after publication.
        #[cfg(target_os = "macos")]
        let should_remember = request_current(config, &self.source);
        #[cfg(not(target_os = "macos"))]
        let should_remember = true;
        if should_remember && let Err(error) = remember(config, &live, false) {
            eprintln!("后台资源导入完成，来源记录未能保存：{error}");
        }
        Ok(sources::Sources::verified(
            self.roots,
            Some(live),
            self.force,
            Some(provider),
        ))
    }
}

struct Worker {
    cancel: Arc<AtomicBool>,
    thread: Option<JoinHandle<io::Result<sources::Sources>>>,
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[derive(Default)]
pub struct BackgroundImport {
    plan: Option<Plan>,
    worker: Option<Worker>,
}
impl BackgroundImport {
    pub(super) fn new(plan: Option<Plan>) -> Self {
        Self { plan, worker: None }
    }
    /// Called only after rendering an interactive game frame. Never waits for an active copy.
    pub fn after_present(&mut self, config: &Path) -> Option<String> {
        if let Some(plan) = self.plan.take() {
            let config = config.to_owned();
            let cancel = Arc::new(AtomicBool::new(false));
            let cancellation = cancel.clone();
            let start = std::thread::Builder::new()
                .name("audio-import".into())
                .spawn(move || {
                    #[cfg(target_os = "linux")]
                    let _ = rustix::process::nice(10);
                    let source = plan.source.clone();
                    let result = plan.copy(&cancellation, &config);
                    if let Err(e) = &result
                        && !matches!(
                            e.kind(),
                            io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock
                        )
                        && let Ok(Some(saved)) = remembered(&config)
                        && saved.import_requested
                        && saved.original_directory == source
                    {
                        let _ = remember(&config, &source, false);
                    }
                    result
                });
            match start {
                Ok(thread) => {
                    self.worker = Some(Worker {
                        cancel,
                        thread: Some(thread),
                    })
                }
                Err(error) => return Some(failure_message(&error)),
            }
        }
        let worker = self.worker.as_mut()?;
        if !worker.thread.as_ref()?.is_finished() {
            return None;
        }
        let thread = worker.thread.take()?;
        self.worker = None;
        match thread
            .join()
            .unwrap_or_else(|_| Err(io::Error::other("后台导入线程意外结束")))
        {
            Ok(sources) => {
                sources::install(sources);
                None
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock
                ) =>
            {
                None
            }
            Err(e) => Some(failure_message(&e)),
        }
    }
}
fn failure_message(error: &io::Error) -> String {
    eprintln!("后台资源导入失败：{error}");
    if error.kind() == io::ErrorKind::StorageFull {
        "磁盘空间不足，游戏继续从原版目录读取资源。".into()
    } else {
        "游戏资源加速未完成，继续从原版目录读取资源。".into()
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn staged_import_replacement_requires_valid_provider_and_current_request() {
        let base = std::env::temp_dir().join(format!(
            "import-plan-fixture-{}", std::process::id()
        ));
        fs::create_dir(&base).unwrap();
        let store = base.join("store");
        let config = base.join("settings.json");
        let source = base.join("source");
        fs::create_dir(&source).unwrap();
        let source_file = source.join("tone.nwa");
        let make_plan = |name: &str, content: &[u8]| {
            fs::write(&source_file, content).unwrap();
            let stamp = Stamp::read(&source_file).unwrap();
            let mut index = Index::default();
            index.original.insert(source_file.clone(), (stamp.clone(), "fixture".into()));
            Plan {
                store: store.clone(),
                source: source.clone(),
                roots: vec![],
                force: false,
                files: vec![import::Input {
                    path: source_file.clone(),
                    name: name.into(),
                    stamp,
                    movie: false,
                }],
                index,
            }
        };
        let cancel = AtomicBool::new(false);
        remember(&config, &source, true).unwrap();
        let first = make_plan("tone.nwa", b"old fixture").copy(&cancel, &config).unwrap();
        let provider = first.original().unwrap().unwrap();
        assert_eq!(fs::read(provider.location("effect", "tone")).unwrap(), b"old fixture");

        remember(&config, &source, true).unwrap();
        // The stage is not a valid provider; the old live import stays intact.
        assert!(make_plan("unknown.bin", b"bad fixture").copy(&cancel, &config).is_err());
        assert_eq!(fs::read(store.join("current/tone.nwa")).unwrap(), b"old fixture");

        fs::remove_file(&config).unwrap();
        assert!(matches!(
            make_plan("tone.nwa", b"stale fixture").copy(&cancel, &config),
            Err(error) if error.kind() == io::ErrorKind::Interrupted
        ));
        assert_eq!(fs::read(store.join("current/tone.nwa")).unwrap(), b"old fixture");

        remember(&config, &source, true).unwrap();
        let second = make_plan("tone.nwa", b"new fixture").copy(&cancel, &config).unwrap();
        let provider = second.original().unwrap().unwrap();
        assert_eq!(fs::read(provider.location("effect", "tone")).unwrap(), b"new fixture");
        let saved = remembered(&config).unwrap().unwrap();
        assert!(!saved.import_requested);
        assert_eq!(saved.original_directory, store.join("current").canonicalize().unwrap());
        assert!(!store.join(".partial").exists());
        fs::remove_dir_all(base).unwrap();
    }
}
