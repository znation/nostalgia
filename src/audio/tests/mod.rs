//! Tests for the audio seam, its source adapters, the worker loop, and the
//! guarded preview download.

use super::balance::BalanceSource;
use super::equalizer::{EqSettings, EqSource};
use super::meter::{
    ANALYZER_BINS, METER_PUSH_BATCH, MeterSource, SPECTRUM_WINDOW, SpectrumMeter,
    spectrum_analyzer_bars, spectrum_bands, spectrum_waveform,
};
use super::player::format::{duration_for_source, format_for_source, preview_bitrate_kbps};
use super::player::rodio_player::RodioPlayer;
use super::player::seek::{
    SeekablePlayer, clamp_seek, seek_failure_report, seek_player, seek_target,
};
use super::player::worker::{
    Command, WorkerPlayer, await_device_ready, playback_failure_report, preload_failure_report,
    serve_commands as run_commands, serve_commands_with as run_commands_with,
};
use super::player::{
    DEVICE_OPEN_TIMEOUT, DEVICE_QUERY_TIMEOUT, WORKER_QUERY_TIMEOUT, output_devices_timeout_error,
};
use super::preview::{
    FetchedAudio, MAX_PREVIEW_BYTES, PREVIEW_TIMEOUT, PreviewCache, PublicAddressResolver,
    decode_streaming_audio_with_timeout, fetch_audio_cached, preview_agent,
    preview_agent_with_timeout, stream_agent, stream_agent_for_tests, stream_agent_with_timeout,
};
use super::*;
use crate::equalizer::BAND_COUNT;
use crate::http::{agent_with_timeout, config_with_timeout};
use crate::test_support::{
    AudioCall, PREVIEW_URL, RecordingAudio, gzip_empty_stored_blocks, gzip_zeros,
    loopback_listener, read_some_request, record_first_request, serve_one_response,
    serve_one_response_bytes,
};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rodio::source::SeekError;
/// Drives [`run_commands`] with a device-less factory, keeping the existing
/// command-loop tests' `Fn() -> P` shape: a test that models devices calls
/// [`run_commands`] directly with the device-named factory.
fn serve_commands<P, D, F>(
    receiver: mpsc::Receiver<Command>,
    create_player: impl Fn() -> P,
    fetch: F,
) where
    P: WorkerPlayer<Preview = D>,
    D: Send + 'static,
    F: Fn(&str) -> Result<D, AppleMusicError> + Send + Sync + 'static,
{
    run_commands(
        receiver,
        move |_device| Ok::<P, String>(create_player()),
        fetch,
    )
}

use rodio::{ChannelCount, Sample, SampleRate, Source};
use ureq::unversioned::resolver::Resolver;
use ureq::unversioned::transport::NextTimeout;

/// Runs every fallible [`AudioOutput`] command once, paired with the method
/// name for failure messages, so the "every command" tests cover the same
/// seam methods and cannot drift apart as the trait grows.
fn every_command(output: &dyn AudioOutput) -> Vec<(&'static str, Result<(), AppleMusicError>)> {
    vec![
        ("play", output.play(PREVIEW_URL)),
        ("preload", output.preload(PREVIEW_URL)),
        ("pause", output.pause()),
        ("resume", output.resume()),
        ("stop", output.stop()),
        ("set_volume", output.set_volume(0.4)),
        ("set_balance", output.set_balance(-0.4)),
        ("seek_by", output.seek_by(-5)),
        ("seek_to", output.seek_to(Duration::from_secs(10))),
        ("set_equalizer", output.set_equalizer(EqSnapshot::default())),
        ("set_output_device", output.set_output_device("Speakers")),
    ]
}

/// Builds a full-scale sine at `frequency`, `len` samples long.
fn sine_samples(frequency: f32, sample_rate: u32, len: usize) -> Vec<f32> {
    (0..len)
        .map(|index| (std::f32::consts::TAU * frequency * index as f32 / sample_rate as f32).sin())
        .collect()
}

/// A [`SeekablePlayer`] that reports a fixed position and records the
/// absolute target each seek asks for, so a test can pin the composition
/// in [`seek_player`] without a `rodio::Player` or an output device.
#[derive(Default)]
struct RecordingSeekPlayer {
    position: Duration,
    targets: Mutex<Vec<Duration>>,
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

fn stereo_source(samples: Vec<f32>) -> rodio::buffer::SamplesBuffer {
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
struct SeekableSource {
    samples: Vec<f32>,
    position: usize,
    seek_fails: bool,
}

impl SeekableSource {
    fn new(samples: Vec<f32>) -> Self {
        Self {
            samples,
            position: 0,
            seek_fails: false,
        }
    }

    /// A source whose `try_seek` fails without moving, so an adapter's
    /// failed-seek follow-up (or its absence) can be pinned.
    fn failing(samples: Vec<f32>) -> Self {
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

mod recording_player;
pub(in crate::audio::tests) use recording_player::*;
mod device_switch;
mod download_in_flight;
mod failed_fetch;
mod preload;
mod preview_download;
mod preview_queries;
mod preview_stream;
mod rodio_output;
mod seeking;
mod sources;
mod spectrum;
mod worker;
