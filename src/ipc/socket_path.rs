//! Resolving the remote-control socket path from the environment, and the
//! error lines for when no path resolves.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
/// The socket file's name inside the runtime (or settings) directory.
pub const SOCKET_FILE_NAME: &str = "nostalgia.sock";

/// The environment variables that between them resolve a remote-control socket
/// path: the runtime directory names the socket's directory, and the settings
/// path — itself resolved from the override, the XDG config directory or home —
/// names the directory the socket falls back to.
const SOCKET_PATH_VARIABLES: &str =
    "XDG_RUNTIME_DIR, NOSTALGIA_SETTINGS_PATH, XDG_CONFIG_HOME or HOME";

/// The error line `main` prints when a client cannot resolve a socket path.
///
/// The player may be running, so this does not claim none is: it names the
/// variables that resolve the path and says the values must match the ones the
/// player was started with. Without that, a shell launched outside a desktop
/// session (no `XDG_RUNTIME_DIR`, no settings location) reports the running
/// player as absent and leaves the reader with no fix.
pub(crate) fn unresolved_socket_path_report() -> String {
    format!(
        "nostalgia: no player is reachable: no remote-control socket path could be resolved from \
         this environment; set {SOCKET_PATH_VARIABLES} to the values the player was started with"
    )
}

/// The line the player prints when it starts with no resolvable remote-control
/// socket path.
///
/// Remote control is optional, so this says it is off for the run rather than
/// failing the launch. It names the same variables as the client's report and
/// asks for a restart, since changing them only takes effect on the next run.
pub(crate) fn listener_unresolved_socket_path_report() -> String {
    format!(
        "remote control is off: no socket path resolved from this environment; set \
         {SOCKET_PATH_VARIABLES}, then restart so the player and a client resolve the same path"
    )
}

/// The socket path for the resolved environment: `$XDG_RUNTIME_DIR` joined
/// with [`SOCKET_FILE_NAME`], or else the same file beside the settings file.
///
/// An empty or relative `xdg_runtime_dir` is ignored (the XDG Base Directory
/// specification requires an absolute path for it), falling through to the
/// settings directory. `None` when neither resolves, which turns remote
/// control off for the run instead of leaving a socket somewhere unpredictable.
#[must_use]
pub fn socket_path(
    xdg_runtime_dir: Option<OsString>,
    settings_path: Option<&Path>,
) -> Option<PathBuf> {
    let runtime = xdg_runtime_dir
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    if let Some(runtime) = runtime {
        return Some(runtime.join(SOCKET_FILE_NAME));
    }
    settings_path
        .and_then(Path::parent)
        .filter(|parent| !parent.as_os_str().is_empty())
        .map(|parent| parent.join(SOCKET_FILE_NAME))
}
