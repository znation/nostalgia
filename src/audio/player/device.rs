//! The worker's output-device seam: enumerate the host's output devices and
//! open the default or a named one.
//!
//! [`rodio::DeviceSinkBuilder`] opens the default device, and a named device
//! goes through the same builder after the host enumeration matches the name
//! the settings file or the Preferences pick carries. A name no enumerated
//! device matches is an error naming it, so a stale saved line is reported
//! instead of silently opening the default.

use std::fmt::Display;

use rodio::MixerDeviceSink;
use rodio::cpal::traits::{DeviceTrait, HostTrait};

use crate::music_error::AppleMusicError;

/// Reports the host's output device names, in enumeration order.
///
/// A device whose description cannot be read is skipped rather than failing
/// the whole list, so one wedged endpoint does not hide the rest. The
/// silent fallback and test fakes keep the trait's empty-list default.
pub(in crate::audio) fn output_device_names() -> Result<Vec<String>, AppleMusicError> {
    let host = rodio::cpal::default_host();
    let devices = host.output_devices().map_err(|error| {
        AppleMusicError::new(format!("listing the output devices failed: {error}"))
    })?;
    Ok(devices
        .filter_map(|device| device.description().ok())
        .map(|description| description.name().to_string())
        .collect())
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
