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
    sync::LazyLock,
};

const PACK_DIR: &str = "assets/art-upscaled/4x";
const PACK_SCALE: u32 = 4;
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_IMAGE_EDGE: u32 = 8192;
static INSTALLED: LazyLock<Option<Pack>> = LazyLock::new(find_pack);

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
    root: PathBuf,
    entries: Vec<Entry>,
    sources: HashMap<String, usize>,
}

pub(crate) fn available() -> bool {
    installed().is_some()
}

pub(super) fn installed() -> Option<&'static Pack> {
    INSTALLED.as_ref()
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
        ensure!(
            manifest_path.metadata()?.len() <= 16 * 1024 * 1024,
            "HD manifest too large"
        );
        let manifest: Manifest = serde_json::from_slice(&fs::read(manifest_path)?)?;
        ensure!(
            manifest.format_version == 1
                && manifest.pack_id == "clannad-art-animesharp-4x"
                && manifest.scale == PACK_SCALE,
            "Unsupported HD artwork pack"
        );
        let mut entries = Vec::new();
        let mut identifiers = HashMap::new();
        for (id, entry) in manifest.results {
            if entry.usable(manifest.scale) {
                identifiers.insert(id, entries.len());
                entries.push(entry);
            }
        }
        let sources = manifest
            .source_map
            .into_iter()
            .filter_map(|(path, id)| identifiers.get(&id).map(|&index| (path, index)))
            .collect::<HashMap<_, _>>();
        ensure!(
            sources
                .values()
                .any(|&index| root.join(&entries[index].path).is_file()),
            "HD artwork files are missing"
        );
        Ok(Self {
            root,
            entries,
            sources,
        })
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
        let entry = &self.entries[index];
        ensure!(
            hash_matches(standard, &entry.input_sha256),
            "HD source is out of date"
        );
        let path = self.root.join(&entry.path).canonicalize()?;
        ensure!(
            path.starts_with(&self.root),
            "HD artwork is outside the pack"
        );
        ensure!(
            path.metadata()?.len() == entry.bytes,
            "Wrong HD artwork file length"
        );
        let bytes = fs::read(path)?;
        ensure!(
            hash_matches(&bytes, &entry.sha256),
            "HD artwork hash mismatch"
        );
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

fn hash_matches(bytes: &[u8], expected: &str) -> bool {
    format!("{:x}", Sha256::digest(bytes)) == expected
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
                    "input_sha256": "synthetic",
                    "sha256": "synthetic"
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
    fn macos_pack_prefers_selected_root_then_user_data() {
        let fixture = Fixture::new();
        let selected = fixture.pack("selected 日本語 resources");
        let user = fixture.pack("Application Support/org.springhill.clannad-remake");
        let selected_root = fixture.0.join("selected 日本語 resources");
        let user_root = fixture.0.join("Application Support/org.springhill.clannad-remake");
        let bundle_exe = fixture.0.join("Test.app/Contents/MacOS/program");

        assert_eq!(
            find_macos_pack(Some(&selected_root), Some(&user_root), Some(&bundle_exe))
                .unwrap()
                .root,
            selected
        );
        // An invalid manifest or missing artwork in the preferred candidate
        // never hides the valid user-installed pack.
        fs::write(selected.join("manifest.json"), b"invalid").unwrap();
        assert_eq!(
            find_macos_pack(Some(&selected_root), Some(&user_root), Some(&bundle_exe))
                .unwrap()
                .root,
            user
        );
        let selected = fixture.pack("selected 日本語 resources");
        fs::remove_file(selected.join("placeholder.webp")).unwrap();
        assert_eq!(
            find_macos_pack(Some(&selected_root), Some(&user_root), None)
                .unwrap()
                .root,
            user
        );
        // No access to the application bundle or executable is necessary.
        assert_eq!(
            find_macos_pack(None, Some(&user_root), None).unwrap().root,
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
        assert_eq!(find_legacy_pack(&portable_exe).unwrap().root, local);
        let development = fixture.pack("project");
        let dev_exe = fixture.0.join("project/target/debug/program");
        assert_eq!(find_legacy_pack(&dev_exe).unwrap().root, development);
        assert_eq!(
            find_macos_pack(None, None, Some(&dev_exe)).unwrap().root,
            development
        );
        // Existing non-macOS behavior: a present but invalid executable-
        // adjacent manifest suppresses the Cargo fallback.
        let invalid_local = fixture.pack("project/target/debug");
        fs::write(invalid_local.join("manifest.json"), b"invalid").unwrap();
        assert!(find_legacy_pack(&dev_exe).is_none());
    }
}
