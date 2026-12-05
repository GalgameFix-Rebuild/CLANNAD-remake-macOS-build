//! Compact timeline previews have their own bounded, asynchronous image cache.
use super::{Quad, upload};
use anyhow::{Context, Result};
use clannad_remake::{asset_data::AssetData, assets::decode_image};
use image::RgbaImage;
use std::{
    collections::{HashMap, HashSet},
    sync::mpsc,
};

const EDGE: u32 = 384;
const CACHE_BYTES: u64 = 32 * 1024 * 1024;
const PENDING_LIMIT: usize = 2;

struct Request {
    index: usize,
    bytes: AssetData,
}

struct Texture {
    group: wgpu::BindGroup,
    bytes: u64,
    last_used: u64,
}

pub(super) struct Cache {
    requests: mpsc::SyncSender<Request>,
    results: mpsc::Receiver<(usize, Result<RgbaImage>)>,
    pending: HashSet<usize>,
    unavailable: HashSet<usize>,
    textures: HashMap<usize, Texture>,
    placeholder: Option<wgpu::BindGroup>,
}

fn thumbnail(image: image::DynamicImage) -> RgbaImage {
    image.thumbnail(EDGE, EDGE).to_rgba8()
}

fn decode(bytes: AssetData) -> Result<RgbaImage> {
    Ok(thumbnail(decode_image(bytes)?))
}

impl Cache {
    pub fn new() -> Result<Self> {
        let (requests, work) = mpsc::sync_channel::<Request>(PENDING_LIMIT);
        let (completed, results) = mpsc::channel();
        std::thread::Builder::new()
            .name("timeline-thumbnails".into())
            .spawn(move || {
                while let Ok(Request { index, bytes }) = work.recv() {
                    if completed.send((index, decode(bytes))).is_err() {
                        break;
                    }
                }
            })
            .context("start timeline thumbnail decoder")?;
        Ok(Self {
            requests,
            results,
            pending: HashSet::new(),
            unavailable: HashSet::new(),
            textures: HashMap::new(),
            placeholder: None,
        })
    }

    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        quads: &[Quad],
        bytes: &[Option<AssetData>],
        frame: u64,
    ) {
        let active: HashSet<_> = quads
            .iter()
            .filter(|q| q.thumbnail)
            .map(|q| q.texture)
            .collect();
        if !active.is_empty() && self.placeholder.is_none() {
            self.placeholder = Some(upload(
                device,
                queue,
                layout,
                sampler,
                &RgbaImage::new(1, 1),
            ));
        }
        while let Ok((index, result)) = self.results.try_recv() {
            self.pending.remove(&index);
            match result {
                Ok(image) => {
                    self.textures.insert(
                        index,
                        Texture {
                            bytes: u64::from(image.width()) * u64::from(image.height()) * 4,
                            group: upload(device, queue, layout, sampler, &image),
                            last_used: frame,
                        },
                    );
                }
                Err(error) => {
                    #[cfg(debug_assertions)]
                    eprintln!("Timeline thumbnail {index}: {error}");
                    let _ = error;
                    self.unavailable.insert(index);
                }
            }
        }
        for index in &active {
            if let Some(texture) = self.textures.get_mut(index) {
                texture.last_used = frame;
            }
        }
        let mut resident: u64 = self.textures.values().map(|t| t.bytes).sum();
        if resident > CACHE_BYTES {
            let mut old: Vec<_> = self
                .textures
                .iter()
                .filter(|(i, _)| !active.contains(*i))
                .map(|(&i, t)| (t.last_used, i))
                .collect();
            old.sort_unstable();
            for (_, index) in old {
                resident -= self.textures.remove(&index).unwrap().bytes;
                if resident <= CACHE_BYTES {
                    break;
                }
            }
        }
        // At most two decodes can be in flight, including completed results.
        // Every frame picks from what is visible now, without an offscreen backlog.
        for quad in quads.iter().filter(|q| q.thumbnail) {
            let index = quad.texture;
            if self.pending.len() >= PENDING_LIMIT {
                break;
            }
            if self.textures.contains_key(&index)
                || self.pending.contains(&index)
                || self.unavailable.contains(&index)
            {
                continue;
            }
            let Some(Some(bytes)) = bytes.get(index).copied() else {
                continue;
            };
            match self.requests.try_send(Request { index, bytes }) {
                Ok(()) => {
                    self.pending.insert(index);
                }
                Err(mpsc::TrySendError::Full(_)) => break,
                Err(mpsc::TrySendError::Disconnected(_)) => {
                    self.unavailable.insert(index);
                }
            }
        }
    }

    pub fn ready(&self, index: usize) -> bool {
        self.textures.contains_key(&index)
    }

    pub fn get(&self, index: usize) -> &wgpu::BindGroup {
        self.textures
            .get(&index)
            .map(|t| &t.group)
            .or(self.placeholder.as_ref())
            .expect("prepared timeline preview")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageFormat, Rgba};
    use std::{io::Cursor, time::Duration};

    fn png() -> Vec<u8> {
        let image = RgbaImage::from_pixel(900, 450, Rgba([40, 80, 120, 128]));
        let mut bytes = Cursor::new(Vec::new());
        DynamicImage::ImageRgba8(image)
            .write_to(&mut bytes, ImageFormat::Png)
            .unwrap();
        bytes.into_inner()
    }

    #[test]
    fn preview_preserves_aspect_ratio_and_transparency() {
        let image = thumbnail(image::load_from_memory(&png()).unwrap());
        assert_eq!(image.dimensions(), (384, 192));
        assert_eq!(image.get_pixel(100, 100), &Rgba([40, 80, 120, 128]));
    }

    #[test]
    fn worker_decodes_and_reports_failures_without_loading_the_render_thread() {
        let cache = Cache::new().unwrap();
        // Render-side requests send descriptors; the worker owns the pixel allocation.
        assert!(
            cache
                .requests
                .try_send(Request {
                    index: 7,
                    bytes: AssetData::Embedded(include_bytes!("../../../assets/art/opening-v3/sky.png"))
                })
                .is_ok()
        );
        let (index, image) = cache.results.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(index, 7);
        assert!(image.unwrap().width() <= EDGE);
        assert!(
            cache
                .requests
                .try_send(Request {
                    index: 9,
                    bytes: AssetData::Embedded(b"invalid image")
                })
                .is_ok()
        );
        let (index, image) = cache.results.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(index, 9);
        assert!(image.is_err());
    }
}
