//! Offline-decoded original films; repeated memory frames share their texture.
pub fn frames(resource: &str) -> &'static [(usize, &'static [u8])] {
    match resource {
        "OP00" => crate::assets::OP00_FRAMES,
        "SZZC" => crate::assets::SZZC_FRAMES,
        _ => &[],
    }
}
pub fn duration_ms(resource: &str) -> Option<u64> {
    match resource { "OP00" => Some(152818), "SZZC" => Some(240000), _ => None }
}
pub fn frame_index(resource: &str, elapsed_ms: u64) -> usize {
    let index = match resource { "OP00" => elapsed_ms.saturating_mul(30000) / 1001000, "SZZC" => elapsed_ms.saturating_mul(30) / 1000, _ => 0 };
    (index as usize).min(frames(resource).len().saturating_sub(1))
}
pub fn frame_file(resource: &str, index: usize) -> String {
    match resource {
        "OP00" => format!("assets/cinematics/op00/{:05}.jpg", index + 1),
        "SZZC" => format!("assets/cinematics/memories/{}", crate::assets::SZZC_FRAME_FILES[index.min(crate::assets::SZZC_FRAME_FILES.len().saturating_sub(1))]),
        _ => String::new(),
    }
}

pub const TV_ENDING: &str = "TV_ENDING";

/// The original frame cadence is 24000/1001 Hz. Held frames share a texture.
/// Each little-endian size consumes one JPEG from the banks, or repeats the previous frame.
pub struct TvEnding {
    pub pictures: Vec<&'static [u8]>,
    timeline: Vec<usize>,
}

impl TvEnding {
    pub fn picture_at(&self, elapsed_ms: u64) -> usize {
        let frame = elapsed_ms.saturating_mul(24) / 1001;
        self.timeline[(frame as usize).min(self.timeline.len() - 1)]
    }
}

pub static TV_FILM: std::sync::LazyLock<TvEnding> = std::sync::LazyLock::new(|| {
    let mut pictures = Vec::new();
    let mut timeline = Vec::new();
    let mut banks = crate::assets::TV_ENDING_BANKS.iter().copied();
    let mut bytes: &[u8] = &[];
    for size in crate::assets::TV_ENDING_SIZES.chunks_exact(4) {
        let size = u32::from_le_bytes(size.try_into().unwrap()) as usize;
        if size > 0 {
            if bytes.is_empty() {
                bytes = banks.next().expect("missing TV ending bank");
            }
            let (picture, remaining) = bytes.split_at(size);
            pictures.push(picture);
            bytes = remaining;
        }
        timeline.push(pictures.len() - 1);
    }
    assert!(bytes.is_empty() && banks.next().is_none());
    TvEnding { pictures, timeline }
});
