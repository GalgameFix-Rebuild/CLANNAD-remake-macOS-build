//! Random-access ZIP reads from an opened file; no extraction.
use anyhow::{Result, ensure};
use std::io::{Read, Seek};
use zip::{ZipArchive, result::ZipError};

pub(super) struct Archive<R: Read + Seek> {
    zip: ZipArchive<R>,
}

impl<R: Read + Seek> Archive<R> {
    pub(super) fn new(reader: R) -> Result<Self> {
        Ok(Self {
            zip: ZipArchive::new(reader)?,
        })
    }

    pub(super) fn size(&mut self, name: &str) -> Result<Option<u64>> {
        match self.zip.by_name(name) {
            Ok(file) => Ok((!file.is_dir()).then(|| file.size())),
            Err(ZipError::FileNotFound) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    pub(super) fn read(&mut self, name: &str, limit: usize) -> Result<Vec<u8>> {
        ensure!(limit <= 64 * 1024 * 1024, "ZIP read limit exceeded");
        let file = self.zip.by_name(name)?;
        ensure!(
            !file.is_dir() && file.size() <= limit as u64,
            "ZIP entry is missing or too large"
        );
        let mut bytes = Vec::with_capacity(file.size() as usize);
        file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() <= limit,
            "ZIP entry exceeded its declared limit"
        );
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};
    use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

    fn fixture(method: CompressionMethod) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file(
            "art-upscaled/4x/a.webp",
            SimpleFileOptions::default().compression_method(method),
        )
        .unwrap();
        zip.write_all(b"four").unwrap();
        zip.add_directory("directory/", SimpleFileOptions::default())
            .unwrap();
        zip.finish().unwrap().into_inner()
    }

    #[test]
    fn stored_and_deflated_entries_are_read_exactly() {
        for method in [CompressionMethod::Stored, CompressionMethod::Deflated] {
            let mut archive = Archive::new(Cursor::new(fixture(method))).unwrap();
            assert_eq!(archive.size("art-upscaled/4x/a.webp").unwrap(), Some(4));
            assert_eq!(archive.read("art-upscaled/4x/a.webp", 4).unwrap(), b"four");
            assert_eq!(archive.size("missing").unwrap(), None);
            assert_eq!(archive.size("directory/").unwrap(), None);
            assert!(archive.read("missing", 4).is_err());
            assert!(archive.read("directory/", 4).is_err());
            assert!(archive.read("art-upscaled/4x/a.webp", 3).is_err());
        }
    }

    #[test]
    fn malformed_archives_and_corrupt_payloads_are_rejected() {
        assert!(Archive::new(Cursor::new(b"not a ZIP")).is_err());
        let mut bytes = fixture(CompressionMethod::Stored);
        let offset = ZipArchive::new(Cursor::new(&bytes))
            .unwrap()
            .by_name("art-upscaled/4x/a.webp")
            .unwrap()
            .data_start()
            .unwrap() as usize;
        bytes[offset] ^= 1;
        let mut archive = Archive::new(Cursor::new(bytes)).unwrap();
        assert!(archive.read("art-upscaled/4x/a.webp", 4).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn granted_descriptor_works_without_any_reopenable_path() {
        use std::{
            fs::{self, File},
            os::fd::{AsFd, OwnedFd},
        };
        let path = std::env::temp_dir().join(format!("clannad-fd-zip-{}", std::process::id()));
        fs::write(&path, fixture(CompressionMethod::Stored)).unwrap();
        let granted = File::open(&path).unwrap();
        fs::remove_file(&path).unwrap();
        let duplicate: OwnedFd = granted.as_fd().try_clone_to_owned().unwrap();
        let mut archive = Archive::new(File::from(duplicate)).unwrap();
        assert_eq!(archive.read("art-upscaled/4x/a.webp", 4).unwrap(), b"four");
    }
}
