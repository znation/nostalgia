//! The worker's device open: the default and named device opens, each run on a
//! bounded helper thread, plus their timeout and no-match errors and the
//! refused-selection report.
//!
//! A named open matches exactly against the host's enumerated descriptions, so
//! a saved or picked name round-trips; a name no device answers is reported
//! instead of silently opening the default.

use std::fmt::Display;
use std::io;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;

use rodio::MixerDeviceSink;
use rodio::cpal::traits::{DeviceTrait, HostTrait};

use crate::threads::{BoundedCallFailure, run_bounded};

/// The thread name the bounded device-open helper carries, so a panic there is
/// attributed to `nostalgia-device-open` rather than `<unnamed>`.
const DEVICE_OPEN_THREAD_NAME: &str = "nostalgia-device-open";

/// The most device-open helpers that may still be stuck in a platform open at
/// once.
///
/// An open still blocked at `DEVICE_OPEN_TIMEOUT` cannot be cancelled: its
/// helper thread, and the platform call it is inside, end only when the
/// wedged audio daemon answers. The worker opens the default device again for every
/// later play, so a daemon that wedges every open would otherwise leave one
/// abandoned thread (and its connection to the daemon) per play for the life
/// of the process. Once this many are outstanding, another open is refused at
/// once instead of adding another; the next slot frees when one of the stalled
/// calls finally returns.
const MAX_STALLED_DEVICE_OPENS: usize = 16;

/// The process-wide count of device-open helpers still inside their open.
static STALLED_DEVICE_OPENS: AtomicUsize = AtomicUsize::new(0);

/// Opens the host's default output device under
/// [`DEVICE_OPEN_TIMEOUT`](super::super::DEVICE_OPEN_TIMEOUT).
///
/// The worker's first player uses this, so a machine with no device still
/// reports the failure through the startup readiness channel. The open itself
/// runs on its own helper thread (see [`open_device_within`]), so a platform
/// audio daemon that wedges the open bounds the wait instead of stranding the
/// worker.
pub(in crate::audio) fn open_default_device() -> Result<MixerDeviceSink, String> {
    open_device_within(
        super::super::DEVICE_OPEN_TIMEOUT,
        None,
        open_default_device_now,
        spawn_device_open,
    )
}

/// The blocking platform open of the default device, run on the helper thread.
fn open_default_device_now() -> Result<MixerDeviceSink, String> {
    rodio::DeviceSinkBuilder::open_default_sink()
        .map_err(|error| format!("opening the default output device failed: {error}"))
}

/// Opens the output device `name` names, or reports an error naming it, under
/// [`DEVICE_OPEN_TIMEOUT`](super::super::DEVICE_OPEN_TIMEOUT).
///
/// The name is matched exactly against the host's enumerated descriptions,
/// the same strings [`output_device_names`](super::output_device_names) returns, so a saved or
/// picked name round-trips. A name no device answers is an error naming it
/// ([`no_matching_device_error`]); when the host reported any descriptions,
/// the error also lists those names, so a typo or a renamed device says what
/// could have been picked instead, and it counts any devices whose
/// descriptions the host could not read. The opened sink must outlive the player
/// built on its mixer; the worker's player type holds it beside the
/// `rodio::Player`. Like the default open, the blocking call runs on its own
/// helper thread, so a wedged daemon cannot leave the worker stuck inside it.
pub(in crate::audio) fn open_named_device(name: &str) -> Result<MixerDeviceSink, String> {
    let owned = name.to_string();
    open_device_within(
        super::super::DEVICE_OPEN_TIMEOUT,
        Some(name),
        move || open_named_device_now(&owned),
        spawn_device_open,
    )
}

/// The blocking platform open of the named device, run on the helper thread.
fn open_named_device_now(name: &str) -> Result<MixerDeviceSink, String> {
    let host = rodio::cpal::default_host();
    let devices = host
        .output_devices()
        .map_err(|error| format!("listing the output devices to find {name:?} failed: {error}"))?;
    let mut available = Vec::new();
    let mut unnamed = 0;
    for device in devices {
        let Ok(description) = device.description() else {
            unnamed += 1;
            continue;
        };
        let device_name = description.name().to_string();
        if device_name != name {
            available.push(device_name);
            continue;
        }
        return rodio::DeviceSinkBuilder::from_device(device)
            .map_err(|error| format!("opening output device {name:?} failed: {error}"))?
            .open_sink_or_fallback()
            .map_err(|error| format!("opening output device {name:?} failed: {error}"));
    }
    Err(no_matching_device_error(name, &available, unnamed))
}

/// The error for a picked name no enumerated device matches: the requested
/// name, and the descriptions the host did report so the reader can see the
/// spelling or the renamed device to pick instead. Each name is
/// `Debug`-formatted, so a control or format character in a device
/// description reaches the Preferences row and stderr escaped instead of raw.
/// `unnamed` counts the enumerated devices whose descriptions the host could
/// not read; when it is nonzero the error counts them too, so a saved name
/// that matched no readable description does not look like the device simply
/// vanished. An empty description list (the host described none, or every
/// description was unreadable) leaves the message at the requested name alone.
pub(in crate::audio) fn no_matching_device_error(
    name: &str,
    available: &[String],
    unnamed: usize,
) -> String {
    let mut message = if available.is_empty() {
        format!("no output device named {name:?}")
    } else {
        let names = available
            .iter()
            .map(|device| format!("{device:?}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("no output device named {name:?}; available output devices: {names}")
    };
    match unnamed {
        0 => {}
        1 => message.push_str("; 1 output device could not be named"),
        count => message.push_str(&format!("; {count} output devices could not be named")),
    }
    message
}

/// Starts the device-open helper through the shared fallible named spawner.
fn spawn_device_open(work: Box<dyn FnOnce() + Send>) -> io::Result<()> {
    crate::threads::spawn_named(DEVICE_OPEN_THREAD_NAME, work)
}

/// The error a device open reports when its helper misses `timeout`:
/// `name` is the picked device, or `None` for the host default.
pub(in crate::audio) fn device_open_timeout_error(name: Option<&str>, timeout: Duration) -> String {
    match name {
        Some(name) => format!("opening output device {name:?} timed out after {timeout:?}"),
        None => format!("opening the default output device timed out after {timeout:?}"),
    }
}

/// [`open_default_device`] and [`open_named_device`] with the open, its
/// spawner, and the bound injected, so a test can make the platform call hang
/// without a real wedged daemon.
///
/// The open talks to the platform audio daemon, which can block indefinitely.
/// It runs on the single-threaded audio worker, where waiting for it would
/// leave every later Play, Stop, Pause, gain change, and query queued behind
/// it for the rest of the session. The helper thread is abandoned when the
/// bound passes, exactly as the device enumeration is: the open reports its
/// timeout and the worker handles the next command — leaving the current
/// device playing when this was a `SetDevice` — while the helper exits when the
/// platform call finally returns, and a sink that call opened is dropped on the
/// helper rather than installed late.
///
/// A refused spawn or a helper that ends without a result counts as an open
/// failure — never a reason to fall back to the calling thread, which would put
/// the same unbounded call back on the worker.
pub(in crate::audio) fn open_device_within<T: Send + 'static>(
    timeout: Duration,
    name: Option<&str>,
    open: impl FnOnce() -> Result<T, String> + Send + 'static,
    spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> io::Result<()>,
) -> Result<T, String> {
    open_device_within_with_cap(
        timeout,
        name,
        open,
        spawn,
        MAX_STALLED_DEVICE_OPENS,
        &STALLED_DEVICE_OPENS,
    )
}

/// [`open_device_within`] with its stalled-helper cap and counter injected, so
/// a test can spend the cap with blocked opens without leaving the process-wide
/// counter nonzero for its siblings.
///
/// The helper thread, its stalled-call slot, and the deadline are
/// [`run_bounded`]; this wrapper only words the failure as a refused open.
pub(in crate::audio) fn open_device_within_with_cap<T: Send + 'static>(
    timeout: Duration,
    name: Option<&str>,
    open: impl FnOnce() -> Result<T, String> + Send + 'static,
    spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> io::Result<()>,
    cap: usize,
    active: &'static AtomicUsize,
) -> Result<T, String> {
    match run_bounded(timeout, cap, active, spawn, open) {
        Ok(opened) => opened,
        Err(failure) => Err(open_failure(failure, name, timeout)),
    }
}

/// The error for an open that [`run_bounded`] did not complete: the spent cap,
/// a refused helper thread, the bound, or a helper that ended without a
/// result.
fn open_failure(failure: BoundedCallFailure, name: Option<&str>, timeout: Duration) -> String {
    match failure {
        BoundedCallFailure::AllStalled { cap } => {
            format!(
                "all {cap} output-device opens are still stalled; refusing another until one ends"
            )
        }
        BoundedCallFailure::SpawnFailed(error) => {
            format!("starting the output-device open thread failed: {error}")
        }
        BoundedCallFailure::TimedOut => device_open_timeout_error(name, timeout),
        BoundedCallFailure::Disconnected => {
            "the output-device open thread ended without a result".to_string()
        }
    }
}

/// The stderr report for a refused device selection: names the picked device,
/// or says the default when `device` is `None`, and the cause. Taking the
/// device as the same [`Option`] the open takes (rather than a `&str` whose
/// empty value means the default) keeps a caller from labelling a failed
/// default open with a quoted empty name. Pure, like the other report helpers,
/// so the contract is testable without capturing stderr.
pub(crate) fn set_device_failure_report(device: Option<&str>, error: &impl Display) -> String {
    match device {
        Some(name) => format!("selecting output device {name:?} failed: {error}"),
        None => format!("selecting the default output device failed: {error}"),
    }
}
