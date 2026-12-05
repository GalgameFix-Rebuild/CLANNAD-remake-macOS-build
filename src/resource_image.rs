//! Decode a resource on demand and distinguish failures of external payloads
//! from general rendering failures. The wrapper enables safe restart guidance.
use anyhow::{Context, Result};
use std::{borrow::Cow, fmt, io};
use crate::asset_data::AssetData;

#[derive(Debug)]
pub struct ExternalImageFailure {
    relative: &'static str,
}
impl fmt::Display for ExternalImageFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "无法读取或解码本地资源：{}", self.relative)
    }
}

pub fn decode(data: AssetData) -> Result<image::DynamicImage> {
    decode_with(data, || data.load())
}

fn decode_with(
    data: AssetData,
    load: impl FnOnce() -> io::Result<Cow<'static, [u8]>>,
) -> Result<image::DynamicImage> {
    match data {
        AssetData::External { relative, .. } => (|| -> Result<image::DynamicImage> {
            let bytes = load()?;
            let mut reader = image::ImageReader::new(io::Cursor::new(bytes.as_ref()))
                .with_guessed_format()?;
            let mut limits = image::Limits::default();
            limits.max_image_width = Some(8192);
            limits.max_image_height = Some(8192);
            limits.max_alloc = Some(256 * 1024 * 1024);
            reader.limits(limits);
            Ok(reader.decode()?)
        })().with_context(|| ExternalImageFailure { relative }),
        AssetData::Embedded(_) => {
            let bytes = load()?;
            Ok(image::load_from_memory(bytes.as_ref())?)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_io_and_equal_length_decode_failure_are_typed() {
        let data = AssetData::External { relative: "synthetic.png", length: 8 };
        let unavailable = decode_with(data, || Err(io::ErrorKind::NotFound.into())).unwrap_err();
        assert!(unavailable.downcast_ref::<ExternalImageFailure>().is_some());
        // A same-length but invalid payload passes a metadata-only size check.
        let corrupt = decode_with(data, || Ok(Cow::Borrowed(b"badimage"))).unwrap_err();
        assert!(corrupt.downcast_ref::<ExternalImageFailure>().is_some());
    }

    #[test]
    fn embedded_decode_failure_is_not_external() {
        let error = decode(AssetData::Embedded(b"badimage")).unwrap_err();
        assert!(error.downcast_ref::<ExternalImageFailure>().is_none());
    }
}
