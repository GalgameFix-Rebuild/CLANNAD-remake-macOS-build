//! Persistent selection of independent HD ZIPs. Like Android, this reads only
//! selected archives and never extracts, copies, or modifies their contents.
use super::{
    Entry, MAX_MANIFEST_BYTES, Manifest, Pack, Storage, hash_matches, valid_hash,
    zip_reader::Archive,
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{ErrorKind, Read},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

const PREFIX: &str = "art-upscaled/4x/";
const MAX_PARTS: usize = 64;
const MAX_SELECTION_BYTES: usize = 1024 * 1024;

type OpenZip = Arc<Mutex<Archive<File>>>;
pub(super) type Members = HashMap<PathBuf, Vec<OpenZip>>;

#[derive(Clone, Debug, Default)]
pub(crate) struct ZipStatus {
    /// Includes missing or inaccessible paths, so they can be replaced.
    pub selected: Vec<PathBuf>,
    pub accessible: usize,
    pub images: usize,
    /// Missing parts/entries, a damaged selection record, or a failed decode.
    pub incomplete: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Selection {
    version: u32,
    paths: Vec<PathBuf>,
    manifest_sha256: Option<String>,
}

impl Default for Selection {
    fn default() -> Self {
        Self {
            version: 1,
            paths: Vec::new(),
            manifest_sha256: None,
        }
    }
}

impl Selection {
    fn load(path: &Path) -> Result<Self> {
        let file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error.into()),
        };
        let meta = file.metadata()?;
        ensure!(
            meta.is_file() && meta.len() <= MAX_SELECTION_BYTES as u64,
            "HD ZIP selection record is too large"
        );
        let mut bytes = Vec::new();
        file.take(MAX_SELECTION_BYTES as u64 + 1)
            .read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() <= MAX_SELECTION_BYTES,
            "HD ZIP selection record is too large"
        );
        let record: Self = serde_json::from_slice(&bytes)?;
        ensure!(
            record.version == 1
                && record.paths.len() <= MAX_PARTS
                && record.paths.iter().all(|path| path.is_absolute())
                && record.paths.iter().collect::<HashSet<_>>().len() == record.paths.len()
                && if record.paths.is_empty() {
                    record.manifest_sha256.is_none()
                } else {
                    record.manifest_sha256.as_deref().is_some_and(valid_hash)
                },
            "Invalid HD ZIP selection record"
        );
        Ok(record)
    }

    fn save(&self, path: &Path) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(self)?;
        ensure!(
            bytes.len() <= MAX_SELECTION_BYTES,
            "HD ZIP selection record is too large"
        );
        clannad_remake::persistence::write_atomic(path, &bytes).context("无法保存高清资源包选择")
    }
}

pub(super) fn selection_path() -> Result<PathBuf> {
    Ok(clannad_remake::persistence::save_directory()?.join("hd-zip-selection.json"))
}

pub(super) struct Mount {
    pub selection: Selection,
    pub pack: Option<Arc<Pack>>,
    accessible: usize,
    record_error: bool,
}

impl Mount {
    #[cfg(any(target_os = "macos", test))]
    pub(super) fn empty() -> Self {
        Self {
            selection: Selection::default(),
            pack: None,
            accessible: 0,
            record_error: false,
        }
    }

    pub fn initial() -> Self {
        #[cfg(target_os = "macos")]
        {
            match selection_path().and_then(|path| Selection::load(&path)) {
                Ok(selection) if !selection.paths.is_empty() => return Self::restore(selection),
                Ok(_) => {}
                Err(error) => {
                    eprintln!("HD ZIP selection unavailable: {error}");
                    return Self {
                        selection: Selection::default(),
                        pack: None,
                        accessible: 0,
                        record_error: true,
                    };
                }
            }
        }
        Self::legacy()
    }

    pub fn legacy() -> Self {
        Self {
            selection: Selection::default(),
            pack: super::find_pack().map(Arc::new),
            accessible: 0,
            record_error: false,
        }
    }

    pub fn status(&self) -> ZipStatus {
        let selected = self.selection.paths.clone();
        let (images, incomplete) = if selected.is_empty() {
            (0, self.record_error)
        } else {
            (
                self.pack.as_ref().map_or(0, |pack| pack.entries.len()),
                selected.len() != self.accessible
                    || self.pack.as_ref().is_none_or(|pack| pack.incomplete()),
            )
        };
        ZipStatus {
            selected,
            accessible: self.accessible,
            images,
            incomplete,
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        self.selection.save(path)
    }

    #[cfg(any(target_os = "macos", test))]
    fn restore(selection: Selection) -> Self {
        // Retain inaccessible paths in the record; never write during restore.
        let mut collector = Collector::new(selection.manifest_sha256.clone());
        for path in &selection.paths {
            // The pinned digest prevents an unrelated ZIP at a replaced path
            // from silently joining the saved release.
            let _ = collector.add(path);
        }
        collector.mount(selection)
    }

    pub fn select(previous: &Selection, paths: Vec<PathBuf>, append: bool) -> Result<Self> {
        ensure!(
            !paths.is_empty() && paths.len() <= MAX_PARTS,
            "请选择 1 至 64 个本地高清 ZIP 包"
        );
        let mut required = Vec::new();
        let mut seen = HashSet::new();
        for path in paths {
            let path = path
                .canonicalize()
                .with_context(|| format!("无法访问高清 ZIP：{}", path.display()))?;
            if seen.insert(path.clone()) {
                required.push(path);
            }
        }
        let mut selected = required.clone();
        if append {
            for path in &previous.paths {
                if seen.insert(path.clone()) {
                    selected.push(path.clone());
                }
            }
        }
        ensure!(
            selected.len() <= MAX_PARTS,
            "最多可同时使用 64 个高清 ZIP 包"
        );
        // Supplement only the saved release. A different manifest can be
        // installed explicitly with Replace, not mixed with retained parts.
        let expected = if append {
            previous.manifest_sha256.clone()
        } else {
            None
        };
        let mut collector = Collector::new(expected);
        for path in &required {
            collector
                .add(path)
                .with_context(|| format!("无法导入高清 ZIP：{}", path.display()))?;
        }
        for path in &selected[required.len()..] {
            let _ = collector.add(path);
        }
        let selection = Selection {
            version: 1,
            paths: selected,
            manifest_sha256: collector.digest.clone(),
        };
        let next = collector.mount(selection);
        ensure!(next.pack.is_some(), "包内没有可用高清图片");
        Ok(next)
    }
}

struct Collector {
    digest: Option<String>,
    manifest: Option<Manifest>,
    members: Members,
    accessible: usize,
}

impl Collector {
    fn new(digest: Option<String>) -> Self {
        Self {
            digest,
            manifest: None,
            members: HashMap::new(),
            accessible: 0,
        }
    }

    // A part must have a matching bounded manifest and at least one referenced
    // usable member; malformed or missing individual images are never indexed.
    fn add(&mut self, path: &Path) -> Result<()> {
        ensure!(fs::metadata(path)?.is_file(), "请选择本地 ZIP 文件");
        let file = File::open(path)?;
        ensure!(file.metadata()?.is_file(), "请选择本地 ZIP 文件");
        let mut archive = Archive::new(file)?;
        let bytes = archive.read(&format!("{PREFIX}manifest.json"), MAX_MANIFEST_BYTES)?;
        let digest = format!("{:x}", Sha256::digest(&bytes));
        ensure!(
            self.digest
                .as_ref()
                .is_none_or(|expected| expected.eq_ignore_ascii_case(&digest)),
            "所选分包版本不一致，请选择同一版本或更换资源包"
        );
        let new_manifest = if self.manifest.is_none() {
            Some(Manifest::parse(&bytes)?)
        } else {
            None
        };
        let manifest = self.manifest.as_ref().or(new_manifest.as_ref()).unwrap();
        let mut present = HashSet::new();
        for id in manifest.source_map.values() {
            let Some(entry) = manifest
                .results
                .get(id)
                .filter(|entry| entry.usable(manifest.scale))
            else {
                continue;
            };
            let member = format!("{PREFIX}{}", entry.path.to_str().unwrap());
            if archive.size(&member).ok().flatten() == Some(entry.bytes) {
                present.insert(entry.path.clone());
            }
        }
        ensure!(!present.is_empty(), "包内没有可用高清图片");
        // Publish nothing from a part until validation succeeds.
        let archive = Arc::new(Mutex::new(archive));
        for path in present {
            self.members.entry(path).or_default().push(archive.clone());
        }
        self.digest = Some(digest);
        if self.manifest.is_none() {
            self.manifest = new_manifest;
        }
        self.accessible += 1;
        Ok(())
    }

    fn mount(self, selection: Selection) -> Mount {
        let pack = self
            .manifest
            .and_then(|manifest| Pack::from_manifest(manifest, Storage::Zip(self.members)).ok())
            .map(Arc::new);
        Mount {
            selection,
            pack,
            accessible: self.accessible,
            record_error: false,
        }
    }
}

pub(super) fn read_member(members: &Members, entry: &Entry) -> Result<Vec<u8>> {
    let candidates = members.get(&entry.path).context("高清图片缺失")?;
    let name = format!("{PREFIX}{}", entry.path.to_str().unwrap());
    let mut last_error = anyhow::anyhow!("高清图片不可用");
    for archive in candidates {
        let result = (|| {
            let bytes = archive
                .lock()
                .map_err(|_| anyhow::anyhow!("HD ZIP read lock poisoned"))?
                .read(&name, entry.bytes as usize)?;
            ensure!(
                bytes.len() as u64 == entry.bytes,
                "Wrong HD artwork file length"
            );
            ensure!(
                hash_matches(&bytes, &entry.sha256),
                "HD artwork hash mismatch"
            );
            Ok(bytes)
        })();
        match result {
            Ok(bytes) => return Ok(bytes),
            Err(error) => last_error = error,
        }
    }
    Err(last_error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageEncoder, codecs::webp::WebPEncoder};
    use serde_json::{Value, json};
    use std::{
        io::Write,
        sync::atomic::{AtomicU64, Ordering},
    };
    use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

    const STANDARD: &[u8] = b"synthetic standard bytes";

    struct Fixture {
        root: PathBuf,
        image: Vec<u8>,
        manifest: Value,
    }

    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let root = std::env::temp_dir().join(format!(
                "hd-zip-fixture-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root).unwrap();
            let mut image = Vec::new();
            WebPEncoder::new_lossless(&mut image)
                .write_image(&[17; 4 * 4 * 4], 4, 4, image::ExtendedColorType::Rgba8)
                .unwrap();
            let entry = |path: &str| {
                json!({
                    "path": path, "status": "ready", "lossless_verified": true,
                    "bytes": image.len(), "input_size": [1, 1], "size": [4, 4],
                    "input_sha256": format!("{:x}", Sha256::digest(STANDARD)),
                    "sha256": format!("{:x}", Sha256::digest(&image)),
                })
            };
            let manifest = json!({
                "format_version": 1, "pack_id": "clannad-art-animesharp-4x", "scale": 4,
                "source_map": {"assets/a.png": "a", "assets/alias.png": "a", "assets/b.png": "b"},
                "results": {"a": entry("a.webp"), "b": entry("dir/b.webp")}
            });
            Self {
                root,
                image,
                manifest,
            }
        }

        fn zip(&self, name: &str, manifest: &Value, members: &[(&str, &[u8])]) -> PathBuf {
            let path = self.root.join(name);
            let mut zip = ZipWriter::new(File::create(&path).unwrap());
            zip.start_file(
                format!("{PREFIX}manifest.json"),
                SimpleFileOptions::default().compression_method(CompressionMethod::Deflated),
            )
            .unwrap();
            zip.write_all(&serde_json::to_vec(manifest).unwrap())
                .unwrap();
            for (name, bytes) in members {
                zip.start_file(
                    format!("{PREFIX}{name}"),
                    SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
                )
                .unwrap();
                zip.write_all(bytes).unwrap();
            }
            zip.finish().unwrap();
            path.canonicalize().unwrap()
        }

        fn part_a(&self) -> PathBuf {
            self.zip("A 日本語.zip", &self.manifest, &[("a.webp", &self.image)])
        }

        fn part_b(&self) -> PathBuf {
            self.zip("B.zip", &self.manifest, &[("dir/b.webp", &self.image)])
        }

        fn record(&self) -> PathBuf {
            self.root.join("selection.json")
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn partial_and_multi_select_append_aliases_persist_and_restore() {
        let fixture = Fixture::new();
        let a = fixture.part_a();
        let b = fixture.part_b();
        let old = Mount::select(&Selection::default(), vec![a.clone(), a.clone()], false).unwrap();
        let status = old.status();
        assert_eq!(status.selected, vec![a.clone()]);
        assert_eq!(
            (status.accessible, status.images, status.incomplete),
            (1, 1, true)
        );
        let first = old.pack.as_ref().unwrap();
        assert_eq!(first.entry("assets/a.png"), first.entry("assets/alias.png"));
        assert!(first.entry("assets/b.png").is_none());

        let next = Mount::select(&old.selection, vec![b.clone()], true).unwrap();
        let status = next.status();
        assert_eq!(
            (
                status.selected.len(),
                status.accessible,
                status.images,
                status.incomplete
            ),
            (2, 2, 2, false)
        );
        let second = next.pack.as_ref().unwrap();
        assert!(!Arc::ptr_eq(first, second));
        assert!(first.entry("assets/b.png").is_none());
        let decoded = second
            .decode(second.entry("assets/b.png").unwrap(), STANDARD, 2)
            .unwrap();
        assert_eq!(decoded.dimensions(), (2, 2));

        next.save(&fixture.record()).unwrap();
        let record = Selection::load(&fixture.record()).unwrap();
        let restored = Mount::restore(record);
        assert_eq!(restored.status().selected, status.selected);
        assert!(!restored.status().incomplete);
        assert_eq!(restored.status().accessible, 2);
        // A restored mount reads the original archive; there is no extracted tree.
        assert_eq!(fs::read_dir(&fixture.root).unwrap().count(), 3);

        let both = Mount::select(&Selection::default(), vec![a, b], false).unwrap();
        assert_eq!(
            (
                both.status().accessible,
                both.status().images,
                both.status().incomplete
            ),
            (2, 2, false)
        );
    }

    #[test]
    fn revalidation_preserves_paths_and_partial_coverage_when_part_disappears_or_changes() {
        let fixture = Fixture::new();
        let a = fixture.part_a();
        let b = fixture.part_b();
        let selected =
            Mount::select(&Selection::default(), vec![a.clone(), b.clone()], false).unwrap();
        selected.save(&fixture.record()).unwrap();
        drop(selected);
        fs::remove_file(&a).unwrap();
        let restored = Mount::restore(Selection::load(&fixture.record()).unwrap());
        assert_eq!(
            (
                restored.status().selected.len(),
                restored.status().accessible,
                restored.status().images,
                restored.status().incomplete
            ),
            (2, 1, 1, true)
        );
        assert!(
            restored
                .pack
                .as_ref()
                .unwrap()
                .entry("assets/a.png")
                .is_none()
        );

        // Replace the remaining archive with a different release at the same path.
        drop(restored);
        let mut changed = fixture.manifest.clone();
        changed["release"] = json!("different");
        fixture.zip("B.zip", &changed, &[("dir/b.webp", &fixture.image)]);
        let missing = Mount::restore(Selection::load(&fixture.record()).unwrap());
        assert_eq!(
            (
                missing.status().selected.len(),
                missing.status().accessible,
                missing.status().images,
                missing.status().incomplete
            ),
            (2, 0, 0, true)
        );
        assert!(missing.pack.is_none());
        assert!(Mount::select(&missing.selection, vec![b.clone()], true).is_err());
        assert!(Mount::select(&missing.selection, vec![b], false).is_ok());

        Selection::default().save(&fixture.record()).unwrap();
        assert!(Selection::load(&fixture.record()).unwrap().paths.is_empty());
        assert_eq!(fs::read_dir(&fixture.root).unwrap().count(), 2);
    }

    #[test]
    fn bad_or_mixed_new_selection_cannot_replace_previous_mount_or_record() {
        let fixture = Fixture::new();
        let a = fixture.part_a();
        let old = Mount::select(&Selection::default(), vec![a.clone()], false).unwrap();
        old.save(&fixture.record()).unwrap();
        let previous_record = fs::read(fixture.record()).unwrap();

        let invalid = fixture.root.join("invalid.zip");
        fs::write(&invalid, b"not a ZIP").unwrap();
        let mut changed = fixture.manifest.clone();
        changed["release"] = json!("different");
        let other = fixture.zip("other.zip", &changed, &[("dir/b.webp", &fixture.image)]);
        for paths in [vec![invalid], vec![a.clone(), other.clone()], vec![]] {
            assert!(Mount::select(&old.selection, paths, false).is_err());
        }
        assert!(Mount::select(&old.selection, vec![other], true).is_err());
        assert_eq!(fs::read(fixture.record()).unwrap(), previous_record);
        assert_eq!(old.status().selected, vec![a]);
        assert!(
            old.pack
                .as_ref()
                .unwrap()
                .decode(
                    old.pack.as_ref().unwrap().entry("assets/a.png").unwrap(),
                    STANDARD,
                    4
                )
                .is_ok()
        );

        let next = Mount::select(&old.selection, vec![fixture.part_b()], true).unwrap();
        let bad_destination = fixture.root.join("directory-not-file");
        fs::create_dir(&bad_destination).unwrap();
        assert!(next.save(&bad_destination).is_err());
        assert_eq!(fs::read(fixture.record()).unwrap(), previous_record);
    }

    #[test]
    fn bad_payloads_or_stale_standard_fall_back_and_mark_incomplete() {
        let fixture = Fixture::new();
        let mut corrupt = fixture.image.clone();
        corrupt[0] ^= 1;
        let bad = fixture.zip(
            "bad.zip",
            &fixture.manifest,
            &[("a.webp", &corrupt), ("dir/b.webp", &fixture.image)],
        );
        let mount = Mount::select(&Selection::default(), vec![bad.clone()], false).unwrap();
        let pack = mount.pack.as_ref().unwrap();
        let a = pack.entry("assets/a.png").unwrap();
        let b = pack.entry("assets/b.png").unwrap();
        assert!(!mount.status().incomplete);
        assert!(pack.decode(a, STANDARD, 4).is_err());
        assert!(mount.status().incomplete);
        assert!(pack.decode(b, STANDARD, 4).is_ok());
        let good = fixture.part_a();
        let duplicate = Mount::select(&Selection::default(), vec![bad, good], false).unwrap();
        let fallback = duplicate.pack.as_ref().unwrap();
        assert!(
            fallback
                .decode(fallback.entry("assets/a.png").unwrap(), STANDARD, 4)
                .is_ok()
        );
        assert!(!duplicate.status().incomplete);
        assert!(
            fallback
                .decode(fallback.entry("assets/b.png").unwrap(), b"stale", 4)
                .is_err()
        );
        assert!(duplicate.status().incomplete);
    }

    #[test]
    fn rejects_invalid_manifest_paths_and_missing_or_wrong_length_members() {
        let fixture = Fixture::new();
        let mut bad_paths = fixture.manifest.clone();
        bad_paths["results"]["a"]["path"] = json!("../outside.webp");
        let traversal = fixture.zip(
            "traversal.zip",
            &bad_paths,
            &[("../outside.webp", &fixture.image)],
        );
        let wrong_length = fixture.zip("wrong.zip", &fixture.manifest, &[("a.webp", b"short")]);
        let wrong_prefix = fixture.zip(
            "prefix.zip",
            &fixture.manifest,
            &[("assets/a.webp", &fixture.image)],
        );
        for path in [traversal, wrong_length, wrong_prefix] {
            assert!(Mount::select(&Selection::default(), vec![path], false).is_err());
        }
        assert_eq!(fs::read_dir(&fixture.root).unwrap().count(), 3);
    }
}
