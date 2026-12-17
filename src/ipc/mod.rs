//! Remote control of a running player over a Unix-domain socket.
//!
//! The first invocation listens on `$XDG_RUNTIME_DIR/nostalgia.sock` (or the
//! same file beside the settings file when the runtime directory is unset) and
//! turns each accepted line into one [`Message`](crate::ui::Message) on a channel the UI
//! subscribes to. A second invocation with a command flag ([`Command`])
//! connects, sends one canonical line, and exits. The protocol is deliberately
//! one line per connection with no state: a client that cannot connect has
//! found no reachable instance, and a line the listener cannot parse is
//! answered with an error rather than acted on. A client that cannot resolve a
//! socket path at all says so — naming the variables that resolve one — rather
//! than claiming no player is running, since the player may be running with an
//! environment this process does not share.
//!
//! The wire protocol and its parser live in [`protocol`], the client's failure
//! reporting in [`client`], path resolution in [`mod@socket_path`], the listener
//! startup in [`listener`], and the socket transport in [`unix`].

mod client;
mod listener;
mod protocol;
mod socket_path;
mod unix;

pub use protocol::{Command, SortField, ViewName, parse_line};
pub use socket_path::{SOCKET_FILE_NAME, socket_path};

pub(crate) use client::{SendFailure, refusal};
pub(crate) use listener::start_listener;
pub(crate) use protocol::{MAX_COMMAND_BYTES, MAX_REPLY_BYTES};
pub(crate) use socket_path::{
    listener_unresolved_socket_path_report, unresolved_socket_path_report,
};
pub(crate) use unix::{send, send_query, spawn_listener};

#[cfg(test)]
mod tests;
