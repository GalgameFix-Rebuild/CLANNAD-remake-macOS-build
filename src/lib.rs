pub mod asset_data;
pub mod profile;
pub mod captions;
pub mod movies;
pub mod credits;
pub mod direction;
pub mod persistence;
pub mod story;
pub mod assets {
    include!(concat!(env!("OUT_DIR"), "/chapter_assets.rs"));

    /// Decode one payload when it is needed. For external files, enforce
    /// strict dimension limits and the decoder's allocation budget.
    pub fn decode_image(data: crate::asset_data::AssetData) -> anyhow::Result<image::DynamicImage> {
        use crate::asset_data::AssetData;
        let bytes = data.load()?;
        if matches!(data, AssetData::External { .. }) {
            let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes.as_ref()))
                .with_guessed_format()?;
            let mut limits = image::Limits::default();
            limits.max_image_width = Some(8192);
            limits.max_image_height = Some(8192);
            limits.max_alloc = Some(256 * 1024 * 1024);
            reader.limits(limits);
            Ok(reader.decode()?)
        } else {
            Ok(image::load_from_memory(bytes.as_ref())?)
        }
    }

    /// Baked lighting belongs to its setting; the script keeps its original sprite ID.
    pub fn portrait_art(resource: &str, background: &str) -> Option<&'static Art> {
        const RIGHT_WINDOW: [(&str, &str); 6] = [
            ("CGNG13Z", "CGNG13Z_WINDOW_RIGHT"),
            ("CGNG16", "CGNG16_WINDOW_RIGHT"),
            ("CGNG16Z", "CGNG16Z_WINDOW_RIGHT"),
            ("CGNG17Z", "CGNG17Z_WINDOW_RIGHT"),
            ("CGNG31", "CGNG31_WINDOW_RIGHT"),
            ("CGNG33", "CGNG33_WINDOW_RIGHT"),
        ];
        let resource = if background.eq_ignore_ascii_case("BG018") {
            RIGHT_WINDOW
                .iter()
                .find(|(original, _)| original.eq_ignore_ascii_case(resource))
                .map_or(resource, |(_, variant)| *variant)
        } else {
            resource
        };
        art(resource)
    }
}
