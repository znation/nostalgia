//! The worker's output-device seam: enumerate the host's output devices and
//! open the default or a named one.
//!
//! The `enumerate` child reports the host's output-device names from a bounded
//! helper thread, and the `open` child opens the default or a named device from
//! its own bounded helper thread. Each child holds its own thread name, stall
//! cap, and counter; this module re-exports their items so every caller keeps
//! reaching them through `device::`.

mod enumerate;
mod open;

pub(in crate::audio) use self::enumerate::*;
pub(crate) use self::open::set_device_failure_report;
pub(in crate::audio) use self::open::*;
