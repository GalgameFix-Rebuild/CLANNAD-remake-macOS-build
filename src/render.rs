use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable};
use clannad_remake::story::Scene;
use glyphon::cosmic_text::Align;
use glyphon::{
    Attrs, Buffer, Cache, Color, Family, FontSystem, Metrics, Resolution, Shaping, SwashCache,
    TextArea, TextAtlas, TextBounds, TextRenderer, Viewport, Weight,
};
use std::{collections::HashMap, sync::Arc};
use wgpu::util::DeviceExt;
use winit::{event_loop::ActiveEventLoop, window::Window};

pub const W: f32 = 1280.;
pub const H: f32 = 720.;
pub const KEY_PRESENTED_TEXTURE: usize = 10;
pub const KEY_PRESENTED_ASSET: &str = "assets/branding/key-presented.png";
pub const KEY_PRESENTED_SIZE: [f32; 2] = [480., 141.];
pub const TITLE_BACKGROUND_TEXTURE: usize = 11;
pub const TITLE_WORDMARK_TEXTURE: usize = 12;
pub const TITLE_RUBY_TEXTURE: usize = 13;
pub const TITLE_COPYRIGHT_TEXTURE: usize = 14;
pub const TITLE_BACKGROUND_ASSET: &str = "assets/art/title-v1/grove.png";
pub type Rect = [f32; 4];

pub fn scene_texture(scene: Scene) -> usize {
    match scene {
        Scene::Black | Scene::White | Scene::Chapter => 0,
        Scene::Hill => 1,
        Scene::Snow => 2,
        Scene::Road => 3,
        Scene::Gate => 4,
        Scene::Sky => 5,
        Scene::NagisaA => 6,
        Scene::NagisaB => 7,
        Scene::NagisaC => 8,
        Scene::NagisaD => 9,
        Scene::NagisaE => 15,
        Scene::Uphill => 16,
    }
}
pub struct Quad {
    pub rect: Rect,
    pub texture: usize,
    pub tint: [f32; 4],
    pub bottom_tint: [f32; 4],
    pub additive: bool,
    pub shape: f32,
}
pub struct Text {
    pub id: String,
    pub value: String,
    pub rect: Rect,
    pub size: f32,
    pub color: [u8; 4],
    pub style: TextStyle,
}
#[derive(Clone, Copy)]
pub struct TextStyle {
    pub weight: Weight,
    pub centered: bool,
    pub tracking: f32,
    pub scale: f32,
    /// Color and radius in logical pixels. The fill is drawn after the outline.
    pub outline: Option<([u8; 4], f32)>,
}
impl Default for TextStyle {
    fn default() -> Self {
        Self {
            weight: Weight::NORMAL,
            centered: false,
            tracking: 0.,
            scale: 1.,
            outline: None,
        }
    }
}
#[derive(Default)]
pub struct Frame {
    pub quads: Vec<Quad>,
    pub text: Vec<Text>,
}
impl Frame {
    pub fn rect(&mut self, rect: Rect, tint: [f32; 4]) {
        self.quads.push(Quad {
            rect,
            texture: 0,
            tint,
            bottom_tint: tint,
            additive: false,
            shape: 0.,
        });
    }
    pub fn image(&mut self, rect: Rect, texture: usize, alpha: f32) {
        self.quads.push(Quad {
            rect,
            texture,
            tint: [1., 1., 1., alpha],
            bottom_tint: [1., 1., 1., alpha],
            additive: false,
            shape: 0.,
        });
    }
    pub fn vertical_gradient(&mut self, rect: Rect, top: [f32; 4], bottom: [f32; 4]) {
        self.quads.push(Quad {
            rect,
            texture: 0,
            tint: top,
            bottom_tint: bottom,
            additive: false,
            shape: 0.,
        });
    }
    pub fn glow(&mut self, rect: Rect, tint: [f32; 4], ring: bool) {
        self.quads.push(Quad {
            rect,
            texture: 0,
            tint,
            bottom_tint: tint,
            additive: true,
            shape: if ring { 2. } else { 1. },
        });
    }
    pub fn text(
        &mut self,
        id: impl Into<String>,
        value: impl Into<String>,
        rect: Rect,
        size: f32,
        color: [u8; 4],
    ) {
        self.styled_text(id, value, rect, size, color, TextStyle::default());
    }
    pub fn styled_text(
        &mut self,
        id: impl Into<String>,
        value: impl Into<String>,
        rect: Rect,
        size: f32,
        color: [u8; 4],
        style: TextStyle,
    ) {
        self.text.push(Text {
            id: id.into(),
            value: value.into(),
            rect,
            size,
            color,
            style,
        });
    }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    position: [f32; 2],
    uv: [f32; 2],
    color: [f32; 4],
    shape: f32,
}
struct CachedText {
    buffer: Buffer,
    text: String,
    size: f32,
    width: f32,
    height: f32,
    tracking: f32,
    centered: bool,
    weight: Weight,
}

pub struct Renderer {
    instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    additive_pipeline: wgpu::RenderPipeline,
    textures: Vec<wgpu::BindGroup>,
    vertices: wgpu::Buffer,
    capacity: usize,
    fonts: FontSystem,
    swash: SwashCache,
    viewport: Viewport,
    atlas: TextAtlas,
    text_renderer: TextRenderer,
    buffers: HashMap<String, CachedText>,
    pub adapter_name: String,
    pub window: Arc<Window>,
}

impl Renderer {
    pub async fn new(window: Arc<Window>, events: &ActiveEventLoop) -> Result<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
            Box::new(events.owned_display_handle()),
        ));
        let surface = instance.create_surface(window.clone())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                power_preference: wgpu::PowerPreference::LowPower,
                ..Default::default()
            })
            .await?;
        let adapter_name = adapter.get_info().name;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await?;
        let size = window.inner_size();
        let config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .context("显示器不支持此图形配置")?;
        surface.configure(&device, &config);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("new 2D scene shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("scene.wgsl").into()),
        });
        const ATTRS: [wgpu::VertexAttribute; 4] =
            wgpu::vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Float32x4,3=>Float32];
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shared scene textures"),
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
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("scene pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let make_pipeline = |blend| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("new visual novel compositor"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vertex_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &ATTRS,
                    })],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fragment_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: config.format,
                        blend: Some(blend),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let pipeline = make_pipeline(wgpu::BlendState::ALPHA_BLENDING);
        let additive_pipeline = make_pipeline(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent::OVER,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let mut textures = Vec::new();
        for bytes in [
            None,
            Some(include_bytes!("../assets/art/hill.png").as_slice()),
            Some(include_bytes!("../assets/art/opening-v3/snow.png").as_slice()),
            Some(include_bytes!("../assets/art/opening-v3/road.png").as_slice()),
            Some(include_bytes!("../assets/art/opening-v3/gate.png").as_slice()),
            Some(include_bytes!("../assets/art/opening-v3/sky.png").as_slice()),
            Some(include_bytes!("../assets/art/opening-v3/nagisa-a.png").as_slice()),
            Some(include_bytes!("../assets/art/opening-v3/nagisa-b.png").as_slice()),
            Some(include_bytes!("../assets/art/opening-v3/nagisa-c.png").as_slice()),
            Some(include_bytes!("../assets/art/opening-v3/nagisa-d.png").as_slice()),
            Some(include_bytes!("../assets/branding/key-presented.png").as_slice()),
            Some(include_bytes!("../assets/art/title-v1/grove.png").as_slice()),
            Some(include_bytes!("../assets/branding/clannad-wordmark.png").as_slice()),
            Some(include_bytes!("../assets/branding/clannad-ruby.png").as_slice()),
            Some(include_bytes!("../assets/branding/clannad-copyright.png").as_slice()),
            Some(include_bytes!("../assets/art/opening-v4/nagisa-e.png").as_slice()),
            Some(include_bytes!("../assets/art/opening-v4/uphill.png").as_slice()),
        ]
        .into_iter()
        .chain(
            clannad_remake::assets::CHAPTER_ART
                .iter()
                .map(|a| Some(a.bytes)),
        ) {
            let image = if let Some(bytes) = bytes {
                image::load_from_memory(bytes)?.to_rgba8()
            } else {
                image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 255, 255, 255]))
            };
            let (width, height) = image.dimensions();
            let texture = device.create_texture_with_data(
                &queue,
                &wgpu::TextureDescriptor {
                    label: Some("new artwork"),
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
            textures.push(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&sampler),
                    },
                ],
            }));
        }
        let mut fonts = FontSystem::new_with_fonts([
            glyphon::fontdb::Source::Binary(Arc::new(
                include_bytes!("../assets/fonts/NotoSerifSC.otf").to_vec(),
            )),
            glyphon::fontdb::Source::Binary(Arc::new(
                include_bytes!("../assets/fonts/NotoSerifSC-SemiBold.otf").to_vec(),
            )),
        ]);
        fonts.db_mut().set_serif_family("Noto Serif CJK SC");
        let cache = Cache::new(&device);
        let viewport = Viewport::new(&device, &cache);
        let mut atlas = TextAtlas::new(&device, &queue, &cache, config.format);
        let text_renderer =
            TextRenderer::new(&mut atlas, &device, wgpu::MultisampleState::default(), None);
        let capacity = 65536;
        let vertices = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: capacity as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Ok(Self {
            instance,
            surface,
            device,
            queue,
            config,
            pipeline,
            additive_pipeline,
            textures,
            vertices,
            capacity,
            fonts,
            swash: SwashCache::new(),
            viewport,
            atlas,
            text_renderer,
            buffers: HashMap::new(),
            adapter_name,
            window,
        })
    }
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }
    pub fn logical_pointer(&self, x: f32, y: f32) -> (f32, f32) {
        let (scale, ox, oy) = self.geometry();
        ((x - ox) / scale, (y - oy) / scale)
    }
    fn geometry(&self) -> (f32, f32, f32) {
        let scale = (self.config.width as f32 / W).min(self.config.height as f32 / H);
        (
            scale,
            (self.config.width as f32 - W * scale) * 0.5,
            (self.config.height as f32 - H * scale) * 0.5,
        )
    }
    pub fn draw(&mut self, frame: &Frame) -> Result<()> {
        let (scale, ox, oy) = self.geometry();
        let mut vertices = Vec::with_capacity(frame.quads.len() * 6);
        for quad in &frame.quads {
            let [x, y, w, h] = quad.rect;
            for (u, v) in [(0., 0.), (0., 1.), (1., 1.), (0., 0.), (1., 1.), (1., 0.)] {
                let px = ox + (x + u * w) * scale;
                let py = oy + (y + v * h) * scale;
                vertices.push(Vertex {
                    position: [
                        px / self.config.width as f32 * 2. - 1.,
                        1. - py / self.config.height as f32 * 2.,
                    ],
                    uv: [u, v],
                    color: std::array::from_fn(|i| {
                        quad.tint[i] * (1. - v) + quad.bottom_tint[i] * v
                    }),
                    shape: quad.shape,
                });
            }
        }
        let bytes = bytemuck::cast_slice(&vertices);
        if bytes.len() > self.capacity {
            self.capacity = bytes.len().next_power_of_two();
            self.vertices = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: self.capacity as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !bytes.is_empty() {
            self.queue.write_buffer(&self.vertices, 0, bytes);
        }
        for text in &frame.text {
            let size = text.size * scale;
            let width = text.rect[2] * scale;
            let height = text.rect[3] * scale;
            let cached = self
                .buffers
                .entry(text.id.clone())
                .or_insert_with(|| CachedText {
                    buffer: Buffer::new(&mut self.fonts, Metrics::new(size, size * 1.5)),
                    text: String::new(),
                    size: 0.,
                    width: 0.,
                    height: 0.,
                    tracking: 0.,
                    centered: false,
                    weight: Weight::NORMAL,
                });
            if cached.text != text.value
                || cached.size != size
                || cached.width != width
                || cached.height != height
                || cached.tracking != text.style.tracking
                || cached.centered != text.style.centered
                || cached.weight != text.style.weight
            {
                cached.buffer.set_metrics_and_size(
                    Metrics::new(size, size * 1.5),
                    Some(width),
                    Some(height),
                );
                cached.buffer.set_text(
                    &text.value,
                    &Attrs::new()
                        .family(Family::Name("Noto Serif CJK SC"))
                        .weight(text.style.weight)
                        .letter_spacing(text.style.tracking),
                    Shaping::Advanced,
                    text.style.centered.then_some(Align::Center),
                );
                cached.buffer.shape_until_scroll(&mut self.fonts, false);
                cached.text = text.value.clone();
                cached.size = size;
                cached.width = width;
                cached.height = height;
                cached.tracking = text.style.tracking;
                cached.centered = text.style.centered;
                cached.weight = text.style.weight;
            }
        }
        self.viewport.update(
            &self.queue,
            Resolution {
                width: self.config.width,
                height: self.config.height,
            },
        );
        let areas = frame.text.iter().flat_map(|text| {
            // Scale around the label's center without reshaping the font on every
            // hover frame. The same shaped buffer serves every outline sample.
            let text_scale = text.style.scale;
            let x = ox + (text.rect[0] + text.rect[2] * (1. - text_scale) * 0.5) * scale;
            let y = oy + (text.rect[1] + text.rect[3] * (1. - text_scale) * 0.5) * scale;
            let padding = text.style.outline.map_or(0., |(_, radius)| radius * scale);
            let area = |dx: f32, dy: f32, color: [u8; 4]| TextArea {
                buffer: &self.buffers[&text.id].buffer,
                left: x + dx,
                top: y + dy,
                scale: text_scale,
                bounds: TextBounds {
                    left: (x - padding).floor() as i32,
                    top: (y - padding).floor() as i32,
                    right: (x + text.rect[2] * scale * text_scale + padding).ceil() as i32,
                    bottom: (y + text.rect[3] * scale * text_scale + padding).ceil() as i32,
                },
                default_color: Color::rgba(color[0], color[1], color[2], color[3]),
                custom_glyphs: &[],
            };
            let mut layers = Vec::with_capacity(if text.style.outline.is_some() { 13 } else { 1 });
            if let Some((color, radius)) = text.style.outline {
                for i in 0..12 {
                    let angle = std::f32::consts::TAU * i as f32 / 12.;
                    layers.push(area(
                        angle.cos() * radius * scale,
                        angle.sin() * radius * scale,
                        color,
                    ));
                }
            }
            layers.push(area(0., 0., text.color));
            layers
        });
        self.text_renderer.prepare(
            &self.device,
            &self.queue,
            &mut self.fonts,
            &mut self.atlas,
            &self.viewport,
            areas,
            &mut self.swash,
        )?;
        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Suboptimal(_) => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                self.surface = self.instance.create_surface(self.window.clone())?;
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Validation => anyhow::bail!("图形表面校验失败"),
        };
        let view = output.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.015,
                            g: 0.025,
                            b: 0.03,
                            a: 1.,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_scissor_rect(
                ox.max(0.) as u32,
                oy.max(0.) as u32,
                (W * scale).floor().max(1.) as u32,
                (H * scale).floor().max(1.) as u32,
            );
            pass.set_vertex_buffer(0, self.vertices.slice(..));
            for (i, quad) in frame.quads.iter().enumerate() {
                pass.set_pipeline(if quad.additive {
                    &self.additive_pipeline
                } else {
                    &self.pipeline
                });
                pass.set_bind_group(0, &self.textures[quad.texture], &[]);
                pass.draw((i as u32 * 6)..(i as u32 * 6 + 6), 0..1);
            }
            self.text_renderer
                .render(&self.atlas, &self.viewport, &mut pass)?;
        }
        self.queue.submit(Some(encoder.finish()));
        self.queue.present(output);
        self.atlas.trim();
        Ok(())
    }
}
