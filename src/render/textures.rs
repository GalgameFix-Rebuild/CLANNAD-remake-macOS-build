//! Upload only artwork used by the current frame; keep a small GPU cache.
use super::{
    PresentedArtwork, Quad, hd_art,
    original_art::{Key, Pack},
};
use anyhow::{Result, ensure};
use clannad_remake::{asset_data::AssetData, assets::decode_image};
use image::RgbaImage;
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
    sync::{Arc, mpsc},
};
use wgpu::util::DeviceExt;
mod thumbnails;

const HD_CACHE_BYTES: u64 = 256 * 1024 * 1024;
const HD_PENDING_LIMIT: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct HdKey {
    entry: usize,
    edge: u32,
}

struct HdRequest {
    key: HdKey,
    standard: AssetData,
}

struct HdTexture {
    group: wgpu::BindGroup,
    scale: u32,
    bytes: u64,
    last_used: u64,
}

struct HdCache {
    pack: Arc<hd_art::Pack>,
    entries: Vec<Option<usize>>,
    requests: mpsc::Sender<HdRequest>,
    results: mpsc::Receiver<(HdKey, Result<RgbaImage>)>,
    pending: HashSet<HdKey>,
    unavailable: HashSet<usize>,
    textures: HashMap<HdKey, HdTexture>,
    edge: u32,
}

impl HdCache {
    fn new(pack: Arc<hd_art::Pack>, sources: &[Option<&str>]) -> Option<Self> {
        let (requests, work) = mpsc::channel::<HdRequest>();
        let (completed, results) = mpsc::channel();
        let worker_pack = pack.clone();
        std::thread::Builder::new()
            .name("hd-artwork".into())
            .spawn(move || {
                while let Ok(HdRequest { key, standard }) = work.recv() {
                    let result = (|| -> Result<RgbaImage> {
                        let bytes = standard.load()?;
                        worker_pack.decode(key.entry, bytes.as_ref(), key.edge)
                    })();
                    if result.is_err() {
                        worker_pack.mark_incomplete();
                    }
                    if completed.send((key, result)).is_err() {
                        break;
                    }
                }
            })
            .ok()?;
        Some(Self {
            entries: sources
                .iter()
                .map(|source| source.and_then(|path| pack.entry(path)))
                .collect(),
            pack,
            requests,
            results,
            pending: HashSet::new(),
            unavailable: HashSet::new(),
            textures: HashMap::new(),
            edge: 0,
        })
    }

    fn key(&self, quad: &Quad) -> Option<HdKey> {
        if self.edge == 0 || quad.original.is_some() || quad.standard_art || quad.thumbnail {
            return None;
        }
        Some(HdKey {
            entry: self.entries.get(quad.texture).copied().flatten()?,
            edge: self.edge,
        })
    }

    fn trim(&mut self, active: &HashSet<HdKey>) {
        let mut resident: u64 = self.textures.values().map(|texture| texture.bytes).sum();
        if resident <= HD_CACHE_BYTES {
            return;
        }
        let mut candidates = self
            .textures
            .iter()
            .map(|(&key, texture)| (active.contains(&key), texture.last_used, key))
            .collect::<Vec<_>>();
        candidates.sort_unstable_by_key(|&(active, last_used, _)| (active, last_used));
        for (_, _, key) in candidates {
            resident -= self.textures.remove(&key).unwrap().bytes;
            if resident <= HD_CACHE_BYTES {
                break;
            }
        }
    }
}

pub(super) struct TextureCache {
    original_pack: Option<Arc<Pack>>,
    originals: HashMap<Key, (wgpu::BindGroup, usize, u64)>,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    bytes: Vec<Option<AssetData>>,
    artwork_paths: Vec<Option<&'static str>>,
    groups: Vec<Option<wgpu::BindGroup>>,
    last_used: Vec<u64>,
    frame: u64,
    hd: Option<HdCache>,
    thumbnails: thumbnails::Cache,
}

impl TextureCache {
    pub fn new(
        layout: wgpu::BindGroupLayout,
        sampler: wgpu::Sampler,
        bytes: Vec<Option<AssetData>>,
        sources: Vec<Option<&'static str>>,
    ) -> Result<Self> {
        let count = bytes.len();
        Ok(Self {
            layout,
            sampler,
            bytes,
            hd: hd_art::installed().and_then(|pack| HdCache::new(pack, &sources)),
            artwork_paths: sources,
            original_pack: None,
            originals: HashMap::new(),
            groups: (0..count).map(|_| None).collect(),
            last_used: vec![0; count],
            frame: 0,
            thumbnails: thumbnails::Cache::new()?,
        })
    }
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        quads: &[Quad],
        original_pack: Option<&Arc<Pack>>,
        hd_enabled: bool,
        scale: f32,
    ) -> Result<()> {
        self.frame += 1;
        // A new selection is an immutable generation. Dropping the old cache
        // also disconnects its worker; late results cannot cross generations.
        let installed = hd_art::installed();
        if match (&self.hd, &installed) {
            (Some(cache), Some(pack)) => !Arc::ptr_eq(&cache.pack, pack),
            (None, None) => false,
            _ => true,
        } {
            self.hd = installed.and_then(|pack| HdCache::new(pack, &self.artwork_paths));
        }
        self.prepare_originals(device, queue, quads, original_pack);
        self.thumbnails.prepare(device, queue, &self.layout, &self.sampler, quads, &self.bytes, self.frame);
        if let Some(hd) = &mut self.hd {
            // Choose a sampling size for the current viewport. Decode one source
            // at a time off the render thread while the bundled art remains visible.
            let desired = super::W * scale * 1.25;
            hd.edge = if hd_enabled {
                // Pack sources can be up to 2048 px before upscaling.
                [2160, 2880, 4096]
                    .into_iter()
                    .find(|&edge| edge as f32 >= desired)
                    .unwrap_or(4096)
                    .min(device.limits().max_texture_dimension_2d)
            } else {
                0
            };
            hd.textures.retain(|key, _| key.edge == hd.edge);
            let active = quads
                .iter()
                .filter_map(|quad| hd.key(quad))
                .collect::<HashSet<_>>();
            while let Ok((key, result)) = hd.results.try_recv() {
                hd.pending.remove(&key);
                match result {
                    Ok(image) if active.contains(&key) => {
                        #[cfg(debug_assertions)]
                        eprintln!(
                            "HD artwork: {} ({}x{})",
                            hd.pack.path(key.entry).display(),
                            image.width(),
                            image.height()
                        );
                        hd.textures.insert(
                            key,
                            HdTexture {
                                bytes: u64::from(image.width()) * u64::from(image.height()) * 4,
                                group: upload(device, queue, &self.layout, &self.sampler, &image),
                                scale: hd.pack.scale(key.entry),
                                last_used: self.frame,
                            },
                        );
                    }
                    Ok(_) => {}
                    Err(error) => {
                        #[cfg(debug_assertions)]
                        eprintln!(
                            "HD fallback: {}: {error}",
                            hd.pack.path(key.entry).display()
                        );
                        let _ = error;
                        hd.unavailable.insert(key.entry);
                    }
                }
            }
            hd.trim(&active);
            for quad in quads {
                let Some(key) = hd.key(quad) else { continue };
                if let Some(texture) = hd.textures.get_mut(&key) {
                    texture.last_used = self.frame;
                } else if hd.pending.len() < HD_PENDING_LIMIT
                    && !hd.unavailable.contains(&key.entry)
                    && let Some(standard) = self.bytes[quad.texture]
                    && hd.pending.insert(key)
                {
                    if hd.requests.send(HdRequest { key, standard }).is_err() {
                        hd.pending.remove(&key);
                        hd.unavailable.insert(key.entry);
                    }
                }
            }
        }
        let used: HashSet<_> = quads
            .iter()
            .filter(|quad| {
                !quad.thumbnail
                    && self.hd_texture(quad).is_none()
                    && quad
                        .original
                        .is_none_or(|k| !self.originals.contains_key(&k))
            })
            .map(|quad| quad.texture)
            .collect();
        for &index in &used {
            ensure!(
                index < self.bytes.len(),
                "Invalid artwork texture index {index}"
            );
            self.last_used[index] = self.frame;
            if self.groups[index].is_some() {
                continue;
            }
            let image = if index == super::TITLE_LETTERS_TEXTURE {
                Cow::Borrowed(&crate::title_lettering::ATLAS.image)
            } else if (super::TIMELINE_NAV_TEXTURE..super::TIMELINE_NAV_TEXTURE+3).contains(&index) {
                Cow::Owned(crate::ui::timeline_navigation_texture(index-super::TIMELINE_NAV_TEXTURE))
            } else if (clannad_remake::credits::texture_start()
                ..clannad_remake::credits::texture_start() + clannad_remake::credits::PHOTO_COUNT)
                .contains(&index)
            {
                Cow::Owned(clannad_remake::credits::photo_image(
                    index - clannad_remake::credits::texture_start(),
                )?)
            } else if let Some(bytes) = self.bytes[index] {
                Cow::Owned(decode_image(bytes)?.into_rgba8())
            } else {
                Cow::Owned(image::RgbaImage::from_pixel(
                    1,
                    1,
                    image::Rgba([255, 255, 255, 255]),
                ))
            };
            self.groups[index] = Some(upload(device, queue, &self.layout, &self.sampler, &image));
        }
        let mut resident = self.groups.iter().filter(|g| g.is_some()).count();
        let limit = 24.max(used.len());
        if resident > limit {
            let mut candidates: Vec<_> = self
                .groups
                .iter()
                .enumerate()
                .filter(|(i, g)| g.is_some() && !used.contains(i))
                .map(|(i, _)| (self.last_used[i], i))
                .collect();
            candidates.sort_unstable();
            for (_, index) in candidates {
                self.groups[index] = None;
                resident -= 1;
                if resident <= limit {
                    break;
                }
            }
        }
        Ok(())
    }
    fn prepare_originals(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        quads: &[Quad],
        original_pack: Option<&Arc<Pack>>,
    ) {
        if let Some(pack) = original_pack {
            if self
                .original_pack
                .as_ref()
                .is_none_or(|old| !Arc::ptr_eq(old, pack))
            {
                self.originals.clear();
                self.original_pack = Some(pack.clone());
            }
            let active: HashSet<_> = quads.iter().filter_map(|q| q.original).collect();
            for &key in &active {
                if let Some((_, _, used)) = self.originals.get_mut(&key) {
                    *used = self.frame;
                    continue;
                }
                match pack.decode(key) {
                    Ok(image) => {
                        let group = upload(device, queue, &self.layout, &self.sampler, &image);
                        self.originals
                            .insert(key, (group, image.as_raw().len(), self.frame));
                    }
                    Err(error) => {
                        pack.failure
                            .lock()
                            .unwrap()
                            .get_or_insert_with(|| format!("{error:#}"));
                    }
                }
            }
            let mut bytes: usize = self.originals.values().map(|v| v.1).sum();
            if bytes > 64 << 20 {
                let mut old: Vec<_> = self
                    .originals
                    .iter()
                    .filter(|(k, _)| !active.contains(k))
                    .map(|(&k, v)| (k, v.2))
                    .collect();
                old.sort_by_key(|item| item.1);
                for (key, _) in old {
                    bytes -= self.originals.remove(&key).unwrap().1;
                    if bytes <= 64 << 20 {
                        break;
                    }
                }
            }
        } else {
            self.original_pack = None;
            self.originals.clear();
        }
    }
    fn hd_texture(&self, quad: &Quad) -> Option<&HdTexture> {
        let hd = self.hd.as_ref()?;
        hd.textures.get(&hd.key(quad)?)
    }
    pub fn get(&self, quad: &Quad, presented: &mut Vec<PresentedArtwork>) -> &wgpu::BindGroup {
        let hd = self.hd_texture(quad);
        if (quad.tint[3] > 0. || quad.bottom_tint[3] > 0.)
            && (!quad.thumbnail || self.thumbnails.ready(quad.texture))
            && let Some(&Some(path)) = self.artwork_paths.get(quad.texture)
        {
            let variant = if quad
                .original
                .is_some_and(|k| self.originals.contains_key(&k))
            {
                "original"
            } else {
                match hd {
                    Some(texture) if texture.scale == 4 => "4x",
                    Some(_) => "1x-pack",
                    None => "standard",
                }
            };
            let artwork = PresentedArtwork { path, variant };
            if !presented.contains(&artwork) {
                presented.push(artwork);
            }
        }
        if let Some((group, _, _)) = quad.original.and_then(|k| self.originals.get(&k)) {
            return group;
        }
        if quad.thumbnail {
            return self.thumbnails.get(quad.texture);
        }
        hd.map(|texture| &texture.group).unwrap_or_else(|| {
            self.groups[quad.texture]
                .as_ref()
                .expect("current frame texture uploaded")
        })
    }
}

fn upload(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    image: &RgbaImage,
) -> wgpu::BindGroup {
    let (width, height) = image.dimensions();
    let texture = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: Some("current artwork"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        image.as_raw(),
    );
    let view = texture.create_view(&Default::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("cached artwork"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}
