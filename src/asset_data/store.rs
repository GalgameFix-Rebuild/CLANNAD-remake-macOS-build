//! Resource descriptors and bounded, owned reads. No mapping, unsafe code, or cache.
//! Assumes a trusted, user-selected resource root without hostile concurrent writers.
//! Portable std path checks/open are not an adversarial filesystem sandbox.
#![forbid(unsafe_code)]

use std::{
    collections::HashSet,
    fs::{self, File, Metadata},
    io::{self, Read},
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Descriptor {
    relative: String,
    length: u64,
}

impl Descriptor {
    /// Portable relative path: slash-separated, non-empty, no '.', '..', drive
    /// prefix, backslash, or control characters. The exact byte length is metadata.
    pub fn new(relative: impl Into<String>, length: u64) -> Result<Self, Error> {
        let relative = relative.into();
        if relative.contains(['\\', ':'])
            || relative.chars().any(char::is_control)
            || relative.split('/').any(|part| matches!(part, "" | "." | ".."))
        {
            return Err(Error::InvalidPath(relative));
        }
        Ok(Self { relative, length })
    }

    pub fn relative(&self) -> &str {
        &self.relative
    }

    pub fn length(&self) -> u64 {
        self.length
    }
}

#[derive(Debug)]
pub enum Error {
    InvalidPath(String),
    InvalidLimit(u64),
    OutsideRoot(PathBuf),
    Symlink(PathBuf),
    NotDirectory(PathBuf),
    NotRegular(PathBuf),
    TooLarge { path: PathBuf, length: u64, max: u64 },
    Length { path: PathBuf, expected: u64, actual: u64 },
    Changed(PathBuf),
    Allocation { path: PathBuf, length: u64 },
    Io { path: PathBuf, source: io::Error },
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPath(p) => write!(f, "invalid relative resource path: {p:?}"),
            Self::InvalidLimit(n) => write!(f, "invalid per-read byte limit: {n}"),
            Self::OutsideRoot(p) => write!(f, "resource escapes selected root: {}", p.display()),
            Self::Symlink(p) => write!(f, "symlink below resource root is not allowed: {}", p.display()),
            Self::NotDirectory(p) => write!(f, "not a resource directory: {}", p.display()),
            Self::NotRegular(p) => write!(f, "not a regular resource file: {}", p.display()),
            Self::TooLarge { path, length, max } => write!(
                f, "resource {} has {length} bytes; limit is {max}", path.display()
            ),
            Self::Length { path, expected, actual } => write!(
                f, "resource {} has {actual} bytes; expected {expected}", path.display()
            ),
            Self::Changed(p) => write!(f, "resource changed during validation/read: {}", p.display()),
            Self::Allocation { path, length } => write!(
                f, "could not reserve {length} bytes for resource {}", path.display()
            ),
            Self::Io { path, source } => write!(f, "resource {}: {source}", path.display()),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

fn io_at<T>(path: &Path, result: io::Result<T>) -> Result<T, Error> {
    result.map_err(|source| Error::Io {
        path: path.to_owned(),
        source,
    })
}

// Detect identity changes on Unix, where std exposes device and inode.
// Portable std provides no equivalent file identity on other targets.
fn same_identity(a: &Metadata, b: &Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        a.dev() == b.dev() && a.ino() == b.ino()
    }
    #[cfg(not(unix))]
    {
        a.file_type() == b.file_type()
    }
}

fn same_snapshot(a: &Metadata, b: &Metadata) -> bool {
    let unchanged = same_identity(a, b)
        && a.len() == b.len()
        && a.modified().ok() == b.modified().ok();
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        unchanged && a.ctime() == b.ctime() && a.ctime_nsec() == b.ctime_nsec()
    }
    #[cfg(not(unix))]
    {
        unchanged
    }
}

/// Holds only an explicit root and a per-read limit. Each call returns an owned
/// Vec, with no retained bytes. This intentionally has no aggregate cache.
#[derive(Debug)]
pub struct Store {
    root: PathBuf,
    root_identity: Metadata,
    max_bytes: u64,
}

impl Store {
    pub fn new(root: impl AsRef<Path>, max_bytes: u64) -> Result<Self, Error> {
        if max_bytes == 0 || usize::try_from(max_bytes).is_err() {
            return Err(Error::InvalidLimit(max_bytes));
        }
        let root = root.as_ref();
        let root = io_at(root, root.canonicalize())?;
        let root_identity = io_at(&root, fs::metadata(&root))?;
        if !root_identity.is_dir() {
            return Err(Error::NotDirectory(root));
        }
        Ok(Self {
            root,
            root_identity,
            max_bytes,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn verify_root(&self) -> Result<(), Error> {
        let root = &self.root;
        let actual_root = io_at(root, root.canonicalize())?;
        let root_meta = io_at(root, fs::symlink_metadata(root))?;
        if actual_root != *root
            || !root_meta.is_dir()
            || !same_identity(&self.root_identity, &root_meta)
        {
            return Err(Error::Changed(root.clone()));
        }
        Ok(())
    }

    /// Recheck root, forbid symlinks at all descendant path components, and
    /// require the canonical target to remain under the canonical root.
    fn resolve(&self, descriptor: &Descriptor) -> Result<(PathBuf, Metadata), Error> {
        self.verify_root()?;
        let root = &self.root;
        let mut path = root.clone();
        let mut components = descriptor.relative.split('/').peekable();
        while let Some(component) = components.next() {
            path.push(component);
            let meta = io_at(&path, fs::symlink_metadata(&path))?;
            if meta.file_type().is_symlink() {
                return Err(Error::Symlink(path));
            }
            if components.peek().is_some() && !meta.is_dir() {
                return Err(Error::NotDirectory(path));
            }
        }
        let canonical = io_at(&path, path.canonicalize())?;
        if !canonical.starts_with(root) {
            return Err(Error::OutsideRoot(path));
        }
        let metadata = io_at(&canonical, fs::metadata(&canonical))?;
        if !metadata.is_file() {
            return Err(Error::NotRegular(canonical));
        }
        Ok((canonical, metadata))
    }

    fn check_length(&self, path: &Path, actual: u64, expected: u64) -> Result<(), Error> {
        if actual > self.max_bytes {
            return Err(Error::TooLarge {
                path: path.to_owned(), length: actual, max: self.max_bytes,
            });
        }
        if actual != expected {
            return Err(Error::Length {
                path: path.to_owned(), expected, actual,
            });
        }
        Ok(())
    }

    fn resolve_checked(&self, descriptor: &Descriptor) -> Result<(PathBuf, Metadata), Error> {
        let expected = descriptor.length;
        if expected > self.max_bytes {
            return Err(Error::TooLarge {
                path: self.root.join(&descriptor.relative),
                length: expected, max: self.max_bytes,
            });
        }
        let (path, before) = self.resolve(descriptor)?;
        self.check_length(&path, before.len(), expected)?;
        Ok((path, before))
    }

    /// Startup-only metadata pass. Cache verified parent-directory paths
    /// within this pass, never file payloads or results across launches.
    /// Each leaf is checked independently (including canonical containment),
    /// and read() continues to recheck every component and file identity.
    pub(super) fn validate_many<'a>(
        &self, descriptors: impl IntoIterator<Item = &'a Descriptor>,
    ) -> Result<(), Error> {
        self.verify_root()?;
        let mut directories = HashSet::<PathBuf>::new();
        for descriptor in descriptors {
            let path = self.root.join(&descriptor.relative);
            if descriptor.length > self.max_bytes {
                return Err(Error::TooLarge {
                    path, length: descriptor.length, max: self.max_bytes,
                });
            }
            let mut parent = self.root.clone();
            let mut components = descriptor.relative.split('/').peekable();
            while let Some(component) = components.next() {
                parent.push(component);
                if components.peek().is_none() {
                    break;
                }
                if directories.insert(parent.clone()) {
                    let metadata = io_at(&parent, fs::symlink_metadata(&parent))?;
                    if metadata.file_type().is_symlink() {
                        return Err(Error::Symlink(parent));
                    }
                    if !metadata.is_dir() {
                        return Err(Error::NotDirectory(parent));
                    }
                }
            }
            let metadata = io_at(&path, fs::symlink_metadata(&path))?;
            if metadata.file_type().is_symlink() {
                return Err(Error::Symlink(path));
            }
            if !metadata.is_file() {
                return Err(Error::NotRegular(path));
            }
            let canonical = io_at(&path, path.canonicalize())?;
            if !canonical.starts_with(&self.root) {
                return Err(Error::OutsideRoot(path));
            }
            self.check_length(&path, metadata.len(), descriptor.length)?;
        }
        self.verify_root()
    }

    /// Read exactly the declared length (plus a one-byte EOF probe), verify
    /// identity/metadata before and after, and return an owned byte buffer.
    pub fn read(&self, descriptor: &Descriptor) -> Result<Vec<u8>, Error> {
        let expected = descriptor.length;
        let (path, before) = self.resolve_checked(descriptor)?;
        let mut file = io_at(&path, File::open(&path))?;
        let opened = io_at(&path, file.metadata())?;
        if !opened.is_file() || !same_snapshot(&before, &opened) {
            return Err(Error::Changed(path));
        }
        self.check_length(&path, opened.len(), expected)?;
        let length = usize::try_from(expected).map_err(|_| Error::Allocation {
            path: path.clone(), length: expected,
        })?;
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(length).map_err(|_| Error::Allocation {
            path: path.clone(), length: expected,
        })?;
        bytes.resize(length, 0);
        if let Err(error) = file.read_exact(&mut bytes) {
            if error.kind() == io::ErrorKind::UnexpectedEof {
                return Err(Error::Changed(path));
            }
            return io_at(&path, Err(error));
        }
        // If the file grew during the read, do not return the prefix as valid.
        let mut extra = [0u8; 1];
        loop {
            match file.read(&mut extra) {
                Ok(0) => break,
                Ok(_) => return Err(Error::Changed(path)),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return io_at(&path, Err(error)),
            }
        }
        let after = io_at(&path, file.metadata())?;
        let (resolved_after, path_after) = self.resolve(descriptor)?;
        if path != resolved_after
            || !same_snapshot(&opened, &after)
            || !same_snapshot(&after, &path_after)
        {
            return Err(Error::Changed(path));
        }
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        sync::atomic::{AtomicU64, Ordering},
        time::{SystemTime, UNIX_EPOCH},
    };

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let root = std::env::temp_dir().join(format!(
                "generic-resource-{}-{nonce}-{}", std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root).unwrap();
            Self(root)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    #[test]
    fn portable_paths_are_strict() {
        for invalid in ["", "/", "/a", "a/", "a//b", "./a", "a/.", "a/../b",
                        "../a", "C:/a", "a\\b", "a\nb", "a\0b"] {
            assert!(matches!(Descriptor::new(invalid, 1), Err(Error::InvalidPath(_))));
        }
        let valid = Descriptor::new("nested/日本語 name.bin", 3).unwrap();
        assert_eq!(valid.relative(), "nested/日本語 name.bin");
        assert_eq!(valid.length(), 3);
    }

    #[test]
    fn lazy_owned_read_and_no_stale_cache() {
        let fixture = Fixture::new();
        let part = fixture.0.join("nested");
        fs::create_dir(&part).unwrap();
        let path = part.join("日本語 name.bin");
        let store = Store::new(&fixture.0, 32).unwrap();
        let desc = Descriptor::new("nested/日本語 name.bin", 3).unwrap();
        assert!(matches!(store.read(&desc), Err(Error::Io { source, .. })
                         if source.kind() == io::ErrorKind::NotFound));
        fs::write(&path, b"abc").unwrap();
        let first = store.read(&desc).unwrap();
        fs::write(&path, b"xyz").unwrap();
        assert_eq!(&first, b"abc");
        assert_eq!(store.read(&desc).unwrap(), b"xyz");
    }

    #[test]
    fn limits_and_exact_sizes_are_enforced() {
        let fixture = Fixture::new();
        fs::write(fixture.0.join("large.bin"), [0u8; 9]).unwrap();
        fs::write(fixture.0.join("small.bin"), [0u8; 3]).unwrap();
        fs::write(fixture.0.join("empty.bin"), []).unwrap();
        let store = Store::new(&fixture.0, 8).unwrap();
        assert!(matches!(Store::new(&fixture.0, 0), Err(Error::InvalidLimit(0))));
        assert!(matches!(store.read(&Descriptor::new("large.bin", 9).unwrap()),
                         Err(Error::TooLarge { length: 9, max: 8, .. })));
        assert!(matches!(store.read(&Descriptor::new("large.bin", 8).unwrap()),
                         Err(Error::TooLarge { length: 9, max: 8, .. })));
        assert!(matches!(store.read(&Descriptor::new("small.bin", 4).unwrap()),
                         Err(Error::Length { expected: 4, actual: 3, .. })));
        assert!(matches!(store.read(&Descriptor::new("small.bin", 2).unwrap()),
                         Err(Error::Length { expected: 2, actual: 3, .. })));
        assert!(store.read(&Descriptor::new("empty.bin", 0).unwrap()).unwrap().is_empty());
    }

    #[test]
    fn batch_validation_checks_each_leaf_and_reads_still_recheck() {
        let fixture = Fixture::new();
        let shared = fixture.0.join("shared/nested");
        fs::create_dir_all(&shared).unwrap();
        let one = shared.join("one.bin");
        let two = shared.join("two.bin");
        fs::write(&one, b"a").unwrap();
        fs::write(&two, b"bb").unwrap();
        let store = Store::new(&fixture.0, 8).unwrap();
        let descriptors = [
            Descriptor::new("shared/nested/one.bin", 1).unwrap(),
            Descriptor::new("shared/nested/two.bin", 2).unwrap(),
        ];
        store.validate_many(&descriptors).unwrap();
        fs::write(&two, b"wrong").unwrap();
        assert!(matches!(store.validate_many(&descriptors), Err(Error::Length { .. })));
        assert!(matches!(store.read(&descriptors[1]), Err(Error::Length { .. })));
        fs::remove_file(&one).unwrap();
        assert!(store.validate_many(&descriptors).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn batch_validation_rejects_symlinks() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        fs::create_dir(fixture.0.join("actual")).unwrap();
        fs::write(fixture.0.join("actual/leaf"), b"x").unwrap();
        symlink(fixture.0.join("actual"), fixture.0.join("alias")).unwrap();
        symlink(fixture.0.join("actual/leaf"), fixture.0.join("alias-leaf")).unwrap();
        let store = Store::new(&fixture.0, 8).unwrap();
        for path in ["alias/leaf", "alias-leaf"] {
            let descriptor = Descriptor::new(path, 1).unwrap();
            assert!(matches!(store.validate_many([&descriptor]), Err(Error::Symlink(_))));
        }
    }

    #[test]
    fn non_files_are_rejected() {
        let fixture = Fixture::new();
        fs::create_dir(fixture.0.join("dir")).unwrap();
        fs::write(fixture.0.join("file"), b"x").unwrap();
        let store = Store::new(&fixture.0, 8).unwrap();
        assert!(matches!(Store::new(fixture.0.join("file"), 8), Err(Error::NotDirectory(_))));
        assert!(matches!(store.read(&Descriptor::new("dir", 1).unwrap()), Err(Error::NotRegular(_))));
        assert!(matches!(store.read(&Descriptor::new("file/child", 1).unwrap()),
                         Err(Error::NotDirectory(_))));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_components_and_root_replacement() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        let root = fixture.0.join("root");
        let other = fixture.0.join("outside");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&other).unwrap();
        fs::write(other.join("external"), b"x").unwrap();
        fs::write(root.join("local"), b"y").unwrap();
        symlink(other.join("external"), root.join("link")).unwrap();
        symlink(&other, root.join("parent-link")).unwrap();
        symlink(root.join("local"), root.join("internal-link")).unwrap();
        let store = Store::new(&root, 8).unwrap();
        for name in ["link", "parent-link/external", "internal-link"] {
            assert!(matches!(store.read(&Descriptor::new(name, 1).unwrap()),
                             Err(Error::Symlink(_))));
        }
        fs::rename(&root, fixture.0.join("previous")).unwrap();
        fs::create_dir(&root).unwrap();
        fs::write(root.join("local"), b"z").unwrap();
        assert!(matches!(store.read(&Descriptor::new("local", 1).unwrap()),
                         Err(Error::Changed(_))));
    }
}
