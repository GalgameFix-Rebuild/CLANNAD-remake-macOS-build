//! Title lettering is shaped once. The GPU can then move the ink between pixels
//! without rounding its baseline or rasterizing a different font size each frame.
use crate::render::Rect;
use glyphon::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, SwashCache, fontdb};
use image::{GrayImage, Luma, Rgba, RgbaImage, imageops::fast_blur};
use std::sync::LazyLock;

pub const SIZE: f32 = 33.6;
const RASTER_SCALE: f32 = 2.;
const GUTTER: u32 = 4;
const HALO_PADDING: u32 = 48; // Two-times raster, including room for the widest blur.

#[derive(Clone, Copy)]
pub enum Word {
    NewGame,
    AfterStory,
    Load,
    Timeline,
    Config,
    Extras,
    Quit,
}

pub struct Letter {
    pub index: usize,
    pub start: f32,
    pub center: f32,
    pub rect: Rect,
    pub uv: Rect,
}

pub struct Layout {
    pub width: f32,
    pub letters: Vec<Letter>,
    pub halo_uv: Rect,
    pub halo_rect: Rect,
}

pub struct Atlas {
    pub image: RgbaImage,
    words: [Layout; 7],
}

impl Word {
    pub fn layout(self) -> &'static Layout {
        &ATLAS.words[self as usize]
    }
}

pub static ATLAS: LazyLock<Atlas> = LazyLock::new(|| {
    let mut db = fontdb::Database::new();
    crate::fonts::load_title_face(&mut db);
    let mut fonts = FontSystem::new_with_locale_and_db("en".into(), db);
    let mut swash = SwashCache::new();
    let mut buffer = Buffer::new(&mut fonts, Metrics::new(SIZE, SIZE));
    let attrs = Attrs::new().family(Family::Name(crate::fonts::TITLE_MENU_FACE));
    let mut masks = Vec::new();
    let mut halos = Vec::new();
    let mut atlas_width = 0;
    let mut atlas_height = 0;
    let mut words = ["New Game", "After Story", "Load", "Timeline", "Config", "Extras", "Quit"].map(|label| {
        buffer.set_text(label, &attrs, Shaping::Advanced, None);
        buffer.shape_until_scroll(&mut fonts, false);
        let run = buffer.layout_runs().next().expect("title word has a line");
        let mut letters = Vec::new();
        let mut silhouette = GrayImage::new(
            (run.line_w * RASTER_SCALE).ceil() as u32 + 2 * HALO_PADDING,
            (SIZE * RASTER_SCALE).ceil() as u32 + 2 * HALO_PADDING,
        );
        for glyph in run.glyphs {
            let physical = glyph.physical((0., 0.), RASTER_SCALE);
            let Some(mask) = swash.get_image(&mut fonts, physical.cache_key) else {
                continue;
            };
            let p = mask.placement;
            if p.width == 0 || p.height == 0 {
                continue;
            }
            // Transparent gutters let the sampler blend over the ink boundaries.
            let w = p.width + 2 * GUTTER;
            let h = p.height + 2 * GUTTER;
            let left = physical.x + p.left + HALO_PADDING as i32;
            let top = (run.line_y * RASTER_SCALE).round() as i32 + physical.y - p.top
                + HALO_PADDING as i32;
            for (y, row) in mask.data.chunks_exact(p.width as usize).enumerate() {
                for (x, &alpha) in row.iter().enumerate() {
                    let pixel =
                        silhouette.get_pixel_mut((left + x as i32) as u32, (top + y as i32) as u32);
                    pixel[0] = pixel[0].max(alpha);
                }
            }
            letters.push(Letter {
                index: glyph.start,
                start: glyph.x,
                center: glyph.x + glyph.w * 0.5,
                rect: [
                    (physical.x + p.left - GUTTER as i32) as f32 / RASTER_SCALE,
                    run.line_y + (physical.y - p.top - GUTTER as i32) as f32 / RASTER_SCALE,
                    w as f32 / RASTER_SCALE,
                    h as f32 / RASTER_SCALE,
                ],
                uv: [atlas_width as f32, 0., w as f32, h as f32],
            });
            masks.push((atlas_width + GUTTER, mask.clone()));
            atlas_width += w;
            atlas_height = atlas_height.max(h);
        }
        let near = fast_blur(&silhouette, 1.8 * RASTER_SCALE);
        let far = fast_blur(&silhouette, 7.5 * RASTER_SCALE);
        let (w, h) = silhouette.dimensions();
        halos.push(GrayImage::from_fn(w, h, |x, y| {
            Luma([
                (1.6 * near.get_pixel(x, y)[0] as f32 + 1.7 * far.get_pixel(x, y)[0] as f32)
                    .min(255.) as u8,
            ])
        }));
        Layout {
            width: run.line_w,
            letters,
            halo_rect: [
                -(HALO_PADDING as f32),
                -(HALO_PADDING as f32),
                w as f32,
                h as f32,
            ]
            .map(|v| v / RASTER_SCALE),
            halo_uv: [0.; 4],
        }
    });
    let mut halo_x = 0;
    let mut halo_y = atlas_height;
    for (word, halo) in words.iter_mut().zip(&halos) {
        let (w, h) = halo.dimensions();
        if halo_x + w > atlas_width {
            halo_x = 0;
            halo_y = atlas_height;
        }
        word.halo_uv = [halo_x as f32, halo_y as f32, w as f32, h as f32];
        halo_x += w;
        atlas_height = atlas_height.max(halo_y + h);
    }
    let mut image = RgbaImage::from_pixel(atlas_width, atlas_height, Rgba([255, 255, 255, 0]));
    for (left, mask) in masks {
        for (y, row) in mask
            .data
            .chunks_exact(mask.placement.width as usize)
            .enumerate()
        {
            for (x, &alpha) in row.iter().enumerate() {
                image.get_pixel_mut(left + x as u32, GUTTER + y as u32)[3] = alpha;
            }
        }
    }
    let uv = |[x, y, w, h]: Rect| {
        [
            x / atlas_width as f32,
            y / atlas_height as f32,
            w / atlas_width as f32,
            h / atlas_height as f32,
        ]
    };
    for (word, halo) in words.iter_mut().zip(halos) {
        let [x, y, ..] = word.halo_uv;
        for (dx, dy, pixel) in halo.enumerate_pixels() {
            image.get_pixel_mut(x as u32 + dx, y as u32 + dy)[3] = pixel[0];
        }
        word.halo_uv = uv(word.halo_uv);
        for letter in &mut word.letters {
            letter.uv = uv(letter.uv);
        }
    }
    Atlas { image, words }
});
