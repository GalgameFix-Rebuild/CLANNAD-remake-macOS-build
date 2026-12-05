//! Atomic replacement of a save/settings file in a user-owned directory.
//! Concurrent writers use distinct, exclusively created temporary siblings.
//! This is last-successful-writer-wins, not a merge or a read/modify/write lock.
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

struct Temporary {
    path: PathBuf,
    file: Option<File>,
    committed: bool,
}

impl Temporary {
    fn create(destination: &Path) -> io::Result<Self> {
        let parent = destination.parent().ok_or_else(invalid_path)?;
        let name = destination.file_name().ok_or_else(invalid_path)?;
        fs::create_dir_all(parent)?;
        loop {
            // Include the process ID and a process-local sequence; create_new
            // is the final collision check (including files from an old run).
            let basename = format!(
                ".clannad-write-{}-{}.tmp",
                std::process::id(),
                NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
            );
            if name == std::ffi::OsStr::new(&basename) {
                continue;
            }
            let path = parent.join(basename);
            match OpenOptions::new().create_new(true).write(true).open(&path) {
                Ok(file) => {
                    return Ok(Self {
                        path,
                        file: Some(file),
                        committed: false,
                    });
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
    }

    fn commit(mut self, destination: &Path) -> io::Result<()> {
        // Close the synced file before renaming (also needed for portable
        // Windows replacement semantics).
        drop(self.file.take());
        fs::rename(&self.path, destination)?;
        self.committed = true;
        Ok(())
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        // Close before removing on all paths, including a failed write or
        // rename. Never delete another writer's temp or the destination.
        drop(self.file.take());
        if !self.committed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn invalid_path() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "invalid atomic write destination")
}

fn write_with(destination: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let mut temporary = Temporary::create(destination)?;
    let file = temporary.file.as_mut().expect("temporary file is open");
    write(file)?;
    // Sync content and file metadata before replacing the destination. As
    // before, this does not promise power-loss durability of the directory
    // entry itself on every filesystem.
    file.sync_all()?;
    temporary.commit(destination)
}

/// Write a complete byte buffer to an exclusive sibling file, sync it, then
/// atomically replace the destination. On failure, preserve the old file and
/// remove only this writer's temporary file.
pub fn write_atomic(destination: &Path, bytes: &[u8]) -> io::Result<()> {
    write_with(destination, |file| file.write_all(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        process::{Child, Command},
        time::{Duration, Instant, SystemTime, UNIX_EPOCH},
    };

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let path = std::env::temp_dir().join(format!(
                "generic-atomic-write-{}-{nonce}-{}",
                std::process::id(),
                NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn entries(&self) -> Vec<std::ffi::OsString> {
            let mut names: Vec<_> = fs::read_dir(&self.0)
                .unwrap()
                .map(|entry| entry.unwrap().file_name())
                .collect();
            names.sort();
            names
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn replaces_complete_file_and_leaves_unrelated_temp_alone() {
        let fixture = Fixture::new();
        let path = fixture.0.join("record.json");
        let unrelated = fixture.0.join("record.tmp");
        fs::write(&unrelated, b"unrelated previous file").unwrap();
        write_atomic(&path, b"first").unwrap();
        write_atomic(&path, b"next complete value").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"next complete value");
        assert_eq!(fs::read(&unrelated).unwrap(), b"unrelated previous file");
        assert_eq!(fixture.entries(), ["record.json", "record.tmp"].map(std::ffi::OsString::from));
    }

    #[test]
    fn overlapping_temps_are_distinct_and_cleanup_isolated() {
        let fixture = Fixture::new();
        let path = fixture.0.join("record.json");
        let first = Temporary::create(&path).unwrap();
        let first_path = first.path.clone();
        let second = Temporary::create(&path).unwrap();
        assert_ne!(first_path, second.path);
        assert!(first_path.is_file() && second.path.is_file());
        drop(second);
        assert!(first_path.is_file());
        drop(first);
        assert!(fixture.entries().is_empty());
    }

    #[test]
    fn failed_write_or_replacement_preserves_destination_and_cleans_own_temp() {
        let fixture = Fixture::new();
        let path = fixture.0.join("record.json");
        fs::write(&path, b"previous complete value").unwrap();
        let failure = write_with(&path, |file| {
            file.write_all(b"partial")?;
            Err(io::Error::other("synthetic interrupted write"))
        });
        assert!(failure.is_err());
        assert_eq!(fs::read(&path).unwrap(), b"previous complete value");
        assert_eq!(fixture.entries(), [std::ffi::OsString::from("record.json")]);

        let directory = fixture.0.join("directory");
        fs::create_dir(&directory).unwrap();
        fs::write(directory.join("keep"), b"existing directory").unwrap();
        assert!(write_atomic(&directory, b"cannot replace a directory").is_err());
        assert_eq!(fs::read(directory.join("keep")).unwrap(), b"existing directory");
        assert_eq!(fixture.entries(), ["directory", "record.json"].map(std::ffi::OsString::from));
    }

    const CHILD_ROOT: &str = "CLANNAD_ATOMIC_WRITE_TEST_CHILD_ROOT";
    const CHILD_BYTE: &str = "CLANNAD_ATOMIC_WRITE_TEST_CHILD_BYTE";
    const PAYLOAD: usize = 64 * 1024;

    #[test]
    fn subprocess_writer() {
        // The ordinary test suite executes this harmlessly without child
        // environment; the parent test invokes it in two separate processes.
        let Some(root) = std::env::var_os(CHILD_ROOT).map(PathBuf::from) else {
            return;
        };
        let byte: u8 = std::env::var(CHILD_BYTE).unwrap().parse().unwrap();
        fs::write(root.join(format!("ready-{byte}")), []).unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        while !root.join("start").exists() {
            assert!(Instant::now() < deadline, "writer start timeout");
            std::thread::sleep(Duration::from_millis(1));
        }
        let bytes = vec![byte; PAYLOAD];
        for _ in 0..16 {
            write_atomic(&root.join("record.json"), &bytes).unwrap();
        }
    }

    struct Writers(Vec<Child>);
    impl Drop for Writers {
        fn drop(&mut self) {
            for child in &mut self.0 {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    #[test]
    fn concurrent_processes_publish_only_complete_values() {
        let fixture = Fixture::new();
        let path = fixture.0.join("record.json");
        fs::write(&path, vec![0; PAYLOAD]).unwrap();
        // libtest addresses a test by module path without the crate name.
        let test = format!(
            "{}::subprocess_writer",
            module_path!().split_once("::").unwrap().1
        );
        let mut writers = Writers(Vec::new());
        for byte in [1u8, 2] {
            writers.0.push(
                Command::new(std::env::current_exe().unwrap())
                    .args(["--exact", &test, "--nocapture"])
                    .env(CHILD_ROOT, &fixture.0)
                    .env(CHILD_BYTE, byte.to_string())
                    .spawn()
                    .unwrap(),
            );
        }
        let deadline = Instant::now() + Duration::from_secs(30);
        while !(fixture.0.join("ready-1").exists() && fixture.0.join("ready-2").exists()) {
            assert!(Instant::now() < deadline, "writers not ready");
            std::thread::sleep(Duration::from_millis(1));
        }
        fs::write(fixture.0.join("start"), []).unwrap();
        let mut done = [false; 2];
        loop {
            let bytes = fs::read(&path).unwrap();
            assert_eq!(bytes.len(), PAYLOAD);
            assert!(bytes[0] <= 2 && bytes.iter().all(|&b| b == bytes[0]));
            for (child, finished) in writers.0.iter_mut().zip(&mut done) {
                if !*finished && let Some(status) = child.try_wait().unwrap() {
                    assert!(status.success(), "writer failed: {status}");
                    *finished = true;
                }
            }
            if done.iter().all(|finished| *finished) {
                break;
            }
            assert!(Instant::now() < deadline, "concurrent write timeout");
            std::thread::sleep(Duration::from_millis(1));
        }
        let bytes = fs::read(&path).unwrap();
        assert!(matches!(bytes.first(), Some(1 | 2)));
        assert!(bytes.iter().all(|&b| b == bytes[0]));
        assert_eq!(
            fixture.entries(),
            ["ready-1", "ready-2", "record.json", "start"].map(std::ffi::OsString::from)
        );
    }
}
