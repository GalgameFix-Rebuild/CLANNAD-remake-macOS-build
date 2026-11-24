//! Original true-ending photo sequence. The fifteen recap CGs are reused;
//! only their small numeric vignette masks are stored, with composites made in RAM.
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct Photo {
    pub resource: String,
    pub base_resource: String,
    pub mask_width: u32,
    pub mask_height: u32,
    pub alpha: Vec<u8>,
}
#[derive(Deserialize)]
struct Layout { photos: Vec<Photo> }
static LAYOUT: LazyLock<Layout> = LazyLock::new(|| serde_json::from_str(include_str!("../assets/cinematics/true-credits/layout.json")).expect("true-credit photo layout"));
pub const PHOTO_COUNT: usize = 15;
pub fn photos() -> &'static [Photo] { &LAYOUT.photos }
pub fn texture_start() -> usize { 17 + crate::assets::CHAPTER_ART.len() + crate::assets::OP00_FRAMES.len() + crate::assets::SZZC_CANONICAL_FRAMES.len() }
pub fn photo_image(index: usize) -> anyhow::Result<image::RgbaImage> {
    let p=&photos()[index];
    let art=crate::assets::art(&p.base_resource).expect("canonical recap CG");
    let original=image::load_from_memory(art.bytes)?;
    let width=(original.height()*4/3).min(original.width());
    let cropped=original.crop_imm((original.width()-width)/2,0,width,original.height());
    let mut rgba=cropped.resize_exact(960,720,image::imageops::FilterType::Lanczos3).to_rgba8();
    let mask=image::GrayImage::from_raw(p.mask_width,p.mask_height,p.alpha.clone()).expect("vignette dimensions");
    let mask=image::imageops::resize(&mask,960,720,image::imageops::FilterType::Triangle);
    for (pixel,alpha) in rgba.pixels_mut().zip(mask.pixels()) {
        let a=(pixel[3] as u32 * alpha[0] as u32)/255;
        for channel in 0..3 {pixel[channel]=((pixel[channel] as u32*a+255*(255-a))/255) as u8;}
        pixel[3]=255;
    }
    let mut stage=image::RgbaImage::from_pixel(1280,720,image::Rgba([255,255,255,255]));
    image::imageops::overlay(&mut stage,&rgba,160,0);
    Ok(stage)
}
/// Master-clock cues, including explicit white interludes and original fade lengths.
pub const CUES: &[(u64, &str, u64)] = &[
 (39000,"ED1_01",5000),(58000,"ED1_02",5000),(77000,"ED1_03",5000),(100000,"ED1_04",5000),
 (115000,"SIRO",3000),(119000,"ED2_01",3000),(136000,"SIRO",2000),(138000,"ED2_02",3000),(155000,"SIRO",3000),
 (159000,"ED3_01",3000),(164400,"ED3_02",3000),(169800,"ED3_03",3000),(175200,"ED3_04",3000),(180632,"ED3_05",3000),
 (186000,"ED3_06",3000),(191400,"ED3_07",3000),(197000,"ED3_08",3000),(201000,"ED3_09",3000),(205000,"ED3_10",3000),
 (209000,"ED3_11",3000),(215000,"ED3_12",3000),(219000,"ED3_13",3000),(224000,"ED3_14",3000),(228000,"ED3_15",3000),
 (232000,"SIRO",3000),(237000,"ED4_01",3000),(254000,"SIRO",3000),(259000,"ED4_02",3000),(270000,"SIRO",5000),
];
