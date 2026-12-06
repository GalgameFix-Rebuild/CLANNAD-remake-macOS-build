//! Cheap immutable data descriptors. External payloads are read only on demand.
mod store;
#[cfg(any(target_os = "macos", test))]
pub mod onboarding;
#[cfg(any(target_os = "macos", test))]
pub mod manifest;

use std::{borrow::Cow, io, path::Path, sync::OnceLock};
use store::{Descriptor, Store};

const MAX_RESOURCE_BYTES: u64 = 64 * 1024 * 1024;
static RESOURCE_ROOT: OnceLock<Store> = OnceLock::new();

/// A descriptor can travel to an image worker without reading or owning a payload.
#[derive(Clone, Copy, Debug)]
pub enum AssetData {
    Embedded(&'static [u8]),
    External { relative: &'static str, length: u64 },
}

/// Select one local, owner-supplied root for this process. Changing roots requires
/// restart, so existing renderer caches cannot accidentally mix resource sets.
pub fn configure_root(root: impl AsRef<Path>) -> io::Result<()> {
    configure_store(Store::new(root, MAX_RESOURCE_BYTES).map_err(io::Error::other)?)
}

fn configure_store(candidate: Store) -> io::Result<()> {
    if let Err(candidate) = RESOURCE_ROOT.set(candidate)
        && RESOURCE_ROOT.get().is_none_or(|old| old.root() != candidate.root())
    {
        return Err(io::Error::other("resource root is already configured; restart to change it"));
    }
    Ok(())
}

/// The canonical root already activated for this process, if any. Merely
/// inspecting it does not select a root, open assets, or consult the environment.
#[cfg(any(target_os = "macos", test))]
pub fn selected_root() -> Option<&'static Path> {
    RESOURCE_ROOT.get().map(Store::root)
}

fn configured_root() -> io::Result<&'static Store> {
    if let Some(root) = RESOURCE_ROOT.get() {
        return Ok(root);
    }
    // Explicit environment configuration also supports local developer tests.
    let root = std::env::var_os("CLANNAD_RESOURCE_ROOT").ok_or_else(|| io::Error::other(
        "external resource root required: supply --resource-root or CLANNAD_RESOURCE_ROOT",
    ))?;
    configure_root(root)?;
    RESOURCE_ROOT.get().ok_or_else(|| io::Error::other("resource root unavailable"))
}

impl AssetData {
    pub fn load(self) -> io::Result<Cow<'static, [u8]>> {
        match self {
            Self::Embedded(bytes) => Ok(Cow::Borrowed(bytes)),
            Self::External { .. } => self.load_from(configured_root()?),
        }
    }

    fn load_from(self, root: &Store) -> io::Result<Cow<'static, [u8]>> {
        match self {
            Self::Embedded(bytes) => Ok(Cow::Borrowed(bytes)),
            Self::External { relative, length } => {
                let descriptor = Descriptor::new(relative, length).map_err(io::Error::other)?;
                root.read(&descriptor).map(Cow::Owned).map_err(io::Error::other)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn embedded_load_borrows_original_without_root() {
        static DATA: &[u8] = b"synthetic";
        let loaded = AssetData::Embedded(DATA).load().unwrap();
        assert!(matches!(loaded, Cow::Borrowed(bytes) if std::ptr::eq(bytes, DATA)));
    }

    #[test]
    fn external_load_owns_verified_bytes_on_demand() {
        struct Fixture(std::path::PathBuf);
        impl Drop for Fixture {
            fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
        }
        let root = Fixture(std::env::temp_dir().join(format!(
            "asset-data-fixture-{}-{:?}", std::process::id(), std::thread::current().id()
        )));
        fs::create_dir(&root.0).unwrap();
        let store = Store::new(&root.0, 8).unwrap();
        let descriptor = AssetData::External { relative: "fixture.bin", length: 3 };
        assert!(descriptor.load_from(&store).is_err());
        fs::write(root.0.join("fixture.bin"), b"abc").unwrap();
        let loaded = descriptor.load_from(&store).unwrap();
        assert!(matches!(loaded, Cow::Owned(ref bytes) if bytes == b"abc"));
        fs::write(root.0.join("fixture.bin"), b"xyz").unwrap();
        assert_eq!(loaded.as_ref(), b"abc");
        assert_eq!(descriptor.load_from(&store).unwrap().as_ref(), b"xyz");
    }
}
