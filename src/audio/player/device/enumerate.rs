//! The worker's device enumeration: the host's output-device names, read from
//! a bounded helper thread under the shared stalled-helper cap.
//!
//! Each name is what the Preferences pick shows and what a saved
//! `audio_device=` line round-trips against; a device whose description cannot
//! be read is skipped rather than failing the whole list.

use std::io;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;

use rodio::cpal::traits::{DeviceTrait, HostTrait};

use crate::music_error::AppleMusicError;
use crate::threads::{BoundedCallFailure, run_bounded};

/// The thread name the bounded enumeration helper carries, so a panic there
/// is attributed to `nostalgia-device-list` rather than `<unnamed>`.
const DEVICE_ENUMERATION_THREAD_NAME: &str = "nostalgia-device-list";

/// The most device-enumeration helpers that may still be stuck in a platform
/// enumeration at once.
///
/// An enumeration still blocked at `DEVICE_QUERY_TIMEOUT` cannot be cancelled:
/// its helper thread, and the platform call it is inside, end only when the
/// wedged audio daemon answers. Opening Preferences and pressing `Refresh`
/// both enumerate, so a daemon that wedges every enumeration would otherwise
/// leave one abandoned thread (and its connection to the daemon) per panel
/// open or refresh for the life of the process. Once this many are
/// outstanding, another enumeration is refused at once instead of adding
/// another; the next slot frees when one of the stalled calls finally returns.
const MAX_STALLED_DEVICE_ENUMERATIONS: usize = 16;

/// The process-wide count of device-enumeration helpers still inside their
/// enumeration.
static STALLED_DEVICE_ENUMERATIONS: AtomicUsize = AtomicUsize::new(0);

/// Reports the host's output device names, in enumeration order, from a helper
/// thread under the caller's [`DEVICE_QUERY_TIMEOUT`](super::super::DEVICE_QUERY_TIMEOUT)
/// bound.
///
/// The enumeration talks to the platform audio daemon, which can wedge the
/// call indefinitely. It runs on the single-threaded audio worker, so waiting
/// for it there would leave every later Play, Stop, and query command queued
/// behind it. The helper thread is abandoned if the bound passes, exactly as
/// the streaming head read is (see `preview::stream::decode_streaming_audio_with_timeout`):
/// the worker reports the timeout and handles the next command, while the
/// helper exits whenever the platform call finally returns.
///
/// A device whose description cannot be read is skipped rather than failing
/// the whole list, so one wedged endpoint does not hide the rest. The
/// silent fallback and test fakes keep the trait's empty-list default.
pub(in crate::audio) fn output_device_names() -> Result<Vec<String>, AppleMusicError> {
    output_device_names_within(
        super::super::DEVICE_QUERY_TIMEOUT,
        enumerate_device_names,
        spawn_enumeration,
    )
}

/// The blocking platform enumeration, run on the helper thread.
fn enumerate_device_names() -> Result<Vec<String>, AppleMusicError> {
    let host = rodio::cpal::default_host();
    let devices = host.output_devices().map_err(|error| {
        AppleMusicError::new(format!("listing the output devices failed: {error}"))
    })?;
    Ok(devices
        .filter_map(|device| device.description().ok())
        .map(|description| description.name().to_string())
        .collect())
}

/// Starts the enumeration helper through the shared fallible named spawner.
fn spawn_enumeration(work: Box<dyn FnOnce() + Send>) -> io::Result<()> {
    crate::threads::spawn_named(DEVICE_ENUMERATION_THREAD_NAME, work)
}

/// [`output_device_names`] with its enumeration, spawner, and bound injected,
/// so a test can make the platform call hang without a real wedged daemon.
///
/// A refused spawn or a helper that ends without a result is reported as a
/// failure rather than falling back to the calling thread, which would put the
/// same unbounded call back on the worker.
pub(in crate::audio) fn output_device_names_within(
    timeout: Duration,
    enumerate: impl FnOnce() -> Result<Vec<String>, AppleMusicError> + Send + 'static,
    spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> io::Result<()>,
) -> Result<Vec<String>, AppleMusicError> {
    output_device_names_within_with_cap(
        timeout,
        enumerate,
        spawn,
        MAX_STALLED_DEVICE_ENUMERATIONS,
        &STALLED_DEVICE_ENUMERATIONS,
    )
}

/// [`output_device_names_within`] with its stalled-helper cap and counter
/// injected, so a test can spend the cap with blocked enumerations without
/// leaving the process-wide counter nonzero for its siblings.
///
/// The helper thread, its stalled-call slot, and the deadline are
/// [`run_bounded`]; this wrapper only words the failure as an enumeration
/// error.
pub(in crate::audio) fn output_device_names_within_with_cap(
    timeout: Duration,
    enumerate: impl FnOnce() -> Result<Vec<String>, AppleMusicError> + Send + 'static,
    spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> io::Result<()>,
    cap: usize,
    active: &'static AtomicUsize,
) -> Result<Vec<String>, AppleMusicError> {
    match run_bounded(timeout, cap, active, spawn, enumerate) {
        Ok(enumerated) => enumerated,
        Err(failure) => Err(enumeration_failure(failure, timeout)),
    }
}

/// The error for an enumeration that [`run_bounded`] did not complete: the
/// spent cap, a refused helper thread, the bound, or a helper that ended
/// without a result.
fn enumeration_failure(failure: BoundedCallFailure, timeout: Duration) -> AppleMusicError {
    match failure {
        BoundedCallFailure::AllStalled { cap } => AppleMusicError::new(format!(
            "all {cap} output-device enumerations are still stalled; refusing another until one ends"
        )),
        BoundedCallFailure::SpawnFailed(error) => AppleMusicError::new(format!(
            "starting the output-device enumeration thread failed: {error}"
        )),
        BoundedCallFailure::TimedOut => super::super::output_devices_timeout_error(timeout),
        BoundedCallFailure::Disconnected => {
            AppleMusicError::new("the output-device enumeration thread ended without a result")
        }
    }
}
