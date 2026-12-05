//! The official Chinese installation stores opaque BGR frames and tiled BGRA layers.
use anyhow::{Context, Result, ensure};
use image::RgbaImage;

const MAX_BYTES: usize = 128 << 20;

fn u16_at(b: &[u8], at: usize) -> Result<usize> {
    Ok(u16::from_le_bytes(
        b.get(at..at + 2)
            .context("truncated G00 header")?
            .try_into()?,
    ) as usize)
}
fn u32_at(b: &[u8], at: usize) -> Result<usize> {
    Ok(u32::from_le_bytes(
        b.get(at..at + 4)
            .context("truncated G00 header")?
            .try_into()?,
    ) as usize)
}

pub(super) fn size(header: &[u8]) -> Result<[usize; 2]> {
    ensure!(
        matches!(header.first(), Some(0 | 2)),
        "unsupported G00 format"
    );
    let (w, h) = (u16_at(header, 1)?, u16_at(header, 3)?);
    ensure!(
        w > 0 && h > 0 && w <= 8192 && h <= 8192 && w * h <= MAX_BYTES / 4,
        "invalid G00 dimensions"
    );
    Ok([w, h])
}

fn expand(data: &[u8], pixel: bool, expected: Option<usize>) -> Result<Vec<u8>> {
    let packed = u32_at(data, 0)?;
    let length = u32_at(data, 4)?;
    ensure!(
        packed == data.len() && length <= MAX_BYTES && expected.is_none_or(|v| length == v),
        "invalid G00 block size"
    );
    let mut input = data[8..].iter().copied();
    let mut next = || input.next().context("incomplete G00 block");
    let mut out = Vec::with_capacity(length);
    while out.len() < length {
        let flags = next()?;
        for bit in 0..8 {
            if out.len() == length {
                break;
            }
            if flags & (1 << bit) != 0 {
                if pixel {
                    let (b, g, r) = (next()?, next()?, next()?);
                    out.extend_from_slice(&[r, g, b, 255]);
                } else {
                    out.push(next()?);
                }
            } else {
                let token = u16::from_le_bytes([next()?, next()?]) as usize;
                let unit = if pixel { 4 } else { 1 };
                let distance = (token >> 4) * unit;
                let count = ((token & 15) + if pixel { 1 } else { 2 }) * unit;
                ensure!(
                    distance > 0 && distance <= out.len(),
                    "invalid G00 back-reference"
                );
                let start = out.len() - distance;
                for i in 0..count.min(length - out.len()) {
                    out.push(out[start + i]);
                }
            }
        }
    }
    Ok(out)
}

pub(super) fn decode(bytes: &[u8], cut: usize) -> Result<RgbaImage> {
    let [w, h] = size(bytes)?;
    if bytes[0] == 0 {
        ensure!(cut == 0, "opaque G00 has no layers");
        return RgbaImage::from_raw(
            w as u32,
            h as u32,
            expand(&bytes[5..], true, Some(w * h * 4))?,
        )
        .context("invalid G00 image");
    }
    let count = u32_at(bytes, 5)?;
    ensure!(count <= 8192 && cut < count, "invalid G00 layer");
    let blocks = expand(
        bytes
            .get(9 + 24 * count..)
            .context("truncated G00 regions")?,
        false,
        None,
    )?;
    ensure!(u32_at(&blocks, 0)? == count, "inconsistent G00 layers");
    let start = u32_at(&blocks, 4 + 8 * cut)?;
    let len = u32_at(&blocks, 8 + 8 * cut)?;
    let layer = blocks
        .get(start..start.checked_add(len).context("invalid G00 layer")?)
        .context("truncated G00 layer")?;
    let cw = u32_at(layer, 28)?;
    let ch = u32_at(layer, 32)?;
    let ox = u32_at(bytes, 9 + 24 * cut)?;
    let oy = u32_at(bytes, 13 + 24 * cut)?;
    let origin = if cw == w && ch == h { (0, 0) } else { (ox, oy) };
    let mut canvas = RgbaImage::new(w as u32, h as u32);
    let mut pos = 116;
    for _ in 0..u16_at(layer, 2)? {
        let x = u16_at(layer, pos)?;
        let y = u16_at(layer, pos + 2)?;
        let tw = u16_at(layer, pos + 6)?;
        let th = u16_at(layer, pos + 8)?;
        ensure!(
            x + tw <= cw && y + th <= ch && origin.0 + x + tw <= w && origin.1 + y + th <= h,
            "G00 tile outside canvas"
        );
        pos += 92;
        for row in 0..th {
            let pixels = layer.get(pos..pos + tw * 4).context("truncated G00 tile")?;
            let offset = ((origin.1 + y + row) * w + origin.0 + x) * 4;
            for (dst, src) in canvas.as_mut()[offset..offset + tw * 4]
                .chunks_exact_mut(4)
                .zip(pixels.chunks_exact(4))
            {
                dst.copy_from_slice(&[src[2], src[1], src[0], src[3]]);
            }
            pos += tw * 4;
        }
    }
    Ok(canvas)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opaque_frame_repeats_pixels_and_checks_lengths() {
        // One BGR literal followed by a one-pixel back-reference.
        let mut bytes = vec![0, 2, 0, 1, 0, 14, 0, 0, 0, 8, 0, 0, 0, 1, 9, 8, 7, 16, 0];
        let image = decode(&bytes, 0).unwrap();
        assert_eq!(image.as_raw(), &[7, 8, 9, 255, 7, 8, 9, 255]);
        assert!(decode(&bytes, 1).is_err());
        bytes.pop();
        assert!(decode(&bytes, 0).is_err());
    }

    #[test]
    fn transparent_tile_retains_position_and_alpha() {
        let mut block = vec![0; 12 + 116 + 92 + 4];
        block[0] = 1;
        block[4] = 12;
        block[8] = 212;
        block[14] = 1; // one tile in this layer
        block[12 + 28] = 3;
        block[12 + 32] = 2;
        let tile = 12 + 116;
        block[tile] = 2;
        block[tile + 2] = 1;
        block[tile + 6] = 1;
        block[tile + 8] = 1;
        block[tile + 92..].copy_from_slice(&[30, 20, 10, 128]);
        let mut packed = vec![0; 8];
        for chunk in block.chunks(8) {
            packed.push(255);
            packed.extend_from_slice(chunk);
        }
        let len = packed.len() as u32;
        packed[..4].copy_from_slice(&len.to_le_bytes());
        packed[4..8].copy_from_slice(&(block.len() as u32).to_le_bytes());
        let mut bytes = vec![0; 33];
        bytes[..5].copy_from_slice(&[2, 3, 0, 2, 0]);
        bytes[5] = 1;
        bytes.extend_from_slice(&packed);
        let image = decode(&bytes, 0).unwrap();
        assert_eq!(image.get_pixel(2, 1).0, [10, 20, 30, 128]);
        assert_eq!(image.get_pixel(0, 0).0, [0, 0, 0, 0]);
        assert!(decode(&bytes, 1).is_err());
    }
}
