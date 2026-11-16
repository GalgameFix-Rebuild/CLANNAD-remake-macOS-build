//! Blur the composed scene once, leaving menu text and artwork sharp.
use wgpu::util::DeviceExt;

struct Targets {
    size: [u32; 2],
    views: [wgpu::TextureView; 4],
    groups: [wgpu::BindGroup; 4],
}
pub(super) struct Frost {
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniforms: [wgpu::Buffer; 2],
    blur_pipeline: wgpu::RenderPipeline,
    copy_pipeline: wgpu::RenderPipeline,
    downsample_pipeline: wgpu::RenderPipeline,
    format: wgpu::TextureFormat,
    targets: Option<Targets>,
}
impl Frost {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("menu frost layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("menu frost shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("frost.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = |entry| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("menu frost"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vertex_main"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        Self {
            blur_pipeline: pipeline("blur"),
            copy_pipeline: pipeline("copy"),
            downsample_pipeline: pipeline("downsample"),
            layout,
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            uniforms: std::array::from_fn(|_| {
                device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("frost direction"),
                    contents: bytemuck::cast_slice(&[0f32; 4]),
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                })
            }),
            format,
            targets: None,
        }
    }
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        radius: f32,
        amount: f32,
    ) {
        if self
            .targets
            .as_ref()
            .is_none_or(|t| t.size != [width, height])
        {
            let views = std::array::from_fn(|i| {
                device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some("frozen scene buffer"),
                        size: wgpu::Extent3d {
                            width: if i == 0 { width } else { width.div_ceil(4) },
                            height: if i == 0 { height } else { height.div_ceil(4) },
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: self.format,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                            | wgpu::TextureUsages::TEXTURE_BINDING,
                        view_formats: &[],
                    })
                    .create_view(&Default::default())
            });
            let groups = std::array::from_fn(|i| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: &self.layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(&views[i]),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: wgpu::BindingResource::TextureView(&views[0]),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&self.sampler),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: self.uniforms[usize::from(i == 2)].as_entire_binding(),
                        },
                    ],
                })
            });
            self.targets = Some(Targets {
                size: [width, height],
                views,
                groups,
            });
        }
        // Gaussian paired taps span about three standard deviations.
        queue.write_buffer(
            &self.uniforms[0],
            0,
            bytemuck::cast_slice(&[radius / width as f32, 0., 0., amount]),
        );
        queue.write_buffer(
            &self.uniforms[1],
            0,
            bytemuck::cast_slice(&[0., radius / height as f32, 0., amount]),
        );
    }
    pub fn scene_view(&self) -> &wgpu::TextureView {
        &self.targets.as_ref().unwrap().views[0]
    }
    pub fn blur(&self, encoder: &mut wgpu::CommandEncoder) {
        let targets = self.targets.as_ref().unwrap();
        // Prefilter at quarter resolution, then run two small Gaussian pairs.
        // This avoids the separated copies produced by widely spaced full-size taps.
        for (source, target, downsample) in [
            (0, 1, true),
            (1, 2, false),
            (2, 3, false),
            (3, 2, false),
            (2, 3, false),
        ] {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("separable scene frost"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &targets.views[target],
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(if downsample {
                &self.downsample_pipeline
            } else {
                &self.blur_pipeline
            });
            pass.set_bind_group(0, &targets.groups[source], &[]);
            pass.draw(0..3, 0..1);
        }
    }
    pub fn composite(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&self.copy_pipeline);
        pass.set_bind_group(0, &self.targets.as_ref().unwrap().groups[3], &[]);
        pass.draw(0..3, 0..1);
    }
}
