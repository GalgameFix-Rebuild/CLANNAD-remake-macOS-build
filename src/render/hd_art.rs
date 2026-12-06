//! Optional artwork overrides. The bundled artwork still defines layout and UVs.
use anyhow::{Result, ensure};
use image::{ImageDecoder, RgbaImage, codecs::webp::WebPDecoder};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    env, fs,
    io::Cursor,
    path::{Component, Path, PathBuf},
    sync::{
        Arc, LazyLock, Mutex, RwLock,
        atomic::{AtomicBool, Ordering},
    },
};

mod desktop_zip;
mod zip_reader;

pub(crate) use desktop_zip::ZipStatus;

const PACK_DIR: &str = "assets/art-upscaled/4x";
const PACK_SCALE: u32 = 4;
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_IMAGE_EDGE: u32 = 8192;
const MAX_MANIFEST_BYTES: usize = 16 * 1024 * 1024;
static INSTALLED: LazyLock<RwLock<desktop_zip::Mount>> = LazyLock::new(|| {
    #[cfg(target_os = "macos")]
    let mount = desktop_zip::Mount::empty();
    #[cfg(not(target_os = "macos"))]
    let mount = desktop_zip::Mount::initial();
    RwLock::new(mount)
});
// Serializes selection changes without blocking render threads during archive reads.
static SELECTION_CHANGE: Mutex<()> = Mutex::new(());
#[cfg(target_os = "macos")]
static RESTORING: AtomicBool = AtomicBool::new(false);
#[cfg(target_os = "macos")]
static USER_SELECTION_PUBLISHED: AtomicBool = AtomicBool::new(false);

#[cfg(any(target_os = "macos", test))]
fn publish_restored(
    installed: &RwLock<desktop_zip::Mount>,
    published: &AtomicBool,
    restored: desktop_zip::Mount,
) {
    // Caller holds the selection transaction lock. A successful user action
    // must take precedence over a slow startup restore.
    if !published.load(Ordering::Acquire) {
        *installed.write().unwrap_or_else(|error| error.into_inner()) = restored;
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn start_restore() {
    RESTORING.store(true, Ordering::Release);
    if let Err(error) = std::thread::Builder::new().name("hd-startup-restore".into()).spawn(|| {
        let restored = desktop_zip::Mount::initial();
        if let Ok(_transaction) = SELECTION_CHANGE.lock() {
            publish_restored(&INSTALLED, &USER_SELECTION_PUBLISHED, restored);
        }
        RESTORING.store(false, Ordering::Release);
    }) {
        RESTORING.store(false, Ordering::Release);
        eprintln!("HD startup restore could not start: {error}");
    }
}

pub(crate) fn restoring() -> bool {
    #[cfg(target_os = "macos")]
    { RESTORING.load(Ordering::Acquire) }
    #[cfg(not(target_os = "macos"))]
    { false }
}

#[derive(Deserialize)]
struct Manifest {
    format_version: u32,
    pack_id: String,
    scale: u32,
    source_map: HashMap<String, String>,
    results: HashMap<String, Entry>,
}

#[derive(Deserialize)]
struct Entry {
    path: PathBuf,
    status: String,
    lossless_verified: bool,
    bytes: u64,
    input_size: [u32; 2],
    size: [u32; 2],
    input_sha256: String,
    sha256: String,
    #[serde(default)]
    scale: Option<u32>,
}

pub(super) struct Pack {
    storage: Storage,
    entries: Vec<Entry>,
    sources: HashMap<String, usize>,
    incomplete: AtomicBool,
}

enum Storage {
    Directory(PathBuf),
    Zip(desktop_zip::Members),
}

pub(crate) fn available() -> bool {
    installed().is_some()
}

pub(super) fn installed() -> Option<Arc<Pack>> {
    INSTALLED.read().ok()?.pack.clone()
}

pub(crate) fn zip_status() -> ZipStatus {
    INSTALLED
        .read()
        .map(|state| state.status())
        .unwrap_or_default()
}

/// Validate selected ZIPs, atomically save their paths, then publish a new pack.
/// Failed selections leave both the current pack and persisted paths intact.
pub(crate) fn select_zips(paths: Vec<PathBuf>, append: bool) -> Result<()> {
    let _transaction = SELECTION_CHANGE
        .lock()
        .map_err(|_| anyhow::anyhow!("HD selection lock poisoned"))?;
    let previous = INSTALLED
        .read()
        .map_err(|_| anyhow::anyhow!("HD pack lock poisoned"))?
        .selection
        .clone();
    let next = desktop_zip::Mount::select(&previous, paths, append)?;
    publish_selection(next)
}

/// Remove the saved ZIP selection, not the selected ZIP files. Existing
/// unpacked installations remain supported by the legacy discovery logic.
pub(crate) fn remove_zips() -> Result<()> {
    let _transaction = SELECTION_CHANGE
        .lock()
        .map_err(|_| anyhow::anyhow!("HD selection lock poisoned"))?;
    let next = desktop_zip::Mount::legacy();
    publish_selection(next)
}

fn publish_selection(next: desktop_zip::Mount) -> Result<()> {
    next.save(&desktop_zip::selection_path()?)?;
    // Only publication takes the render-facing lock, not file reads or fsync.
    *INSTALLED.write().unwrap_or_else(|error| error.into_inner()) = next;
    #[cfg(target_os = "macos")]
    {
        USER_SELECTION_PUBLISHED.store(true, Ordering::Release);
        RESTORING.store(false, Ordering::Release);
    }
    Ok(())
}

fn find_pack() -> Option<Pack> {
    let exe = env::current_exe().ok();
    #[cfg(target_os = "macos")]
    {
        // Startup activates the validated resource root before the UI or
        // renderer first accesses this LazyLock. HD packs stay optional and
        // read-only; the user never needs to modify a signed application.
        let saves = clannad_remake::persistence::save_directory().ok();
        let user_root = saves.as_deref().and_then(Path::parent);
        find_macos_pack(
            clannad_remake::asset_data::selected_root(),
            user_root,
            exe.as_deref(),
        )
    }
    #[cfg(not(target_os = "macos"))]
    {
        find_legacy_pack(exe.as_deref()?)
    }
}

#[cfg(any(target_os = "macos", test))]
fn find_macos_pack(
    resource_root: Option<&Path>,
    user_root: Option<&Path>,
    executable: Option<&Path>,
) -> Option<Pack> {
    // A missing or invalid optional pack must not prevent trying the next
    // location. Do not merge manifests from separate resource roots.
    [resource_root, user_root]
        .into_iter()
        .flatten()
        .find_map(|root| Pack::read(root.join(PACK_DIR)).ok())
        // Retain support for existing portable/development installations.
        .or_else(|| executable.and_then(find_legacy_pack))
}

fn find_legacy_pack(exe: &Path) -> Option<Pack> {
    let directory = exe.parent()?;
    let local = directory.join(PACK_DIR);
    if local.join("manifest.json").exists() {
        return Pack::read(local).ok();
    }
    // Cargo puts the development binary in target/debug or target/release.
    let target = directory.parent()?;
    (target.file_name()? == "target")
        .then(|| Pack::read(target.parent()?.join(PACK_DIR)).ok())
        .flatten()
}

impl Pack {
    fn read(root: PathBuf) -> Result<Self> {
        let root = root.canonicalize()?;
        let manifest_path = root.join("manifest.json");
        let bytes = read_bounded(&manifest_path, MAX_MANIFEST_BYTES)?;
        let pack = Self::from_manifest(Manifest::parse(&bytes)?, Storage::Directory(root.clone()))?;
        ensure!(
            pack.sources
                .values()
                .any(|&index| root.join(&pack.entries[index].path).is_file()),
            "HD artwork files are missing"
        );
        Ok(pack)
    }

    fn from_manifest(manifest: Manifest, storage: Storage) -> Result<Self> {
        let mut entries = Vec::new();
        let mut identifiers = HashMap::new();
        for (id, entry) in manifest.results {
            if entry.usable(manifest.scale)
                && match &storage {
                    Storage::Directory(_) => true,
                    Storage::Zip(members) => members.contains_key(&entry.path),
                }
            {
                identifiers.insert(id, entries.len());
                entries.push(entry);
            }
        }
        let incomplete = manifest
            .source_map
            .values()
            .any(|id| !identifiers.contains_key(id));
        let sources = manifest
            .source_map
            .into_iter()
            .filter_map(|(path, id)| identifiers.get(&id).map(|&index| (path, index)))
            .collect::<HashMap<_, _>>();
        ensure!(!sources.is_empty(), "HD artwork files are missing");
        Ok(Self {
            storage,
            entries,
            sources,
            incomplete: AtomicBool::new(incomplete),
        })
    }

    fn incomplete(&self) -> bool {
        self.incomplete.load(Ordering::Relaxed)
    }

    #[cfg(test)]
    fn directory(&self) -> &Path {
        match &self.storage {
            Storage::Directory(root) => root,
            Storage::Zip(_) => panic!("not a directory pack"),
        }
    }

    pub(super) fn entry(&self, source: &str) -> Option<usize> {
        // The manifest uses '/' on every platform.
        if cfg!(windows) {
            self.sources.get(&source.replace('\\', "/")).copied()
        } else {
            self.sources.get(source).copied()
        }
    }

    pub(super) fn scale(&self, index: usize) -> u32 {
        self.entries[index].scale.unwrap_or(PACK_SCALE)
    }

    #[cfg(debug_assertions)]
    pub(super) fn path(&self, index: usize) -> &Path {
        &self.entries[index].path
    }

    pub(super) fn decode(&self, index: usize, standard: &[u8], edge: u32) -> Result<RgbaImage> {
        let result = self.decode_image(index, standard, edge);
        if result.is_err() {
            self.mark_incomplete();
        }
        result
    }

    pub(super) fn mark_incomplete(&self) {
        self.incomplete.store(true, Ordering::Relaxed);
    }

    fn decode_image(&self, index: usize, standard: &[u8], edge: u32) -> Result<RgbaImage> {
        let entry = &self.entries[index];
        ensure!(
            hash_matches(standard, &entry.input_sha256),
            "HD source is out of date"
        );
        let bytes = match &self.storage {
            Storage::Directory(root) => {
                let path = root.join(&entry.path).canonicalize()?;
                ensure!(path.starts_with(root), "HD artwork is outside the pack");
                let bytes = read_bounded(&path, entry.bytes as usize)?;
                ensure!(
                    bytes.len() as u64 == entry.bytes,
                    "Wrong HD artwork file length"
                );
                ensure!(
                    hash_matches(&bytes, &entry.sha256),
                    "HD artwork hash mismatch"
                );
                bytes
            }
            Storage::Zip(members) => desktop_zip::read_member(members, entry)?,
        };
        let decoder = WebPDecoder::new(Cursor::new(bytes))?;
        let (width, height) = decoder.dimensions();
        ensure!([width, height] == entry.size, "Wrong HD artwork dimensions");
        let rgba = image::DynamicImage::from_decoder(decoder)?.into_rgba8();
        let largest = width.max(height);
        if largest <= edge {
            return Ok(rgba);
        }
        let scaled =
            |length| ((u64::from(length) * u64::from(edge) / u64::from(largest)) as u32).max(1);
        Ok(image::imageops::resize(
            &rgba,
            scaled(width),
            scaled(height),
            image::imageops::FilterType::Triangle,
        ))
    }
}

impl Manifest {
    fn parse(bytes: &[u8]) -> Result<Self> {
        ensure!(bytes.len() <= MAX_MANIFEST_BYTES, "HD manifest too large");
        let manifest: Self = serde_json::from_slice(bytes)?;
        ensure!(
            manifest.format_version == 1
                && manifest.pack_id == "clannad-art-animesharp-4x"
                && manifest.scale == PACK_SCALE,
            "Unsupported HD artwork pack"
        );
        Ok(manifest)
    }
}

fn read_bounded(path: &Path, limit: usize) -> Result<Vec<u8>> {
    use std::io::Read;
    ensure!(fs::metadata(path)?.is_file(), "Invalid artwork file");
    let file = fs::File::open(path)?;
    let metadata = file.metadata()?;
    ensure!(
        metadata.is_file() && metadata.len() <= limit as u64,
        "Invalid artwork file or length"
    );
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= limit, "Artwork exceeded read limit");
    Ok(bytes)
}

impl Entry {
    fn usable(&self, scale: u32) -> bool {
        let scale = self.scale.unwrap_or(scale);
        matches!(scale, 1 | 4)
            && self.status == "ready"
            && self.lossless_verified
            && (1..=MAX_FILE_BYTES).contains(&self.bytes)
            && self
                .path
                .extension()
                .is_some_and(|extension| extension == "webp")
            && self
                .path
                .components()
                .all(|part| matches!(part, Component::Normal(_)))
            && self.path.to_str().is_some_and(|path| {
                !path.contains(['\\', '\0'])
                    && path
                        .split('/')
                        .all(|part| !part.is_empty() && part != "." && part != "..")
            })
            && [&self.input_sha256, &self.sha256]
                .iter()
                .all(|hash| valid_hash(hash))
            && self
                .input_size
                .iter()
                .zip(self.size)
                .all(|(&input, output)| {
                    (1..=MAX_IMAGE_EDGE).contains(&output)
                        && input.checked_mul(scale) == Some(output)
                })
    }
}

fn valid_hash(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn hash_matches(bytes: &[u8], expected: &str) -> bool {
    format!("{:x}", Sha256::digest(bytes)).eq_ignore_ascii_case(expected)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = env::temp_dir().join(format!(
                "hd-root-fixture-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn pack(&self, relative: &str) -> PathBuf {
            let root = self.0.join(relative).join(PACK_DIR);
            fs::create_dir_all(&root).unwrap();
            // Purely synthetic metadata and placeholder bytes: discovery
            // does not decode or read any artwork file.
            fs::write(root.join("placeholder.webp"), b"test").unwrap();
            fs::write(
                root.join("manifest.json"),
                br#"{
                "format_version": 1,
                "pack_id": "clannad-art-animesharp-4x",
                "scale": 4,
                "source_map": {"test.png": "test"},
                "results": {"test": {
                    "path": "placeholder.webp",
                    "status": "ready",
                    "lossless_verified": true,
                    "bytes": 4,
                    "input_size": [1, 1],
                    "size": [4, 4],
                    "input_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
                    "sha256": "0000000000000000000000000000000000000000000000000000000000000000"
                }}
            }"#,
            )
            .unwrap();
            root.canonicalize().unwrap()
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn late_startup_restore_cannot_replace_user_selection() {
        let fixture = Fixture::new();
        let restored_root = fixture.pack("restored");
        let chosen_root = fixture.pack("chosen");
        let installed = RwLock::new(desktop_zip::Mount::empty());
        let published = AtomicBool::new(false);
        let mut restored = desktop_zip::Mount::empty();
        restored.pack = Some(Arc::new(Pack::read(restored_root.clone()).unwrap()));
        publish_restored(&installed, &published, restored);
        assert_eq!(installed.read().unwrap().pack.as_ref().unwrap().directory(), restored_root);
        let mut chosen = desktop_zip::Mount::empty();
        chosen.pack = Some(Arc::new(Pack::read(chosen_root.clone()).unwrap()));
        *installed.write().unwrap() = chosen;
        published.store(true, Ordering::Release);
        publish_restored(&installed, &published, desktop_zip::Mount::empty());
        assert_eq!(installed.read().unwrap().pack.as_ref().unwrap().directory(), chosen_root);
    }

    #[test]
    fn macos_pack_prefers_selected_root_then_user_data() {
        let fixture = Fixture::new();
        let selected = fixture.pack("selected 日本語 resources");
        let user = fixture.pack("Application Support/org.springhill.clannad-remake");
        let selected_root = fixture.0.join("selected 日本語 resources");
        let user_root = fixture
            .0
            .join("Application Support/org.springhill.clannad-remake");
        let bundle_exe = fixture.0.join("Test.app/Contents/MacOS/program");

        assert_eq!(
            find_macos_pack(Some(&selected_root), Some(&user_root), Some(&bundle_exe))
                .unwrap()
                .directory(),
            selected
        );
        // An invalid manifest or missing artwork in the preferred candidate
        // never hides the valid user-installed pack.
        fs::write(selected.join("manifest.json"), b"invalid").unwrap();
        assert_eq!(
            find_macos_pack(Some(&selected_root), Some(&user_root), Some(&bundle_exe))
                .unwrap()
                .directory(),
            user
        );
        let selected = fixture.pack("selected 日本語 resources");
        fs::remove_file(selected.join("placeholder.webp")).unwrap();
        assert_eq!(
            find_macos_pack(Some(&selected_root), Some(&user_root), None)
                .unwrap()
                .directory(),
            user
        );
        // No access to the application bundle or executable is necessary.
        assert_eq!(
            find_macos_pack(None, Some(&user_root), None)
                .unwrap()
                .directory(),
            user
        );
        assert!(!bundle_exe.parent().unwrap().exists());
        assert!(find_macos_pack(None, None, None).is_none());
    }

    #[test]
    fn preserves_portable_and_cargo_discovery() {
        let fixture = Fixture::new();
        let local = fixture.pack("portable");
        let portable_exe = fixture.0.join("portable/program");
        assert_eq!(find_legacy_pack(&portable_exe).unwrap().directory(), local);
        let development = fixture.pack("project");
        let dev_exe = fixture.0.join("project/target/debug/program");
        assert_eq!(find_legacy_pack(&dev_exe).unwrap().directory(), development);
        assert_eq!(
            find_macos_pack(None, None, Some(&dev_exe))
                .unwrap()
                .directory(),
            development
        );
        // Existing non-macOS behavior: a present but invalid executable-
        // adjacent manifest suppresses the Cargo fallback.
        let invalid_local = fixture.pack("project/target/debug");
        fs::write(invalid_local.join("manifest.json"), b"invalid").unwrap();
        assert!(find_legacy_pack(&dev_exe).is_none());
    }
}
