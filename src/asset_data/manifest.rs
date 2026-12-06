//! A metadata-only inventory of the exact external descriptors in a build.
//! This does not read resources, select a local root, or establish rights.
use super::{AssetData, MAX_RESOURCE_BYTES, store::Descriptor};
use serde::Serialize;
use std::{collections::BTreeMap, io::{self, Write}};

#[derive(Serialize)]
struct Resource<'a> {
    relative: &'a str,
    length: u64,
}

#[derive(Serialize)]
struct Inventory<'a> {
    schema: u32,
    resources: Vec<Resource<'a>>,
}

pub fn write_external_inventory(
    mut writer: impl Write,
    data: impl IntoIterator<Item = AssetData>,
) -> io::Result<()> {
    let mut entries = BTreeMap::new();
    for datum in data {
        let AssetData::External { relative, length } = datum else { continue };
        Descriptor::new(relative, length).map_err(io::Error::other)?;
        if length > MAX_RESOURCE_BYTES {
            return Err(io::Error::other("external resource exceeds per-read limit"));
        }
        if entries.insert(relative, length).is_some_and(|previous| previous != length) {
            return Err(io::Error::other("conflicting lengths for an external resource"));
        }
    }
    let inventory = Inventory {
        schema: 1,
        resources: entries.into_iter().map(|(relative, length)| Resource { relative, length }).collect(),
    };
    serde_json::to_writer(&mut writer, &inventory).map_err(io::Error::other)?;
    writeln!(writer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn external(relative: &'static str, length: u64) -> AssetData {
        AssetData::External { relative, length }
    }

    #[test]
    fn inventory_is_sorted_deduplicated_and_skips_embedded_bytes() {
        let mut output = Vec::new();
        write_external_inventory(&mut output, [
            external("z/fixture.bin", 4), AssetData::Embedded(b"secret"),
            external("a/fixture.bin", 3), external("z/fixture.bin", 4),
        ]).unwrap();
        let parsed: serde_json::Value = serde_json::from_slice(&output).unwrap();
        assert_eq!(parsed, serde_json::json!({"schema":1,"resources":[
            {"relative":"a/fixture.bin","length":3}, {"relative":"z/fixture.bin","length":4}
        ]}));
    }

    #[test]
    fn rejects_invalid_metadata_before_writing() {
        for data in [
            vec![external("../outside.bin", 3)],
            vec![external("same.bin", 3), external("same.bin", 4)],
            vec![external("large.bin", MAX_RESOURCE_BYTES + 1)],
        ] {
            let mut output = Vec::new();
            assert!(write_external_inventory(&mut output, data).is_err());
            assert!(output.is_empty());
        }
    }
}
