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
        import::interrupted(cancel)?;
        // Another open game may already have selected a different source.
        if let Ok(Some(saved)) = remembered(config)
            && (!saved.import_requested || saved.original_directory != self.source)
        {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "资源来源已更改"));
        }
        stage.publish()?;
        let provider = OriginalAudio::open(&live)?;
        if let Err(error) = remember(config, &live, false) {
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
