//! Small, disposable validation records. The actual audio files must still exist.
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io,
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Stamp {
    pub bytes: u64,
    modified: SystemTime,
}
impl Stamp {
    pub fn read(path: &Path) -> io::Result<Self> {
        let m = fs::metadata(path)?;
        if !m.is_file() {
            return Err(io::Error::other("资源不是普通文件"));
        }
        Ok(Self {
            bytes: m.len(),
            modified: m.modified()?,
        })
    }
    pub fn ensure_same(&self, path: &Path) -> io::Result<()> {
        if *self == Self::read(path)? {
            Ok(())
        } else {
            Err(io::Error::other("核验期间资源有变动，请重试"))
        }
    }
}
#[derive(Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Index {
    pub source: Option<PathBuf>,
    pub local: BTreeMap<PathBuf, Stamp>,
    pub original: BTreeMap<PathBuf, (Stamp, String)>,
}
impl Index {
    pub fn load(path: &Path) -> Self {
        File::open(path)
            .ok()
            .filter(|f| f.metadata().is_ok_and(|m| m.len() < 32 * 1024 * 1024))
            .and_then(|f| serde_json::from_reader(io::BufReader::new(f)).ok())
            .unwrap_or_default()
    }
    pub fn save(&self, path: &Path) -> io::Result<()> {
        write_atomic(path, self)
    }
}
pub(super) fn write_atomic(path: &Path, value: &impl Serialize) -> io::Result<()> {
    use std::{
        io::Write,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let (tmp, file) = loop {
        let tmp = path.with_extension(format!(
            "{}.{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match OpenOptions::new().create_new(true).write(true).open(&tmp) {
            Ok(file) => break (tmp, file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    let result = (|| {
        let mut output = io::BufWriter::new(file);
        serde_json::to_writer(&mut output, value)?;
        output.flush()?;
        output.get_ref().sync_all()?;
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
