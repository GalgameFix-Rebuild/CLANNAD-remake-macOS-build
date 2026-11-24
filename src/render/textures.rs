//! Upload only artwork used by the current frame; keep a small GPU cache.
use anyhow::{Result, ensure};
use std::{borrow::Cow, collections::HashSet};
use wgpu::util::DeviceExt;

pub(super) struct TextureCache {
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    bytes: Vec<Option<&'static [u8]>>,
    groups: Vec<Option<wgpu::BindGroup>>,
    last_used: Vec<u64>,
    frame: u64,
}

impl TextureCache {
    pub fn new(
        layout: wgpu::BindGroupLayout,
        sampler: wgpu::Sampler,
        bytes: Vec<Option<&'static [u8]>>,
    ) -> Self {
        let count = bytes.len();
        Self {
            layout,
            sampler,
            bytes,
            groups: (0..count).map(|_| None).collect(),
            last_used: vec![0; count],
            frame: 0,
        }
    }
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        indices: impl Iterator<Item = usize>,
    ) -> Result<()> {
        self.frame += 1;
        let used: HashSet<_> = indices.collect();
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
            } else if (clannad_remake::credits::texture_start()..clannad_remake::credits::texture_start()+clannad_remake::credits::PHOTO_COUNT).contains(&index) {
                Cow::Owned(clannad_remake::credits::photo_image(index-clannad_remake::credits::texture_start())?)
            } else if let Some(bytes) = self.bytes[index] {
                Cow::Owned(image::load_from_memory(bytes)?.to_rgba8())
            } else {
                Cow::Owned(image::RgbaImage::from_pixel(
                    1,
                    1,
                    image::Rgba([255, 255, 255, 255]),
                ))
            };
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
            self.groups[index] = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("cached artwork"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            }));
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
    pub fn get(&self, index: usize) -> &wgpu::BindGroup {
        self.groups[index]
            .as_ref()
            .expect("current frame texture uploaded")
    }
}
