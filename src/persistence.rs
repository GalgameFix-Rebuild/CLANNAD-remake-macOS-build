use crate::story::Snapshot;
use anyhow::{Context, Result, bail, ensure};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Full stage snapshots and rollback history span both completed days.
pub const MAX_SAVE_BYTES: u64 = 16 * 1024 * 1024;

pub fn save_directory() -> Result<PathBuf> {
    let dirs = directories::ProjectDirs::from("org", "springhill", "clannad-remake")
        .context("无法定位用户存档目录")?;
    Ok(dirs.data_local_dir().join("saves"))
}

pub fn write_snapshot(path: &Path, snapshot: &Snapshot) -> Result<()> {
    let parent = path.parent().context("存档路径无效")?;
    fs::create_dir_all(parent)?;
    let temporary = path.with_extension("tmp");
    let bytes = serde_json::to_vec_pretty(snapshot)?;
    ensure!(bytes.len() as u64 <= MAX_SAVE_BYTES, "存档内容超出容量上限");
    let mut file = File::create(&temporary).context("无法创建存档")?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&temporary, path).context("无法完成存档写入")?;
    Ok(())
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
