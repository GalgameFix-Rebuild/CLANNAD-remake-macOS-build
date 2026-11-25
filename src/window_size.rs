use winit::{
    dpi::{LogicalSize, PhysicalSize},
    window::{ResizeDirection, Window},
};

// The game's 1280 × 720 canvas in its smallest whole-pixel units.
const W: u32 = 16;
const H: u32 = 9;
const MIN_UNITS: u32 = 50;
pub const MIN_SIZE: LogicalSize<u32> = LogicalSize::new(MIN_UNITS * W, MIN_UNITS * H);

#[cfg(target_os = "linux")]
pub fn set_x11_aspect(window: &Window) -> anyhow::Result<()> {
    use x11rb::properties::{AspectRatio, WmSizeHints};

    let (conn, _) = x11rb::connect(None)?;
    let id = u64::from(window.id()).try_into()?;
    let mut hints = WmSizeHints::get_normal_hints(&conn, id)?
        .reply()?
        .unwrap_or_default();
    let aspect = AspectRatio::new(W as i32, H as i32);
    hints.aspect = Some((aspect, aspect));
    hints.set_normal_hints(&conn, id)?.check()?;
    Ok(())
}

fn proportional_size(
    proposed: LogicalSize<f64>,
    edge: Option<ResizeDirection>,
) -> LogicalSize<u32> {
    use ResizeDirection::*;

    let (w, h) = (f64::from(W), f64::from(H));
    let units = match edge {
        Some(East | West) => proposed.width / w,
        Some(North | South) => proposed.height / h,
        // Project a corner onto the aspect-ratio diagonal, using both mouse axes.
        _ => (proposed.width * w + proposed.height * h) / (w * w + h * h),
    };
    let units = (units.round() as u32).max(MIN_UNITS);
    LogicalSize::new(units * W, units * H)
}

pub fn constrain(
    window: &Window,
    size: PhysicalSize<u32>,
    edge: Option<ResizeDirection>,
) -> PhysicalSize<u32> {
    if size.width == 0 || size.height == 0 || window.fullscreen().is_some() || window.is_maximized()
    {
        return size;
    }
    // Wayland configures and window geometry use whole logical pixels, including at fractional DPI.
    let scale = window.scale_factor();
    let target = proportional_size(size.to_logical(scale), edge);
    if target.to_physical::<u32>(scale) == size {
        return size;
    }
    // Use the size actually accepted by the compositor, including when it enforces tiling.
    window.request_inner_size(target).unwrap_or(size)
}
