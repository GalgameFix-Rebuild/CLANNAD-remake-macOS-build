//! Original BGM ranges use PCM frames, with a separate first pass and loop.
//!
//! Decode one retained track into memory so loop boundaries and seeking do not
//! depend on a codec's approximate packet seek. `Audio` retains only its current
//! decoded track; cloning a source for a restore shares the PCM allocation.
use anyhow::{Result, ensure};
use rodio::{ChannelCount, Decoder, SampleRate, Source, source::SeekError};
use serde::Deserialize;
use std::{
    io::Cursor,
    sync::{Arc, OnceLock},
    time::Duration,
};

#[derive(Debug, Deserialize)]
pub(super) struct MusicSpec {
    pub theme: String,
    pub resource: String,
    pub asset: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub frame_count: usize,
    pub start_frame: usize,
    pub end_frame: usize,
    pub loop_frame: usize,
}

pub(super) fn specifications() -> &'static [MusicSpec] {
    #[derive(Deserialize)]
    struct Catalog {
        tracks: Vec<MusicSpec>,
    }
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    &CATALOG
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../assets/audio/music-loops.json"))
                .expect("embedded BGM frame catalog")
        })
        .tracks
}

pub(super) fn specification(theme: &str) -> &'static MusicSpec {
    specifications()
        .iter()
        .find(|s| s.theme == theme)
        .expect("bound music theme")
}

#[derive(Clone)]
pub(super) struct MusicSource {
    pcm: Arc<MusicPcm>,
    /// Interleaved scalar offset, always within the original source's range.
    cursor: usize,
    looping: bool,
}

struct MusicPcm {
    samples: Vec<f32>,
    channels: ChannelCount,
    sample_rate: SampleRate,
    start: usize,
    end: usize,
    loop_start: usize,
}

impl MusicSource {
    pub(super) fn decode(bytes: impl AsRef<[u8]> + Send + Sync + 'static, spec: &MusicSpec) -> Result<Self> {
        let byte_len = bytes.as_ref().len() as u64;
        let decoder = Decoder::builder()
            .with_data(Cursor::new(bytes))
            .with_byte_len(byte_len)
            .with_seekable(true)
            .with_gapless(true)
            .build()?;
        ensure!(
            decoder.channels().get() == spec.channels,
            "{} channel count changed",
            spec.resource
        );
        ensure!(
            decoder.sample_rate().get() == spec.sample_rate,
            "{} sample rate changed",
            spec.resource
        );
        let expected = spec
            .frame_count
            .checked_mul(usize::from(spec.channels))
            .ok_or_else(|| anyhow::anyhow!("{} PCM length overflow", spec.resource))?;
        let mut samples = Vec::with_capacity(expected);
        samples.extend(decoder);
        ensure!(
            samples.len() == expected,
            "{} decoded PCM length differs from original: got {} scalars, expected {}",
            spec.resource,
            samples.len(),
            expected
        );
        Self::new(
            samples,
            spec.channels,
            spec.sample_rate,
            spec.start_frame,
            spec.end_frame,
            spec.loop_frame,
        )
    }

    fn new(
        samples: Vec<f32>,
        channels: u16,
        rate: u32,
        start: usize,
        end: usize,
        loop_start: usize,
    ) -> Result<Self> {
        let channels =
            ChannelCount::new(channels).ok_or_else(|| anyhow::anyhow!("No PCM channels"))?;
        let sample_rate =
            SampleRate::new(rate).ok_or_else(|| anyhow::anyhow!("No PCM sample rate"))?;
        let n = usize::from(channels.get());
        ensure!(
            samples.len().is_multiple_of(n),
            "Incomplete PCM channel frame"
        );
        ensure!(
            start <= end && loop_start < end && end <= samples.len() / n,
            "Invalid original BGM range"
        );
        Ok(Self {
            pcm: Arc::new(MusicPcm {
                samples,
                channels,
                sample_rate,
                start,
                end,
                loop_start,
            }),
            cursor: start * n,
            looping: true,
        })
    }

    /// Logical elapsed time includes every loop; source position does not.
    fn frame_at(&self, elapsed: Duration) -> usize {
        let frames = elapsed.as_nanos() * u128::from(self.pcm.sample_rate.get()) / 1_000_000_000;
        let first = (self.pcm.end - self.pcm.start) as u128;
        if frames < first {
            self.pcm.start + frames as usize
        } else if !self.looping {
            self.pcm.end
        } else {
            self.pcm.loop_start
                + ((frames - first) % (self.pcm.end - self.pcm.loop_start) as u128) as usize
        }
    }
}

impl Iterator for MusicSource {
    type Item = f32;
    #[inline]
    fn next(&mut self) -> Option<f32> {
        let channels = usize::from(self.pcm.channels.get());
        if self.cursor >= self.pcm.end * channels {
            if !self.looping {
                return None;
            }
            self.cursor = self.pcm.loop_start * channels;
        }
        let sample = self.pcm.samples[self.cursor];
        self.cursor += 1;
        Some(sample)
    }
}

impl MusicSource {
    pub(super) fn set_looping(&mut self, looping: bool) {
        self.looping = looping;
    }
}

impl Source for MusicSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        self.pcm.channels
    }
    fn sample_rate(&self) -> SampleRate {
        self.pcm.sample_rate
    }
    fn total_duration(&self) -> Option<Duration> {
        (!self.looping).then(|| {
            Duration::from_secs_f64(
                (self.pcm.end - self.pcm.start) as f64 / f64::from(self.pcm.sample_rate.get()),
            )
        })
    }

    fn try_seek(&mut self, elapsed: Duration) -> Result<(), SeekError> {
        // Rodio can call seek between channel samples. Keep the next channel
        // unchanged, so a seek can never swap the left and right channels.
        let channels = usize::from(self.pcm.channels.get());
        let channel = self.cursor % channels;
        let frame = self.frame_at(elapsed);
        self.cursor = frame * channels + if frame == self.pcm.end { 0 } else { channel };
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn april29_ending_song_stops_and_restores_beyond_the_end() {
        let mut source = stereo(0, 5, 2);
        source.set_looping(false);
        assert_eq!(source.clone().count(), 10);
        assert_eq!(source.total_duration(), Some(Duration::from_millis(5)));
        source.next(); // Seek between stereo channels after reaching the end.
        source.try_seek(Duration::from_secs(100)).unwrap();
        assert_eq!(source.next(), None);
        source.try_seek(Duration::ZERO).unwrap();
        assert!(source.next().is_some());
    }

    fn stereo(start: usize, end: usize, loop_start: usize) -> MusicSource {
        let samples = (0..10)
            .flat_map(|frame| [frame as f32, 100. + frame as f32])
            .collect();
        MusicSource::new(samples, 2, 1000, start, end, loop_start).unwrap()
    }

    #[test]
    fn first_pass_and_subsequent_loops_use_separate_frame_ranges() {
        let source = stereo(1, 5, 3);
        let expected = [1, 2, 3, 4, 3, 4, 3, 4]
            .into_iter()
            .flat_map(|f| [f as f32, 100. + f as f32])
            .collect::<Vec<_>>();
        assert_eq!(source.take(expected.len()).collect::<Vec<_>>(), expected);
        // Native allows the loop to begin before the first pass start.
        let source = stereo(3, 5, 1);
        assert_eq!(
            source.step_by(2).take(8).collect::<Vec<_>>(),
            vec![3., 4., 1., 2., 3., 4., 1., 2.]
        );
    }

    #[test]
    fn restore_elapsed_matches_uninterrupted_playback_across_many_loops() {
        for frames in [0, 1, 3, 4, 5, 6, 7, 8, 99, 1000] {
            let expected = stereo(1, 5, 3)
                .skip(frames * 2)
                .take(16)
                .collect::<Vec<_>>();
            let mut restored = stereo(1, 5, 3);
            restored
                .try_seek(Duration::from_millis(frames as u64))
                .unwrap();
            assert_eq!(
                restored.take(16).collect::<Vec<_>>(),
                expected,
                "elapsed={frames}"
            );
        }
    }

    #[test]
    fn seek_between_stereo_channels_preserves_channel_and_full_future_loops() {
        let mut source = stereo(1, 5, 3);
        assert_eq!(source.next(), Some(1.)); // Next sample is right channel.
        source.try_seek(Duration::from_millis(5)).unwrap();
        assert_eq!(
            source.take(9).collect::<Vec<_>>(),
            vec![104., 3., 103., 4., 104., 3., 103., 4., 104.]
        );
        let mut source = stereo(1, 5, 3);
        source.try_seek(Duration::from_nanos(3_999_999)).unwrap();
        assert_eq!(source.next(), Some(4.)); // Integer truncation, no float rounding.
        source.try_seek(Duration::ZERO).unwrap();
        assert_eq!(source.next(), Some(101.)); // Preserve the pending right channel.
    }

    #[test]
    fn empty_or_incomplete_loop_ranges_are_rejected() {
        assert!(MusicSource::new(vec![0.; 20], 2, 1000, 0, 5, 5).is_err());
        assert!(MusicSource::new(vec![0.; 19], 2, 1000, 0, 5, 3).is_err());
        assert!(MusicSource::new(vec![0.; 20], 2, 1000, 0, 11, 3).is_err());
        assert!(MusicSource::new(vec![0.; 20], 0, 1000, 0, 5, 3).is_err());
    }
}

#[cfg(test)]
mod may_tests {
    use super::*;
    #[test]
    #[ignore = "requires local original-audio fixtures"]
    fn may01_02_new_bgm_and_op_decode_to_the_recorded_pcm_lengths() {
        for id in ["BGM25B", "OP00"] {
            let spec = specification(id);
            let raw = crate::audio::music_bytes(id);
            let mut source = MusicSource::decode(raw, spec).unwrap();
            source.set_looping(id != "OP00");
            source.try_seek(Duration::from_secs(20)).unwrap();
            assert!(source.next().is_some());
            if id == "OP00" {
                source.try_seek(Duration::from_secs(160)).unwrap();
                assert!(source.next().is_none());
            }
        }
    }
}
