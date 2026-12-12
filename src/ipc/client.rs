//! The client side of a remote-control failure: why one command could not be
//! delivered, and how that reason is reported and escaped for the terminal.

use std::io;
use std::path::Path;

use super::protocol::{Command, MAX_COMMAND_BYTES};
use crate::report_text::report_path;

/// Why [`crate::ipc::send`] could not deliver one command to the running player.
///
/// The problems need different error lines: a player that is not there, a
/// player that took the command whose reply could not be read, and a player
/// that answered but refused the command are not the same, and reporting
/// either later case as the first sends the reader looking for a process that
/// is already running.
#[derive(Debug)]
pub(crate) enum SendFailure {
    /// No player answered at the socket: the connect or write failed.
    Unreachable(io::Error),
    /// The command was written, but its reply could not be read whole (a
    /// deadline, a read error, or a reply that is not UTF-8), so whether the
    /// player took the command is unknown and it may still have been applied.
    Unanswered(io::Error),
    /// A player answered, but did not accept the command; this is its reason.
    Refused(String),
    /// The socket destination is not one this program can trust: its directory
    /// is owned by another account or writable/searchable by group or other
    /// accounts, the socket file is a symlink, or the socket belongs to
    /// another account.
    Unsafe(io::Error),
    /// The command's wire line is longer than the listener accepts, so it was
    /// refused before anything was written: `bytes` is the line's length
    /// including the trailing newline.
    Oversized {
        /// The command line's length in bytes, including its newline.
        bytes: usize,
    },
}

impl SendFailure {
    /// The one error line `main` prints for this failure, naming the socket
    /// path and which problem it was.
    pub(crate) fn report(&self, path: &Path) -> String {
        match self {
            Self::Unreachable(error) => format!(
                "nostalgia: no running player answered at {}: {error}",
                report_path(path)
            ),
            Self::Unanswered(error) => format!(
                "nostalgia: the player at {} did not acknowledge the command: {error}; \
                 it may still have been applied",
                report_path(path)
            ),
            Self::Refused(reason) => format!(
                "nostalgia: the player at {} did not accept the command: {reason}",
                report_path(path)
            ),
            Self::Unsafe(error) => format!(
                "nostalgia: refusing to send a command to {}: {error}",
                report_path(path)
            ),
            Self::Oversized { bytes } => format!(
                "nostalgia: refusing to send a command to {}: its {bytes}-byte wire line is \
                 longer than the {MAX_COMMAND_BYTES}-byte remote-control limit; shorten the value",
                report_path(path)
            ),
        }
    }
}

/// Classifies the listener's reply to `command`: `None` when it accepted the
/// command, or the reason to carry in [`SendFailure::Refused`].
///
/// The listener prefixes its reasons with `error:`, which is protocol framing
/// rather than part of the reason, so it is stripped for the client's line.
/// An empty reply means the connection closed before the listener answered;
/// both the reason and any other reply are escaped because they came from
/// whatever owns the socket, not necessarily from this program's listener.
pub(crate) fn refusal(reply: &str, command: &Command) -> Option<String> {
    let reply = reply.trim();
    if reply == format!("ok {}", command.line()) {
        return None;
    }
    if reply.is_empty() {
        return Some("the player closed the connection without a reply".to_string());
    }
    match reply.strip_prefix("error:") {
        Some(reason) if !reason.trim().is_empty() => Some(escaped_reply_reason(reason.trim())),
        Some(_) => Some("the player sent an empty error reply".to_string()),
        None => Some(format!("the player answered {reply:?}, not an acceptance")),
    }
}

/// A socket reply's reason as the client prints it: every character that
/// needs escaping (a control character, or a Unicode format character such as
/// a direction override) is debug-escaped, so the socket's owner cannot drive
/// the terminal that runs the command. Ordinary printable text, including the
/// quotes this program's own listener puts around a Debug-formatted argument,
/// is kept as-is so a normal refusal still reads naturally.
fn escaped_reply_reason(reason: &str) -> String {
    let mut escaped = String::with_capacity(reason.len());
    for character in reason.chars() {
        let debug = character.escape_debug().to_string();
        if debug == character.to_string() || matches!(character, '"' | '\'' | '\\') {
            escaped.push(character);
        } else {
            escaped.push_str(&debug);
        }
    }
    escaped
}
