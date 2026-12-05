//! Generic resource-root selection helpers. Contents are validated by metadata
//! only; authorization and cryptographic integrity are separate prerequisites.
use super::{AssetData, MAX_RESOURCE_BYTES, configure_store, store::{Descriptor, Store}};
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

const MAX_RECORD_BYTES: u64 = 16 * 1024;

fn invalid(error: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.into())
}

/// The CLI flag overrides the explicit environment variable. A malformed or
/// duplicate flag is an error, not permission to fall back to another root.
pub fn explicit_root(args: &[OsString], environment: Option<OsString>) -> io::Result<Option<PathBuf>> {
    let mut flags = args.iter().enumerate().filter(|(_, arg)| *arg == "--resource-root");
    if let Some((index, _)) = flags.next() {
        if flags.next().is_some() {
            return Err(invalid("--resource-root may only be supplied once"));
        }
        let path = args.get(index + 1).filter(|p| {
            !p.is_empty() && !p.to_string_lossy().starts_with("--")
        }).ok_or_else(|| invalid("--resource-root requires a directory"))?;
        return Ok(Some(PathBuf::from(path)));
    }
    if args.iter().any(|arg| arg == "--reselect-resource-root") {
        return Ok(None);
    }
    match environment {
        Some(path) if path.is_empty() => Err(invalid("CLANNAD_RESOURCE_ROOT is empty")),
        Some(path) => Ok(Some(PathBuf::from(path))),
        None => Ok(None),
    }
}

/// Only recognize an actual .app/Contents/MacOS layout. The optional Resources
/// root must stay inside the canonical bundle. Its presence does NOT establish
/// that third-party contents are licensed: the packager must already know that.
pub fn bundle_resources(executable: &Path) -> io::Result<Option<PathBuf>> {
    let Some(macos) = executable.parent().filter(|p| p.ends_with("MacOS")) else {
        return Ok(None);
    };
    let Some(contents) = macos.parent().filter(|p| p.ends_with("Contents")) else {
        return Ok(None);
    };
    let Some(bundle) = contents.parent().filter(|p| p.extension().and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("app"))) else {
        return Ok(None);
    };
    let candidate = contents.join("Resources");
    let root = match candidate.canonicalize() {
        Ok(path) => path,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !root.starts_with(bundle.canonicalize()?) {
        return Err(invalid("app Resources escapes the application bundle"));
    }
    Ok(Some(root))
}

/// A checked root owns the same Store that will be activated, preserving its
/// identity. No payload is read during validation or activation.
pub struct ValidatedRoot(Store);

impl ValidatedRoot {
    pub fn check(root: impl AsRef<Path>, data: impl IntoIterator<Item = AssetData>) -> io::Result<Self> {
        let store = Store::new(root, MAX_RESOURCE_BYTES).map_err(io::Error::other)?;
        let descriptors = data.into_iter().filter_map(|data| match data {
            AssetData::External { relative, length } => Some(Descriptor::new(relative, length)),
            AssetData::Embedded(_) => None,
        }).collect::<Result<Vec<_>, _>>().map_err(io::Error::other)?;
        store.validate_many(&descriptors).map_err(io::Error::other)?;
        Ok(Self(store))
    }

    pub fn path(&self) -> &Path {
        self.0.root()
    }

    pub fn activate(self) -> io::Result<()> {
        configure_store(self.0)
    }
}

#[derive(Serialize, Deserialize)]
struct RootRecord {
    version: u32,
    root: PathBuf,
    #[serde(default)]
    preferred_over_bundle: bool,
}

pub struct RootPreference {
    pub root: PathBuf,
    pub preferred_over_bundle: bool,
}

/// Read a bounded, versioned path record, not a resource payload. The caller
/// must revalidate the returned root on each launch before using it.
pub fn read_record(path: &Path) -> io::Result<Option<RootPreference>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !metadata.is_file() || metadata.len() > MAX_RECORD_BYTES {
        return Err(invalid("invalid resource root settings file"));
    }
    let mut bytes = Vec::new();
    File::open(path)?.take(MAX_RECORD_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_RECORD_BYTES {
        return Err(invalid("resource root settings file too large"));
    }
    let record: RootRecord = serde_json::from_slice(&bytes)
        .map_err(|error| invalid(error.to_string()))?;
    if record.version != 1 || !record.root.is_absolute() {
        return Err(invalid("invalid resource root settings version/path"));
    }
    Ok(Some(RootPreference {
        root: record.root,
        preferred_over_bundle: record.preferred_over_bundle,
    }))
}

/// Atomically persist only the selected canonical path in user data. The
/// caller supplies a previously validated root; no asset copy is involved.
pub fn write_record(path: &Path, root: &ValidatedRoot) -> io::Result<()> {
    // A deliberate user selection persists even when an application-bundle
    // resource path still passes metadata checks after a decode failure.
    let record = RootRecord {
        version: 1,
        root: root.path().to_owned(),
        preferred_over_bundle: true,
    };
    let bytes = serde_json::to_vec(&record).map_err(|error| invalid(error.to_string()))?;
    if bytes.len() as u64 > MAX_RECORD_BYTES {
        return Err(invalid("resource root settings file too large"));
    }
    let parent = path.parent().ok_or_else(|| invalid("invalid resource root settings path"))?;
    fs::create_dir_all(parent)?;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let temporary = path.with_extension(format!(
        "tmp-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&temporary)?;
    let written = (|| -> io::Result<()> {
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written
}

// A failure marker is separate from the remembered root. Never delete the
// user's saved path: next startup can preselect it in the folder picker.
fn marker_path(record: &Path) -> PathBuf {
    record.with_file_name("resource-root-reselect")
}

pub fn reselect_required(record: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(marker_path(record)) {
        Ok(meta) if meta.is_file() => Ok(true),
        Ok(_) => Err(invalid("invalid resource reselect marker")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

pub fn mark_reselect(record: &Path) -> io::Result<()> {
    let path = marker_path(record);
    fs::create_dir_all(path.parent().ok_or_else(|| invalid("invalid resource recovery path"))?)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    match options.open(&path) {
        Ok(file) => file.sync_all(),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            if reselect_required(record)? { Ok(()) } else { Err(error) }
        }
        Err(error) => Err(error),
    }
}

pub fn clear_reselect(record: &Path) -> io::Result<()> {
    if !reselect_required(record)? {
        return Ok(());
    }
    match fs::remove_file(marker_path(record)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "resource-onboarding-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }
    const DATA: [AssetData; 2] = [
        AssetData::Embedded(b"synthetic static"),
        AssetData::External { relative: "assets/fixture.bin", length: 3 },
    ];

    #[test]
    fn explicit_flag_overrides_environment_and_invalid_flags_fail() {
        let args: Vec<OsString> = ["app", "--resource-root", "/path with spaces"].map(Into::into).into();
        assert_eq!(explicit_root(&args, Some("/ignored".into())).unwrap(),
                   Some(PathBuf::from("/path with spaces")));
        assert_eq!(explicit_root(&[], Some("/env".into())).unwrap(), Some(PathBuf::from("/env")));
        assert!(explicit_root(&[], None).unwrap().is_none());
        assert!(explicit_root(&["app".into(), "--reselect-resource-root".into()],
                              Some("/stale-env".into())).unwrap().is_none());
        assert_eq!(explicit_root(&["app".into(), "--reselect-resource-root".into(),
                                    "--resource-root".into(), "/explicit".into()],
                                 Some("/stale-env".into())).unwrap(),
                   Some(PathBuf::from("/explicit")));
        assert!(explicit_root(&[], Some("".into())).is_err());
        assert!(explicit_root(&["app".into(), "--resource-root".into()], Some("/env".into())).is_err());
        assert!(explicit_root(&["app".into(), "--resource-root".into(), "/a".into(),
                                "--resource-root".into(), "/b".into()], None).is_err());
    }

    #[test]
    fn bundle_resources_only_for_real_bundle_layout() {
        let fixture = Fixture::new();
        let exe = fixture.0.join("Test App.app/Contents/MacOS/program");
        assert!(bundle_resources(&exe).unwrap().is_none());
        let root = fixture.0.join("Test App.app/Contents/Resources");
        fs::create_dir_all(&root).unwrap();
        assert_eq!(bundle_resources(&exe).unwrap(), Some(root.canonicalize().unwrap()));
        assert!(bundle_resources(&fixture.0.join("Contents/MacOS/program")).unwrap().is_none());
    }

    #[cfg(unix)]
    #[test]
    fn bundle_resources_cannot_resolve_outside_app() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        let outside = fixture.0.join("outside");
        fs::create_dir(&outside).unwrap();
        let exe = fixture.0.join("Test.app/Contents/MacOS/program");
        let contents = exe.parent().unwrap().parent().unwrap();
        fs::create_dir_all(contents).unwrap();
        symlink(&outside, contents.join("Resources")).unwrap();
        assert!(bundle_resources(&exe).is_err());
    }

    #[test]
    fn reselect_marker_preserves_remembered_root_and_is_idempotent() {
        let fixture = Fixture::new();
        let record = fixture.0.join("data/resource-root.json");
        assert!(!reselect_required(&record).unwrap());
        mark_reselect(&record).unwrap();
        fs::write(&record, b"synthetic previous root record").unwrap();
        mark_reselect(&record).unwrap();
        assert!(reselect_required(&record).unwrap());
        clear_reselect(&record).unwrap();
        clear_reselect(&record).unwrap();
        assert!(!reselect_required(&record).unwrap());
        assert_eq!(fs::read(&record).unwrap(), b"synthetic previous root record");
    }

    #[cfg(unix)]
    #[test]
    fn recovery_marker_rejects_symlink_without_removing_target() {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new();
        let record = fixture.0.join("resource-root.json");
        let target = fixture.0.join("other");
        fs::write(&target, b"untouched").unwrap();
        symlink(&target, marker_path(&record)).unwrap();
        assert!(mark_reselect(&record).is_err());
        assert!(clear_reselect(&record).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"untouched");
    }

    #[test]
    fn metadata_validation_and_remembered_root_roundtrip() {
        let fixture = Fixture::new();
        let root = fixture.0.join("local 日本語 directory");
        let file = root.join("assets/fixture.bin");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        assert!(ValidatedRoot::check(&root, DATA).is_err());
        // Synthetic sparse-file length alone: validation does not read data.
        File::create(&file).unwrap().set_len(2).unwrap();
        assert!(ValidatedRoot::check(&root, DATA).is_err());
        File::create(&file).unwrap().set_len(3).unwrap();
        let validated = ValidatedRoot::check(&root, DATA).unwrap();
        let record = fixture.0.join("per-user/resource-root.json");
        assert!(read_record(&record).unwrap().is_none());
        write_record(&record, &validated).unwrap();
        let preference = read_record(&record).unwrap().unwrap();
        assert_eq!(preference.root, root.canonicalize().unwrap());
        assert!(preference.preferred_over_bundle);
        // The record may be stale; it must not bypass the validation gate.
        fs::remove_file(file).unwrap();
        assert!(ValidatedRoot::check(read_record(&record).unwrap().unwrap().root, DATA).is_err());
        let replacement = fixture.0.join("replacement");
        fs::create_dir_all(replacement.join("assets")).unwrap();
        File::create(replacement.join("assets/fixture.bin")).unwrap().set_len(3).unwrap();
        let replacement = ValidatedRoot::check(&replacement, DATA).unwrap();
        write_record(&record, &replacement).unwrap();
        let preference = read_record(&record).unwrap().unwrap();
        assert_eq!(preference.root, replacement.path());
        assert!(preference.preferred_over_bundle);
        // Older version-1 records without the optional field still parse.
        fs::write(&record, serde_json::to_vec(&serde_json::json!({
            "version": 1, "root": replacement.path()
        })).unwrap()).unwrap();
        assert!(!read_record(&record).unwrap().unwrap().preferred_over_bundle);
        assert_eq!(fs::read_dir(record.parent().unwrap()).unwrap().count(), 1);
        fs::write(&record, br#"{"version":2,"root":"/test"}"#).unwrap();
        assert!(read_record(&record).is_err());
        fs::write(&record, br#"{"version":1,"root":"relative"}"#).unwrap();
        assert!(read_record(&record).is_err());
        fs::write(&record, [0u8; MAX_RECORD_BYTES as usize + 1]).unwrap();
        assert!(read_record(&record).is_err());
    }
}
