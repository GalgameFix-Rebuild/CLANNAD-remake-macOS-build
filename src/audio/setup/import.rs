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

pub(super) fn store() -> io::Result<PathBuf> {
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

fn lock(store: &Path) -> io::Result<File> {
    fs::create_dir_all(store)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(store.join(".import.lock"))?;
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
        discard_pending(store)?;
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
    pub(super) fn publish(self) -> io::Result<()> {
        let src = self.path();
        let dst = self.destination();
        File::open(&src)?.sync_all()?;
        let parent = File::open(&self.store)?;
        parent.sync_all()?;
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
        // The rename is the commit point. A late sync error cannot undo that rename.
        if let Err(error) = parent.sync_all() {
            eprintln!("资源已启用，但系统未确认目录已写入磁盘：{error}");
        }
        Ok(())
    }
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
    let remaining: u64 = files
        .iter()
        .filter(|f| !f.movie)
        .map(|f| f.stamp.bytes)
        .sum();
    #[cfg(target_os = "linux")]
    {
        let space = rustix::fs::statvfs(&folder)?;
        if space.f_bavail.saturating_mul(space.f_frsize) < remaining {
            return Err(io::Error::new(
                io::ErrorKind::StorageFull,
                format!(
                    "remake 所在磁盘空间不足，还需要 {} MiB。",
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
