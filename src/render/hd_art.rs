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
    let exe = env::current_exe().ok()?;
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
