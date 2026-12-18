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

/// The shared recording fetch's closure type: records each requested URL and
/// always succeeds.
type RecordingFetchFn = Box<dyn Fn(&str) -> Result<(), AppleMusicError> + Send + Sync>;

/// Builds the recording fetch stub for the command-loop tests: every
/// requested URL is recorded in the returned log, in request order, and the
/// stub always succeeds. Hand the log to the test's assertions and the stub
/// to a command-loop runner ([`run_commands`], [`serve_commands`], or
/// [`run_commands_with`]).
pub(in crate::audio::tests) fn recording_fetch() -> (Arc<Mutex<Vec<String>>>, RecordingFetchFn) {
    let fetched: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&fetched);
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        Ok(())
    };
    (fetched, Box::new(fetch))
}

/// The succeed-then-fail fetch's closure type: the first download succeeds
/// and every later one fails with the download-failure error.
type SucceedThenFailFetchFn = Box<dyn Fn(&str) -> Result<(), AppleMusicError> + Send + Sync>;

/// Builds the succeed-then-fail fetch stub for the command-loop tests: the
/// first requested URL downloads successfully and every later request fails
/// with `the preview download failed`, so a test can model a selection whose
/// preview later fails to re-download without threading a counter through
/// the test. The counter is private to the stub; no test inspects it. Hand
/// the stub to a command-loop runner ([`run_commands`], [`serve_commands`],
/// or [`run_commands_with`]).
pub(in crate::audio::tests) fn succeed_then_fail_fetch() -> SucceedThenFailFetchFn {
    let fetches = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&fetches);
    Box::new(move |_url: &str| -> Result<(), AppleMusicError> {
        if counter.fetch_add(1, Ordering::SeqCst) == 0 {
            Ok(())
        } else {
            Err(AppleMusicError::new("the preview download failed"))
        }
    })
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

mod recording_player;
pub(in crate::audio::tests) use recording_player::*;
mod source_fakes;
pub(in crate::audio::tests) use source_fakes::*;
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
