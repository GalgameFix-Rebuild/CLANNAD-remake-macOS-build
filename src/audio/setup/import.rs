//! Only a completely verified directory may become the active import.
use super::index::Stamp;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Stdio,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

pub(super) const FOLDER: &str = "assets/audio/imported";
pub(super) const STAGING: &str = ".partial";

/// Legacy lookup is read-only on macOS. Never select it as an import destination.
pub(super) fn legacy_store() -> io::Result<PathBuf> {
    let exe = std::env::current_exe()?;
    let parent = exe
        .parent()
        .ok_or_else(|| io::Error::other("找不到 remake 安装目录"))?;
    // In a source checkout keep player data in the project, outside Cargo's build cache.
    let project = parent
        .parent()
        .filter(|p| p.ends_with("target"))
        .and_then(Path::parent)
        .filter(|p| p.join("assets/audio/provenance.json").is_file());
    Ok(project.unwrap_or(parent).join(FOLDER))
}

#[cfg(any(target_os = "macos", test))]
fn user_store(data_dir: &Path) -> PathBuf {
    data_dir.join(FOLDER)
}

/// Refuse a user-data path redirected into a bundle, including when only its
/// nearest existing ancestor can be canonicalized. No directory is created.
#[cfg(any(target_os = "macos", test))]
fn checked_user_store(data_dir: &Path) -> io::Result<PathBuf> {
    let store = user_store(data_dir);
    let mut ancestor = store.as_path();
    loop {
        match fs::symlink_metadata(ancestor) {
            Ok(_) => {
                let actual = ancestor.canonicalize()?;
                if actual.ancestors().any(|p| {
                    p.extension().and_then(|extension| extension.to_str())
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("app"))
                }) {
                    return Err(io::Error::other("用户资源目录不能指向应用包"));
                }
                return Ok(store);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                ancestor = ancestor.parent().ok_or(error)?;
            }
            Err(error) => return Err(error),
        }
    }
}

pub(super) fn store() -> io::Result<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        // Same Application Support directory as saves and resource settings.
        let dirs = directories::ProjectDirs::from("org", "springhill", "clannad-remake")
            .ok_or_else(|| io::Error::other("无法定位用户资源数据目录"))?;
        checked_user_store(dirs.data_local_dir())
    }
    #[cfg(not(target_os = "macos"))]
    legacy_store()
}

/// Select a previously imported copy without creating, moving, or modifying
/// files. A valid remembered legacy path remains readable until a new import.
pub(super) fn select_current(
    saved: Option<PathBuf>, primary: Option<&Path>, legacy: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(path) = primary.map(|p| p.join("current")).filter(|p| p.is_dir()) {
        return Some(path);
    }
    if saved.as_ref().is_none_or(|p| !p.is_dir())
        && let Some(path) = legacy.map(|p| p.join("current")).filter(|p| p.is_dir())
    {
        return Some(path);
    }
    saved
}

#[cfg(any(target_os = "macos", all(test, unix)))]
fn private_directory(path: &Path, recursive: bool) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new().recursive(recursive).mode(0o700).create(path)
}

fn lock(store: &Path) -> io::Result<File> {
    #[cfg(target_os = "macos")]
    {
        private_directory(store, true)?;
        if !fs::symlink_metadata(store)?.is_dir() {
            return Err(io::Error::other("资源导入路径不是普通目录"));
        }
    }
    #[cfg(not(target_os = "macos"))]
    fs::create_dir_all(store)?;
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options.open(store.join(".import.lock"))?;
    file.try_lock().map_err(|e| match e {
        std::fs::TryLockError::WouldBlock => {
            io::Error::new(io::ErrorKind::WouldBlock, "另一份游戏正在导入资源")
        }
        std::fs::TryLockError::Error(error) => error,
    })?;
    Ok(file)
}

fn discard_pending(store: &Path) -> io::Result<()> {
    match fs::remove_dir_all(store.join(STAGING)) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

pub(super) fn cleanup(store: &Path) {
    // Do not create anything on ordinary launches, or touch another live writer's work.
    if store.join(STAGING).exists()
        && let Ok(_lock) = lock(store)
        && let Err(e) = discard_pending(store)
    {
        eprintln!("未完成的资源导入暂未清理：{e}");
    }
}

pub(super) struct Staging {
    store: PathBuf,
    _lock: File,
}
impl Staging {
    pub(super) fn new(store: &Path) -> io::Result<Self> {
        let lock = lock(store)?;
        // Use the canonical store for the published index and rebound provider.
        #[cfg(target_os = "macos")]
        let canonical = store.canonicalize()?;
        #[cfg(target_os = "macos")]
        let store = canonical.as_path();
        discard_pending(store)?;
        #[cfg(target_os = "macos")]
        private_directory(&store.join(STAGING), false)?;
        #[cfg(not(target_os = "macos"))]
        fs::create_dir(store.join(STAGING))?;
        Ok(Self {
            store: store.to_owned(),
            _lock: lock,
        })
    }
    pub(super) fn path(&self) -> PathBuf {
        self.store.join(STAGING)
    }
    pub(super) fn destination(&self) -> PathBuf {
        self.store.join("current")
    }
    #[cfg(any(not(target_os = "macos"), test))]
    pub(super) fn publish(self) -> io::Result<()> {
        self.publish_checked(|| Ok(()))
    }

    // The caller can retain the writer lock through its source-record update.
    // Recheck cancellation/request validity after the potentially slow syncs,
    // immediately before the atomic publication commit point.
    pub(super) fn publish_checked(&self, check: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
        let src = self.path();
        let dst = self.destination();
        File::open(&src)?.sync_all()?;
        let parent = File::open(&self.store)?;
        parent.sync_all()?;
        check()?;
        #[cfg(target_os = "macos")]
        publish_macos(&parent, &dst)?;
        #[cfg(not(target_os = "macos"))]
        {
            if dst.try_exists()? {
                #[cfg(target_os = "linux")]
                rustix::fs::renameat_with(
                    rustix::fs::CWD,
                    &src,
                    rustix::fs::CWD,
                    &dst,
                    rustix::fs::RenameFlags::EXCHANGE,
                )?;
                #[cfg(not(target_os = "linux"))]
                return Err(io::Error::other("此平台尚未接入替换已导入资源"));
            } else {
                fs::rename(src, dst)?;
            }
        }
        // The rename is the commit point. A late sync error cannot undo that rename.
        if let Err(error) = parent.sync_all() {
            eprintln!("资源已启用，但系统未确认目录已写入磁盘：{error}");
        }
        Ok(())
    }
}
/// Darwin RENAME_SWAP is an atomic exchange: current never disappears, and a
/// failed swap leaves the prior generation intact. The private stage receives
/// the old directory only after a successful commit. No destructive fallback.
#[cfg(any(target_os = "macos", all(test, target_os = "linux")))]
fn publish_macos(parent: &File, dst: &Path) -> io::Result<()> {
    use rustix::fs::{RenameFlags, renameat_with};
    let flags = match fs::symlink_metadata(dst) {
        Ok(meta) if meta.is_dir() => RenameFlags::EXCHANGE,
        Ok(_) => return Err(io::Error::other("已有导入资源不是普通目录")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => RenameFlags::NOREPLACE,
        Err(error) => return Err(error),
    };
    renameat_with(parent, STAGING, parent, "current", flags)?;
    Ok(())
}

impl Drop for Staging {
    fn drop(&mut self) {
        if let Err(e) = discard_pending(&self.store) {
            eprintln!("待下次启动清理未完成的资源导入：{e}");
        }
    }
}

pub(super) fn interrupted(cancel: &AtomicBool) -> io::Result<()> {
    if cancel.load(Ordering::Relaxed) {
        Err(io::Error::new(io::ErrorKind::Interrupted, "导入已取消"))
    } else {
        Ok(())
    }
}

pub(super) struct Input {
    pub path: PathBuf,
    pub name: String,
    pub stamp: Stamp,
    pub movie: bool,
}

pub(super) fn copy_files(stage: &Staging, files: &[Input], cancel: &AtomicBool) -> io::Result<()> {
    let folder = stage.path();
    if let Some(movie) = files.iter().find(|f| f.movie) {
        interrupted(cancel)?;
        let out = folder.join(&movie.name);
        let mut child = crate::audio::original::ffmpeg(
            &movie.path,
            cancel,
            crate::audio::original::FfmpegPurpose::Import,
        )?
            .args(["-nostdin", "-v", "error", "-i"])
            .arg(&movie.path)
            .args([
                "-map",
                "0:a:0",
                "-vn",
                "-c:a",
                "copy",
                "-map_metadata",
                "-1",
                "-f",
                "asf",
                "pipe:1",
            ])
            .stdin(Stdio::null())
            .stdout(File::create_new(&out)?)
            .stderr(Stdio::null())
            .spawn()?;
        let start = Instant::now();
        loop {
            if cancel.load(Ordering::Relaxed) || start.elapsed() > Duration::from_secs(90) {
                let _ = child.kill();
                let _ = child.wait();
                interrupted(cancel)?;
                return Err(io::Error::new(io::ErrorKind::TimedOut, "导入片头音轨超时"));
            }
            if let Some(status) = child.try_wait()? {
                if !status.success() {
                    return Err(io::Error::other(
                        "片头音轨导入失败，请检查磁盘剩余空间和片头音轨读取工具",
                    ));
                }
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        movie.stamp.ensure_same(&movie.path)?;
        let file = File::open(out)?;
        file.sync_all()?;
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        let remaining: u64 = files
            .iter()
            .filter(|f| !f.movie)
            .map(|f| f.stamp.bytes)
            .sum();
        let space = rustix::fs::statvfs(&folder)?;
        if space.f_bavail.saturating_mul(space.f_frsize) < remaining {
            #[cfg(target_os = "macos")]
            let location = "用户数据";
            #[cfg(target_os = "linux")]
            let location = "remake";
            return Err(io::Error::new(
                io::ErrorKind::StorageFull,
                format!(
                    "{location} 所在磁盘空间不足，还需要 {} MiB。",
                    remaining.div_ceil(1 << 20)
                ),
            ));
        }
    }
    let mut buffer = vec![0u8; 256 * 1024];
    for input in files.iter().filter(|f| !f.movie) {
        interrupted(cancel)?;
        let mut src = File::open(&input.path)?;
        let dest = folder.join(&input.name);
        let mut output = File::create_new(&dest)?;
        let mut hash = Sha256::new();
        let mut copied = 0;
        loop {
            interrupted(cancel)?;
            let started = Instant::now();
            let count = src.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            output.write_all(&buffer[..count])?;
            hash.update(&buffer[..count]);
            pace_io(started, count);
            copied += count as u64;
            if copied > input.stamp.bytes {
                return Err(io::Error::other("导入期间原版资源有变动"));
            }
        }
        if copied != input.stamp.bytes {
            return Err(io::Error::other("未完整读取原版资源"));
        }
        input.stamp.ensure_same(&input.path)?;
        output.sync_all()?;
        drop(output);
        let mut check = File::open(dest)?;
        let mut received = Sha256::new();
        loop {
            interrupted(cancel)?;
            let started = Instant::now();
            let count = check.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            received.update(&buffer[..count]);
            pace_io(started, count);
        }
        if received.finalize() != hash.finalize() {
            return Err(io::Error::other("导入文件校验失败，请重试"));
        }
    }
    interrupted(cancel)
}

fn pace_io(started: Instant, bytes: usize) {
    // Cap each sequential pass at 64 MiB/s. Each sleep is at most four milliseconds.
    let budget = Duration::from_secs_f64(bytes as f64 / (64. * 1024. * 1024.));
    if let Some(left) = budget.checked_sub(started.elapsed()) {
        std::thread::sleep(left);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_store_and_legacy_selection_do_not_write_to_application() {
        let root = std::env::temp_dir().join(format!(
            "import-user-store-test-{}", std::process::id()
        ));
        let app = root.join("Preview.app/Contents/MacOS");
        let legacy = app.join(FOLDER);
        let user_data = root.join("Library/Application Support/org.example");
        fs::create_dir(&root).unwrap();
        let store = checked_user_store(&user_data).unwrap();
        assert_eq!(store, user_data.join(FOLDER));
        assert!(!store.starts_with(&app));
        fs::create_dir_all(legacy.join("current")).unwrap();
        fs::write(legacy.join("current/marker"), b"legacy fixture").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::{PermissionsExt, symlink};
            fs::set_permissions(&app, fs::Permissions::from_mode(0o555)).unwrap();
            let redirect = root.join("redirect");
            symlink(&app, &redirect).unwrap();
            assert!(checked_user_store(&redirect).is_err());
        }
        assert_eq!(
            select_current(None, Some(&store), Some(&legacy)),
            Some(legacy.join("current"))
        );
        assert!(!store.exists());
        assert_eq!(
            select_current(Some(legacy.join("current")), Some(&store), Some(&legacy)),
            Some(legacy.join("current"))
        );
        fs::create_dir_all(store.join("current")).unwrap();
        assert_eq!(
            select_current(None, Some(&store), Some(&legacy)),
            Some(store.join("current"))
        );
        assert_eq!(fs::read(legacy.join("current/marker")).unwrap(), b"legacy fixture");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&app).unwrap().permissions().mode() & 0o777, 0o555);
            fs::set_permissions(&app, fs::Permissions::from_mode(0o755)).unwrap();
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[test]
    fn atomic_publish_and_staged_provider_preserve_old_import_on_failure() {
        use crate::audio::original::OriginalAudio;
        use std::os::unix::fs::PermissionsExt;

        let store = std::env::temp_dir().join(format!(
            "import-native-swap-test-{}", std::process::id()
        ));
        private_directory(&store, false).unwrap();
        assert_eq!(fs::metadata(&store).unwrap().permissions().mode() & 0o777, 0o700);
        let stage = store.join(STAGING);
        let live = store.join("current");
        let parent = File::open(&store).unwrap();
        private_directory(&stage, false).unwrap();
        fs::write(stage.join("tone.nwa"), b"old fixture").unwrap();
        publish_macos(&parent, &live).unwrap();
        assert!(!stage.exists());
        let old_reader = File::open(live.join("tone.nwa")).unwrap();

        // A failed stage scan never reaches publication.
        private_directory(&stage, false).unwrap();
        let cancel = AtomicBool::new(false);
        assert!(OriginalAudio::open_for_publish(&stage, &live, &cancel).is_err());
        assert_eq!(fs::read(live.join("tone.nwa")).unwrap(), b"old fixture");
        fs::remove_dir(&stage).unwrap();

        // Missing stage makes the native rename fail; current stays untouched.
        assert!(publish_macos(&parent, &live).is_err());
        assert_eq!(fs::read(live.join("tone.nwa")).unwrap(), b"old fixture");

        private_directory(&stage, false).unwrap();
        fs::write(stage.join("tone.nwa"), b"new fixture").unwrap();
        let provider = OriginalAudio::open_for_publish(&stage, &live, &cancel).unwrap();
        assert_eq!(provider.location("effect", "tone"), live.canonicalize().unwrap().join("tone.nwa").display().to_string());
        assert_eq!(fs::read(live.join("tone.nwa")).unwrap(), b"old fixture");
        publish_macos(&parent, &live).unwrap();
        assert_eq!(fs::read(live.join("tone.nwa")).unwrap(), b"new fixture");
        assert_eq!(fs::read(stage.join("tone.nwa")).unwrap(), b"old fixture");
        fs::remove_dir_all(&stage).unwrap();
        // Existing open file handles remain valid; new path opens see the new
        // complete generation. Long-lived path maps are not generation-pinned.
        let mut old = Vec::new();
        (&old_reader).read_to_end(&mut old).unwrap();
        assert_eq!(old, b"old fixture");
        assert_eq!(fs::read(provider.location("effect", "tone")).unwrap(), b"new fixture");

        // A non-directory (including a redirected symlink) is never replaced.
        fs::remove_dir_all(&live).unwrap();
        fs::write(&live, b"unexpected file fixture").unwrap();
        private_directory(&stage, false).unwrap();
        assert!(publish_macos(&parent, &live).is_err());
        assert_eq!(fs::read(&live).unwrap(), b"unexpected file fixture");
        fs::remove_dir_all(store).unwrap();
    }

    #[test]
    fn failed_final_check_keeps_previous_import_and_lock() {
        let store = std::env::temp_dir().join(format!("import-final-check-{}", std::process::id()));
        let old = Staging::new(&store).unwrap();
        fs::write(old.path().join("track"), b"old fixture").unwrap();
        old.publish().unwrap();
        let stage = Staging::new(&store).unwrap();
        fs::write(stage.path().join("track"), b"new fixture").unwrap();
        let result = stage.publish_checked(|| Err(io::ErrorKind::Interrupted.into()));
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Interrupted);
        assert_eq!(fs::read(store.join("current/track")).unwrap(), b"old fixture");
        assert!(Staging::new(&store).is_err(), "writer lock must remain held");
        drop(stage);
        assert!(!store.join(STAGING).exists());
        fs::remove_dir_all(store).unwrap();
    }

    #[test]
    fn cancellation_or_crash_preserves_the_published_copy() {
        let store =
            std::env::temp_dir().join(format!("clannad-import-transaction-{}", std::process::id()));
        let first = Staging::new(&store).unwrap();
        fs::write(first.path().join("track"), b"old").unwrap();
        first.publish().unwrap();
        let cancel = AtomicBool::new(false);
        let source = store.join("source.nwa");
        fs::write(&source, vec![17; 4 * 1024 * 1024]).unwrap();
        let files = [Input {
            stamp: Stamp::read(&source).unwrap(),
            path: source,
            name: "track".into(),
            movie: false,
        }];
        let writer = Staging::new(&store).unwrap();
        assert!(Staging::new(&store).is_err());
        cleanup(&store);
        assert!(writer.path().is_dir());
        let error = std::thread::scope(|scope| {
            let output = writer.path().join("track");
            let copying = scope.spawn(|| copy_files(&writer, &files, &cancel));
            while !copying.is_finished() && !output.metadata().is_ok_and(|m| m.len() > 0) {
                std::thread::yield_now();
            }
            cancel.store(true, Ordering::Relaxed);
            copying.join().unwrap().unwrap_err()
        });
        assert_eq!(error.kind(), io::ErrorKind::Interrupted);
        drop(writer);
        assert!(!store.join(STAGING).exists());
        assert_eq!(fs::read(store.join("current/track")).unwrap(), b"old");
        fs::create_dir(store.join(STAGING)).unwrap();
        fs::write(store.join(".partial/track"), b"interrupted").unwrap();
        cleanup(&store);
        assert!(!store.join(STAGING).exists());
        let retry = Staging::new(&store).unwrap();
        fs::write(retry.path().join("track"), b"new").unwrap();
        retry.publish().unwrap();
        assert_eq!(fs::read(store.join("current/track")).unwrap(), b"new");
        assert!(!store.join(STAGING).exists());
        fs::remove_dir_all(store).unwrap();
    }
}
