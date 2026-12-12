//! Starting the production listener from this process's environment and
//! settings location.

use std::sync::mpsc::Receiver;

use super::{listener_unresolved_socket_path_report, socket_path, spawn_listener};
use crate::report_text::report_path;
use crate::ui::Message;

/// Starts the production listener: resolves the socket path from this
/// process's environment and settings location, binds it, and starts the
/// accepting thread.
///
/// Returns the message channel the UI subscribes to, or `None` — with one
/// stderr line naming why — when no socket path resolves or the socket cannot
/// be bound. Remote control is a convenience, so a failure to start it never
/// stops the player from opening.
#[must_use]
pub(crate) fn start_listener() -> Option<Receiver<Message>> {
    let settings_path = crate::settings::file_store::FileStore::environment_path();
    let Some(path) = socket_path(
        std::env::var_os("XDG_RUNTIME_DIR"),
        settings_path.as_deref(),
    ) else {
        eprintln!("{}", listener_unresolved_socket_path_report());
        return None;
    };
    match spawn_listener(&path) {
        Ok(receiver) => Some(receiver),
        Err(error) => {
            eprintln!(
                "remote control is off: the socket at {} could not be opened: {error}",
                report_path(&path)
            );
            None
        }
    }
}
