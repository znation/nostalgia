//! The shared sine builder and the fake seek and audio sources used by
//! the source, spectrum, seek, and worker tests.

use super::*;

/// Builds a full-scale sine at `frequency`, `len` samples long.
pub(in crate::audio::tests) fn sine_samples(
    frequency: f32,
    sample_rate: u32,
    len: usize,
) -> Vec<f32> {
    (0..len)
        .map(|index| (std::f32::consts::TAU * frequency * index as f32 / sample_rate as f32).sin())
        .collect()
}

/// A [`SeekablePlayer`] that reports a fixed position and records the
/// absolute target each seek asks for, so a test can pin the composition
/// in [`seek_player`] without a `rodio::Player` or an output device.
#[derive(Default)]
pub(in crate::audio::tests) struct RecordingSeekPlayer {
    pub(in crate::audio::tests) position: Duration,
    pub(in crate::audio::tests) targets: Mutex<Vec<Duration>>,
}

impl SeekablePlayer for RecordingSeekPlayer {
    fn position(&self) -> Duration {
        self.position
    }

    fn seek_to(&self, position: Duration) -> Result<(), SeekError> {
        self.targets.lock().unwrap().push(position);
        Ok(())
    }
}

pub(in crate::audio::tests) fn stereo_source(samples: Vec<f32>) -> rodio::buffer::SamplesBuffer {
    rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(2).unwrap(),
        SampleRate::new(44_100).unwrap(),
        samples,
    )
}

/// A stereo source whose `try_seek` rewinds cleanly from any sample
/// offset. `SamplesBuffer` subtracts the current channel from the target
/// position, so seeking it to zero after an odd number of samples would
/// underflow; this source lets a test leave the channel cursor mid-frame.
pub(in crate::audio::tests) struct SeekableSource {
    samples: Vec<f32>,
    position: usize,
    seek_fails: bool,
}

impl SeekableSource {
    pub(in crate::audio::tests) fn new(samples: Vec<f32>) -> Self {
        Self {
            samples,
            position: 0,
            seek_fails: false,
        }
    }

    /// A source whose `try_seek` fails without moving, so an adapter's
    /// failed-seek follow-up (or its absence) can be pinned.
    pub(in crate::audio::tests) fn failing(samples: Vec<f32>) -> Self {
        Self {
            samples,
            position: 0,
            seek_fails: true,
        }
    }
}

impl Iterator for SeekableSource {
    type Item = Sample;

    fn next(&mut self) -> Option<Self::Item> {
        let sample = *self.samples.get(self.position)?;
        self.position += 1;
        Some(sample)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.samples.len() - self.position;
        (remaining, Some(remaining))
    }
}

impl Source for SeekableSource {
    fn current_span_len(&self) -> Option<usize> {
        Some(self.samples.len())
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::new(2).unwrap()
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(44_100).unwrap()
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f64(
            self.samples.len() as f64 / (2.0 * 44_100.0),
        ))
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        if self.seek_fails {
            return Err(SeekError::NotSupported {
                underlying_source: "SeekableSource",
            });
        }
        // rodio seeks to a frame but leaves the next sample on the same
        // channel as before the seek, so land on the target frame plus
        // the current channel instead of a frame boundary.
        let frame = (pos.as_secs_f64() * 44_100.0) as usize;
        let channel = self.position % 2;
        self.position = (frame * 2 + channel).min(self.samples.len());
        Ok(())
    }
}
