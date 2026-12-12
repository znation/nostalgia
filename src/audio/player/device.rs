//! The worker's output-device seam: enumerate the host's output devices and
//! open the default or a named one.
//!
//! [`rodio::DeviceSinkBuilder`] opens the default device, and a named device
//! goes through the same builder after the host enumeration matches the name
//! the settings file or the Preferences pick carries. A name no enumerated
//! device matches is an error naming it, so a stale saved line is reported
//! instead of silently opening the default.

use std::fmt::Display;
use std::io;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use rodio::MixerDeviceSink;
use rodio::cpal::traits::{DeviceTrait, HostTrait};

use crate::music_error::AppleMusicError;

/// The thread name the bounded enumeration helper carries, so a panic there
/// is attributed to `nostalgia-device-list` rather than `<unnamed>`.
const DEVICE_ENUMERATION_THREAD_NAME: &str = "nostalgia-device-list";

/// Reports the host's output device names, in enumeration order, from a helper
/// thread under the caller's [`DEVICE_QUERY_TIMEOUT`](super::DEVICE_QUERY_TIMEOUT)
/// bound.
///
/// The enumeration talks to the platform audio daemon, which can wedge the
/// call indefinitely. It runs on the single-threaded audio worker, so waiting
/// for it there would leave every later Play, Stop, and query command queued
/// behind it. The helper thread is abandoned if the bound passes, exactly as
/// the streaming head read is (see `preview::decode_streaming_audio_with_timeout`):
/// the worker reports the timeout and handles the next command, while the
/// helper exits whenever the platform call finally returns.
///
/// A device whose description cannot be read is skipped rather than failing
/// the whole list, so one wedged endpoint does not hide the rest. The
/// silent fallback and test fakes keep the trait's empty-list default.
pub(in crate::audio) fn output_device_names() -> Result<Vec<String>, AppleMusicError> {
    output_device_names_within(
        super::DEVICE_QUERY_TIMEOUT,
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
    let (sender, receiver) = mpsc::channel();
    if let Err(error) = spawn(Box::new(move || {
        let _ = sender.send(enumerate());
    })) {
        return Err(AppleMusicError::new(format!(
            "starting the output-device enumeration thread failed: {error}"
        )));
    }
    match receiver.recv_timeout(timeout) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => Err(super::output_devices_timeout_error(timeout)),
        Err(RecvTimeoutError::Disconnected) => Err(AppleMusicError::new(
            "the output-device enumeration thread ended without a result",
        )),
    }
}

/// Opens the host's default output device.
///
/// The worker's first player uses this, so a machine with no device still
/// reports the failure through the startup readiness channel.
pub(in crate::audio) fn open_default_device() -> Result<MixerDeviceSink, String> {
    rodio::DeviceSinkBuilder::open_default_sink()
        .map_err(|error| format!("opening the default output device failed: {error}"))
}

/// Opens the output device `name` names, or reports an error naming it.
///
/// The name is matched exactly against the host's enumerated descriptions,
/// the same strings [`output_device_names`] returns, so a saved or picked
/// name round-trips. The opened sink must outlive the player built on its
/// mixer; the worker's player type holds it beside the `rodio::Player`.
pub(in crate::audio) fn open_named_device(name: &str) -> Result<MixerDeviceSink, String> {
    let host = rodio::cpal::default_host();
    let devices = host
        .output_devices()
        .map_err(|error| format!("listing the output devices to find {name:?} failed: {error}"))?;
    for device in devices {
        let matches = device
            .description()
            .is_ok_and(|description| description.name() == name);
        if !matches {
            continue;
        }
        return rodio::DeviceSinkBuilder::from_device(device)
            .map_err(|error| format!("opening output device {name:?} failed: {error}"))?
            .open_sink_or_fallback()
            .map_err(|error| format!("opening output device {name:?} failed: {error}"));
    }
    Err(format!("no output device named {name:?}"))
}

/// The stderr report for a refused device selection: names the device (or
/// the default when `name` is empty) and the cause. Pure, like the other
/// report helpers, so the contract is testable without capturing stderr.
pub(crate) fn set_device_failure_report(name: &str, error: &impl Display) -> String {
    if name.is_empty() {
        format!("selecting the default output device failed: {error}")
    } else {
        format!("selecting output device {name:?} failed: {error}")
    }
}
