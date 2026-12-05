//! Player-owned artwork, indexed once and decoded only when a shot uses it.
mod g00;

use anyhow::{Context, Result, bail, ensure};
use image::RgbaImage;
use std::{
    borrow::Cow,
    collections::HashMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::OnceLock,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Key {
    file: usize,
    cut: usize,
    face: Option<usize>,
}

struct File {
    path: PathBuf,
    size: OnceLock<Option<[usize; 2]>>,
}

pub(crate) struct Pack {
    pub failure: std::sync::Mutex<Option<String>>,
    by_name: HashMap<String, usize>,
    files: Vec<File>,
}

impl Pack {
    pub fn open(root: &Path) -> Result<Self> {
        let mut files = Vec::new();
        let mut by_name = HashMap::new();
        let mut dirs = vec![root.to_path_buf()];
        let mut visited = 0;
        while let Some(dir) = dirs.pop() {
            visited += 1;
            ensure!(visited <= 8192, "请选择《CLANNAD》的安装目录");
            for entry in fs::read_dir(&dir)? {
                let entry = entry?;
                let path = entry.path();
                let kind = entry.file_type()?;
                if kind.is_dir() {
                    dirs.push(path);
                } else if kind.is_file()
                    && path
                        .extension()
                        .is_some_and(|s| s.eq_ignore_ascii_case("g00"))
                {
                    let name = path
                        .file_stem()
                        .unwrap()
                        .to_string_lossy()
                        .to_ascii_uppercase();
                    ensure!(
                        by_name.insert(name.clone(), files.len()).is_none(),
                        "检测到多份 {name}，请选择单份原版游戏目录"
                    );
                    files.push(File {
                        path,
                        size: OnceLock::new(),
                    });
                }
            }
        }
        ensure!(
            by_name.contains_key("BG011") && by_name.contains_key("FGNG01A"),
            "所选目录缺少原版美术，请选择完整的原版游戏目录"
        );
        Ok(Self {
            files,
            by_name,
            failure: Default::default(),
        })
    }

    pub fn key(&self, id: &str) -> Option<Key> {
        let name = if id.bytes().any(|b| b.is_ascii_lowercase()) {
            Cow::Owned(id.to_ascii_uppercase())
        } else {
            Cow::Borrowed(id)
        };
        let id = name.as_ref();
        if let Some(&file) = self.by_name.get(id) {
            return Some(Key {
                file,
                cut: 0,
                face: None,
            });
        }
        let mut cut = 0;
        let mut face = None;
        let name = if let Some(n) = id.strip_prefix("CGSH23F") {
            face = Some(n.parse().ok()?);
            "CGSH23"
        } else if let Some(base) = id.strip_suffix("_WINDOW_RIGHT") {
            base
        } else if id.starts_with("SR_")
            && let Some((base, n)) = id.rsplit_once('_')
            && let Ok(part) = n.parse()
        {
            cut = part;
            base
        } else {
            id
        };
        Some(Key {
            file: *self.by_name.get(name)?,
            cut,
            face,
        })
    }

    pub fn picture(&self, id: &str) -> Option<(Key, [f32; 2])> {
        let result = self
            .key(id)
            .and_then(|key| self.size(key).map(|size| (key, size)));
        if result.is_none() {
            self.failure
                .lock()
                .unwrap()
                .get_or_insert_with(|| format!("缺少或无法读取 {id}.g00"));
        }
        result
    }

    pub fn pattern(&self, id: &str, cut: usize) -> Option<Key> {
        Some(Key {
            cut,
            ..self.key(id)?
        })
    }

    pub fn size(&self, key: Key) -> Option<[f32; 2]> {
        let file = self.files.get(key.file)?;
        file.size
            .get_or_init(|| {
                let mut header = [0u8; 5];
                fs::File::open(&file.path)
                    .ok()?
                    .read_exact(&mut header)
                    .ok()?;
                g00::size(&header).ok()
            })
            .map(|s| s.map(|v| v as f32))
    }

    fn layer(&self, file: usize, cut: usize) -> Result<RgbaImage> {
        let path = &self.files.get(file).context("原版图片索引已失效")?.path;
        let mut bytes = Vec::new();
        let mut stream = fs::File::open(path)?.take((128 << 20) + 1);
        stream.read_to_end(&mut bytes)?;
        ensure!(bytes.len() <= 128 << 20, "原版图片过大");
        g00::decode(&bytes, cut).with_context(|| format!("无法读取原画 {}", path.display()))
    }

    pub fn decode(&self, key: Key) -> Result<RgbaImage> {
        let mut image = self.layer(key.file, key.cut)?;
        if let Some(cut) = key.face {
            let Some(&file) = self.by_name.get("SSHREN10") else {
                bail!("缺少春原表情图 SSHREN10")
            };
            let face = self.layer(file, cut)?;
            // seen9077 creates the facial overlay at this position on CGSH23's original canvas.
            image::imageops::overlay(&mut image, &face, 488, 222);
        }
        Ok(image)
    }
}

/// Fit the entire source into a viewport; use the same scale on both axes.
pub(crate) fn fit([x, y, w, h]: super::Rect, [iw, ih]: [f32; 2]) -> super::Rect {
    let scale = (w / iw).min(h / ih);
    [
        x + (w - iw * scale) * 0.5,
        y + (h - ih * scale) * 0.5,
        iw * scale,
        ih * scale,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbered_resources_and_numbered_layers_keep_distinct_identities() {
        let names = [
            "SR_ALS_1",
            "SR_ALS_NAME",
            "CGSH23",
            "CGNG13Z",
            "BG107N",
            "BG007N1",
        ];
        let pack = Pack {
            files: Vec::new(),
            by_name: names
                .iter()
                .enumerate()
                .map(|(i, id)| (id.to_string(), i))
                .collect(),
            failure: Default::default(),
        };
        let named = pack.key("sr_als_1").unwrap();
        assert_eq!((named.file, named.cut), (0, 0));
        let layer = pack.key("SR_ALS_NAME_2").unwrap();
        assert_eq!((layer.file, layer.cut), (1, 2));
        assert_eq!(pack.key("CGSH23F3").unwrap().face, Some(3));
        assert_eq!(pack.key("CGNG13Z_WINDOW_RIGHT"), pack.key("CGNG13Z"));
        assert_ne!(pack.key("BG107N"), pack.key("BG007N1"));
    }
}
