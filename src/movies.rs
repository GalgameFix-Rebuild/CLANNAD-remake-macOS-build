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
