//! The source record is atomically replaced. On macOS all writers share a
//! separate short-lived lock so compare-and-update is one transaction.
use super::index;
use std::path::{Path, PathBuf};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Saved {
    version: u32,
    pub original_directory: PathBuf,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub import_requested: bool,
}
pub fn remembered(path: &Path) -> Result<Option<Saved>, String> {
    let saved: Option<Saved> = crate::settings::read_json(path).map_err(|e| e.to_string())?;
    Ok(saved.filter(|s| s.version == 1))
}
fn write_record(path: &Path, root: &Path, import_requested: bool) -> Result<(), String> {
    index::write_atomic(
        path,
        &Saved {
            version: 1,
            original_directory: root.to_owned(),
            import_requested,
        },
    )
    .map_err(|e| e.to_string())
}

pub fn remember(path: &Path, root: &Path, import_requested: bool) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        RecordLock::acquire(path).map_err(|e| e.to_string())?.remember(root, import_requested)
    }
    #[cfg(not(target_os = "macos"))]
    write_record(path, root, import_requested)
}

#[cfg(any(target_os = "macos", test))]
pub(super) struct RecordLock {
    path: PathBuf,
    _file: std::fs::File,
}

#[cfg(any(target_os = "macos", test))]
impl RecordLock {
    /// The import store lock (when needed) is acquired first and held during
    /// copying. This record lock is acquired only for the final commit/update;
    /// user selection writers never acquire the store lock while holding it.
    /// Bound contention so a slow competing process cannot freeze the UI.
    pub(super) fn acquire(path: &Path) -> std::io::Result<Self> {
        Self::acquire_with_timeout(path, std::time::Duration::from_secs(1))
    }

    fn acquire_with_timeout(path: &Path, timeout: std::time::Duration) -> std::io::Result<Self> {
        use std::{fs, io, time::{Duration, Instant}};
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        // Leave the lock file in place; unlinking it would allow competing
        // processes to lock different inodes with the same name.
        let lock_path = path.with_extension("lock");
        match fs::symlink_metadata(&lock_path) {
            Ok(meta) if !meta.is_file() => return Err(io::Error::other("资源来源锁不是普通文件")),
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        let mut options = fs::OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let file = options.open(lock_path)?;
        if !file.metadata()?.is_file() {
            return Err(io::Error::other("资源来源锁不是普通文件"));
        }
        let started = Instant::now();
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Self { path: path.to_owned(), _file: file }),
                Err(fs::TryLockError::Error(error)) => return Err(error),
                Err(fs::TryLockError::WouldBlock) => {
                    let remaining = timeout.saturating_sub(started.elapsed());
                    if remaining.is_zero() {
                        return Err(io::Error::new(io::ErrorKind::WouldBlock,
                            "另一份游戏正在保存资源来源，请稍后重试"));
                    }
                    std::thread::sleep(Duration::from_millis(10).min(remaining));
                }
            }
        }
    }

    pub(super) fn request_current(&self, source: &Path) -> bool {
        remembered(&self.path).is_ok_and(|saved| saved.is_some_and(|saved| {
            saved.import_requested && saved.original_directory == source
        }))
    }

    pub(super) fn remember(&self, root: &Path, import_requested: bool) -> Result<(), String> {
        write_record(&self.path, root, import_requested)
    }
}

/// A failed background import may clear its own pending request, but never a
/// newer user's selection. Called only after the store writer has been dropped.
#[cfg(any(target_os = "macos", test))]
pub(super) fn clear_import_if_current(path: &Path, source: &Path) -> Result<bool, String> {
    let record = RecordLock::acquire(path).map_err(|e| e.to_string())?;
    if !record.request_current(source) {
        return Ok(false);
    }
    record.remember(source, false)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io, sync::mpsc, time::Duration};

    #[test]
    fn record_writers_serialize_and_stale_import_cannot_clear_new_request() {
        let base = std::env::temp_dir().join(format!(
            "audio-record-lock-test-{}", std::process::id()
        ));
        fs::create_dir(&base).unwrap();
        let config = base.join("sources.json");
        let old = base.join("old source");
        let new = base.join("new source");
        let live = base.join("live");

        let first = RecordLock::acquire(&config).unwrap();
        first.remember(&old, true).unwrap();
        let (attempted, observed) = mpsc::channel();
        let (committed, finished) = mpsc::channel();
        std::thread::scope(|scope| {
            let config = &config;
            let new = &new;
            scope.spawn(move || {
                // Deterministically prove exclusion before waiting for the
                // newer writer's normal lock acquisition.
                let denied = RecordLock::acquire_with_timeout(config, Duration::ZERO);
                attempted.send(matches!(denied, Err(e) if e.kind() == io::ErrorKind::WouldBlock)).unwrap();
                finished.recv().unwrap();
                #[cfg(target_os = "macos")]
                remember(config, new, true).unwrap();
                #[cfg(not(target_os = "macos"))]
                RecordLock::acquire(config).unwrap().remember(new, true).unwrap();
            });
            let excluded = observed.recv().unwrap();
            let current = first.request_current(&old);
            let update = first.remember(&live, false);
            drop(first);
            // Release the second writer before asserting any failures.
            committed.send(()).unwrap();
            assert!(excluded);
            assert!(current);
            update.unwrap();
        });
        let saved = remembered(&config).unwrap().unwrap();
        assert_eq!(saved.original_directory, new);
        assert!(saved.import_requested);
        assert!(!clear_import_if_current(&config, &old).unwrap());
        assert!(remembered(&config).unwrap().unwrap().import_requested);
        assert!(clear_import_if_current(&config, &new).unwrap());
        let saved = remembered(&config).unwrap().unwrap();
        assert_eq!(saved.original_directory, new);
        assert!(!saved.import_requested);
        fs::remove_dir_all(base).unwrap();
    }
}
