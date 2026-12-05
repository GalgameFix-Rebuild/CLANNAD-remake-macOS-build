use crate::story::Snapshot;
use anyhow::{Context, Result, bail, ensure};
use std::fs;
use std::path::{Path, PathBuf};

mod atomic;
pub use atomic::write_atomic;

/// Full stage snapshots and rollback history span both completed days.
pub const MAX_SAVE_BYTES: u64 = 16 * 1024 * 1024;

pub fn save_directory() -> Result<PathBuf> {
    let dirs = directories::ProjectDirs::from("org", "springhill", "clannad-remake")
        .context("无法定位用户存档目录")?;
    Ok(dirs.data_local_dir().join("saves"))
}

pub fn write_snapshot(path: &Path, snapshot: &Snapshot) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(snapshot)?;
    ensure!(bytes.len() as u64 <= MAX_SAVE_BYTES, "存档内容超出容量上限");
    write_atomic(path, &bytes).context("无法完成存档写入")
}

pub fn read_snapshot(path: &Path) -> Result<Snapshot> {
    let meta = fs::metadata(path).context("这里还没有存档")?;
    if meta.len() > MAX_SAVE_BYTES {
        bail!("存档文件大小异常");
    }
    serde_json::from_slice(&fs::read(path)?).context("存档损坏，无法读取")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::Engine;
    #[test]
    fn atomic_write_can_replace_an_existing_save_and_round_trip() {
        let directory = std::env::temp_dir().join(format!(
            "springhill-test-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let path = directory.join("slot.json");
        let mut engine = Engine::parse(include_str!("../assets/story/opening.json")).unwrap();
        write_snapshot(&path, &engine.snapshot()).unwrap();
        engine.advance();
        write_snapshot(&path, &engine.snapshot()).unwrap();
        assert_eq!(read_snapshot(&path).unwrap(), engine.snapshot());
        fs::write(&path, "broken JSON").unwrap();
        assert!(read_snapshot(&path).is_err());
        fs::remove_dir_all(directory).unwrap();
    }
}
