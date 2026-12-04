//! In-memory streams need a known length for Ogg duration and backward seeking.
use rodio::Decoder;
use std::io::Cursor;

pub(super) fn decode_audio<T>(bytes: T) -> anyhow::Result<Decoder<Cursor<T>>>
where
    T: AsRef<[u8]> + Send + Sync + 'static,
{
    let byte_len = bytes.as_ref().len() as u64;
    Ok(Decoder::builder()
        .with_data(Cursor::new(bytes))
        .with_byte_len(byte_len)
        .with_seekable(true)
        .build()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::Source;
    use std::{path::PathBuf, time::Duration};

    #[test]
    fn empty_audio_is_rejected() {
        assert!(decode_audio(Vec::<u8>::new()).is_err());
    }

    #[test]
    #[ignore = "needs CLANNAD_ORIGINAL_GAME_DIR"]
    fn original_ogg_has_duration_and_can_seek_backward() {
        let root = PathBuf::from(std::env::var_os("CLANNAD_ORIGINAL_GAME_DIR").unwrap());
        let provider = super::super::original::OriginalAudio::open(&root).unwrap();
        for id in [
            "000",
            "240",
            "041400260",
            "680003660",
            "680303860",
            "800000760",
        ] {
            let mut source = decode_audio(provider.voice(id).unwrap()).unwrap();
            assert!(source.total_duration().is_some(), "duration: {id}");
            assert!(source.next().is_some());
            source.try_seek(Duration::from_millis(100)).unwrap();
            assert!(source.next().is_some(), "forward seek: {id}");
            source.try_seek(Duration::ZERO).unwrap();
            assert!(source.next().is_some(), "backward seek: {id}");
        }
    }
}
