//! Build-time external resource paths. Resolve trusted source aliases before
//! emitting descriptors; runtime still rejects symlinks and traversal.
use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};

pub struct ExternalDescriptor {
    pub canonical: PathBuf,
    pub relative: String,
    pub length: u64,
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// `canonical_root` is the already canonicalized source checkout directory.
/// Resolve a build-time path, including any source-controlled alias, before
/// reading its contents. Never emit paths outside that checkout.
pub fn external_descriptor(
    canonical_root: &Path,
    asset: &Path,
) -> io::Result<ExternalDescriptor> {
    let canonical = asset.canonicalize()?;
    let relative_path = canonical
        .strip_prefix(canonical_root)
        .map_err(|_| invalid("external resource target is outside the source root"))?;
    let components = relative_path
        .components()
        .map(|part| match part {
            Component::Normal(value) => {
                let value = value
                    .to_str()
                    .ok_or_else(|| invalid("external resource path is not UTF-8"))?;
                if value.is_empty()
                    || value.contains(['\\', ':', '/'])
                    || value.chars().any(char::is_control)
                {
                    return Err(invalid("external resource path is not portable"));
                }
                Ok(value)
            }
            _ => Err(invalid("external resource path must be relative and normal")),
        })
        .collect::<io::Result<Vec<_>>>()?;
    if components.is_empty() {
        return Err(invalid("external resource target is not a file"));
    }
    let metadata = fs::symlink_metadata(&canonical)?;
    if !metadata.is_file() {
        return Err(invalid("external resource target is not a regular file"));
    }
    let relative = components.join("/");
    Ok(ExternalDescriptor {
        canonical,
        relative,
        length: metadata.len(),
    })
}

#[cfg(test)]
#[path = "../src/asset_data/store.rs"]
mod runtime_store;

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{os::unix::fs::symlink, sync::atomic::{AtomicU64, Ordering}};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "external-descriptor-{}-{}", std::process::id(), SEQ.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root).unwrap();
            Self(root)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    #[test]
    fn internal_alias_emits_only_regular_target() {
        let fixture = Fixture::new();
        let root = fixture.0.canonicalize().unwrap();
        fs::create_dir(root.join("original")).unwrap();
        fs::create_dir(root.join("alias")).unwrap();
        let file = root.join("original/fixture.bin");
        fs::write(&file, b"abc").unwrap();
        let alias = root.join("alias/shortcut.bin");
        symlink("../original/fixture.bin", &alias).unwrap();
        let descriptor = external_descriptor(&root, &alias).unwrap();
        assert_eq!(descriptor.canonical, file);
        assert_eq!(descriptor.relative, "original/fixture.bin");
        assert_eq!(descriptor.length, 3);
        assert!(!fs::symlink_metadata(root.join(&descriptor.relative)).unwrap().file_type().is_symlink());
        // Real runtime Store still rejects the original alias but validates
        // the build-generated target and reads the same synthetic payload.
        let store = runtime_store::Store::new(&root, 8).unwrap();
        assert_eq!(store.root(), root);
        let old = runtime_store::Descriptor::new("alias/shortcut.bin", 3).unwrap();
        assert!(store.validate_many([&old]).is_err());
        let emitted = runtime_store::Descriptor::new(descriptor.relative, descriptor.length).unwrap();
        store.validate_many([&emitted]).unwrap();
        assert_eq!(store.read(&emitted).unwrap(), b"abc");
    }

    #[test]
    fn rejects_outside_dangling_and_directory_targets() {
        let fixture = Fixture::new();
        let outside = Fixture::new();
        let root = fixture.0.canonicalize().unwrap();
        let target = outside.0.join("external.bin");
        fs::write(&target, b"abc").unwrap();
        symlink(&target, root.join("outside.bin")).unwrap();
        symlink("missing.bin", root.join("dangling.bin")).unwrap();
        fs::create_dir(root.join("directory")).unwrap();
        symlink("directory", root.join("directory.bin")).unwrap();
        for name in ["outside.bin", "dangling.bin", "directory.bin"] {
            assert!(external_descriptor(&root, &root.join(name)).is_err());
        }
    }

    #[test]
    fn regular_paths_preserve_relative_identity() {
        let fixture = Fixture::new();
        let root = fixture.0.canonicalize().unwrap();
        let file = root.join("normal.bin");
        fs::write(&file, b"fixture").unwrap();
        let descriptor = external_descriptor(&root, &file).unwrap();
        assert_eq!(descriptor.canonical, file);
        assert_eq!((descriptor.relative.as_str(), descriptor.length), ("normal.bin", 7));
    }
}
