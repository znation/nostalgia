//! Remote control of a running player over a Unix-domain socket.
//!
//! The first invocation listens on `$XDG_RUNTIME_DIR/nostalgia.sock` (or the
//! same file beside the settings file when the runtime directory is unset) and
//! turns each accepted line into one [`Message`] on a channel the UI
//! subscribes to. A second invocation with a command flag ([`Command`])
//! connects, sends one canonical line, and exits. The protocol is deliberately
//! one line per connection with no state: a client that cannot connect has
//! found no reachable instance, and a line the listener cannot parse is
//! answered with an error rather than acted on. A client that cannot resolve a
//! socket path at all says so — naming the variables that resolve one — rather
//! than claiming no player is running, since the player may be running with an
//! environment this process does not share.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

use crate::settings::{MAX_FADE_OUT_SECS, MIN_FADE_OUT_SECS, VisualizerMode};
use crate::ui::Message;

/// The socket file's name inside the runtime (or settings) directory.
pub const SOCKET_FILE_NAME: &str = "nostalgia.sock";

/// The longest command line the listener accepts, in bytes. A local client is
/// still an untrusted input: without a cap, one connection could make the
/// player buffer without bound before the line ended. The cap leaves room for
/// a `play-url` line, which carries a whole URL after its name.
const MAX_COMMAND_BYTES: usize = 4096;

/// The longest reply the client reads, in bytes. An acceptance echoes the
/// whole command line (`ok <command>`), so the cap is the command cap plus the
/// `ok ` prefix and newline; a server that never closes the connection still
/// cannot make the client wait on an unbounded read.
const MAX_REPLY_BYTES: u64 = MAX_COMMAND_BYTES as u64 + 16;

/// One remote-control command a second invocation can send to a running
/// player. The set mirrors the transport and window controls Winamp 2.x's
/// `/PLAY`, `/NEXT`, … switches drive; the two window commands toggle their
/// separate window open or closed, the equalizer and library panel commands
/// toggle their docked main-window sections, and the repeat, shuffle,
/// stop-after-current, manual-advance, always-on-top, time-display, and
/// autoscroll commands toggle their flags, the fade-stop command runs the
/// player's graceful fade-out and stop, the fade-out command stores a chosen
/// fade length and then runs that same stop, and the seek-back and seek-forward
/// commands step the preview by the arrows' five seconds, exactly as the local
/// controls do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Start or resume playback.
    Play,
    /// Pause a playing preview (or resume a paused one).
    Pause,
    /// Stop playback.
    Stop,
    /// Fade the playing preview out over the saved fade length and then stop,
    /// like Shift+V, a Shift-held Stop click, and the OPTIONS
    /// `Stop with fadeout` row.
    FadeStop,
    /// Exit the running player, through the same path as the title bar's
    /// close button.
    Quit,
    /// Step to the next track in the showing list.
    Next,
    /// Step to the previous track (or restart it, like the Previous button).
    Previous,
    /// Step to the first track of the next album in the showing list.
    NextAlbum,
    /// Step to the first track of the previous album in the showing list.
    PreviousAlbum,
    /// Step to the first track of the showing list, like Ctrl+Z and the
    /// OPTIONS `Start of list` row.
    FirstTrack,
    /// Step to the last track of the showing list, like Ctrl+B and the
    /// OPTIONS `End of list` row.
    LastTrack,
    /// Roll the window up into shade mode.
    Shade,
    /// Restore a shaded window.
    Unshade,
    /// Toggle the separate playlist editor window open or closed.
    PlaylistWindow,
    /// Toggle the separate visualization window open or closed.
    VisualizationWindow,
    /// Show or hide the docked equalizer section, like the `EQ` button, the
    /// `E` key, Alt+G, and the OPTIONS row.
    EqualizerPanel,
    /// Show or hide the docked library section, like the OPTIONS row.
    LibraryPanel,
    /// Toggle the Repeat flag, like the transport button and its key.
    Repeat,
    /// Toggle the Shuffle flag, like the transport button and its key.
    Shuffle,
    /// Arm or disarm "Stop after current", like Ctrl+V and its OPTIONS row.
    StopAfterCurrent,
    /// Toggle the Manual playlist advance flag, like its OPTIONS row.
    ManualAdvance,
    /// Toggle whether the window stays above other windows.
    AlwaysOnTop,
    /// Toggle the large readout between elapsed and remaining time, like
    /// clicking it or pressing Ctrl+T.
    TimeDisplay,
    /// Toggle whether the Now Playing title scrolls on its own, like the
    /// OPTIONS menu's Autoscroll song name row.
    Autoscroll,
    /// Set the volume, as a percentage from 0 (silent) to 100 (full).
    Volume(u8),
    /// Set the balance, as a percentage from 0 (hard left) through 50 (center)
    /// to 100 (hard right).
    Balance(u8),
    /// Seek the loaded preview to a whole number of seconds from its start.
    Seek(u64),
    /// Seek the loaded preview five seconds back, like the Left arrow, keypad
    /// 7, and the OPTIONS `Back 5 seconds` row.
    SeekBack,
    /// Seek the loaded preview five seconds forward, like the Right arrow,
    /// keypad 9, and the OPTIONS `Fwd 5 seconds` row.
    SeekForward,
    /// Store a fade length from 1 to 10 seconds and then fade the playing
    /// preview out over it and stop, like Shift+V.
    FadeOut(u8),
    /// Select the LCD visualizer's drawing: the spectrum's bars, the
    /// oscilloscope, or hidden.
    Visualizer(VisualizerMode),
    /// Open the Play URL panel seeded with a URL and play it through the same
    /// `AppleMusicService::play_url` path the panel's `Save` uses.
    PlayUrl(String),
}

impl Command {
    /// The canonical wire line for this command: the listener parses exactly
    /// this spelling (such as `first-track` or `last-track`), so a client never
    /// sends a form the listener would reject.
    #[must_use]
    pub fn line(&self) -> String {
        match self {
            Self::Play => "play".to_string(),
            Self::Pause => "pause".to_string(),
            Self::Stop => "stop".to_string(),
            Self::FadeStop => "fade-stop".to_string(),
            Self::Quit => "quit".to_string(),
            Self::Next => "next".to_string(),
            Self::Previous => "prev".to_string(),
            Self::NextAlbum => "next-album".to_string(),
            Self::PreviousAlbum => "prev-album".to_string(),
            Self::FirstTrack => "first-track".to_string(),
            Self::LastTrack => "last-track".to_string(),
            Self::Shade => "shade".to_string(),
            Self::Unshade => "unshade".to_string(),
            Self::PlaylistWindow => "playlist-window".to_string(),
            Self::VisualizationWindow => "visualization-window".to_string(),
            Self::EqualizerPanel => "equalizer".to_string(),
            Self::LibraryPanel => "library".to_string(),
            Self::Repeat => "repeat".to_string(),
            Self::Shuffle => "shuffle".to_string(),
            Self::StopAfterCurrent => "stop-after-current".to_string(),
            Self::ManualAdvance => "manual-advance".to_string(),
            Self::AlwaysOnTop => "always-on-top".to_string(),
            Self::TimeDisplay => "time-display".to_string(),
            Self::Autoscroll => "autoscroll".to_string(),
            Self::Volume(level) => format!("volume {level}"),
            Self::Balance(level) => format!("balance {level}"),
            Self::Seek(seconds) => format!("seek {seconds}"),
            Self::SeekBack => "seek-back".to_string(),
            Self::SeekForward => "seek-forward".to_string(),
            Self::FadeOut(seconds) => format!("fade-out {seconds}"),
            Self::Visualizer(mode) => format!("visualizer {}", mode.key()),
            Self::PlayUrl(url) => format!("play-url {url}"),
        }
    }

    /// The [`Message`] this command delivers to the running player. The
    /// transport, window, panel, fade, and edge-jump messages are the same ones
    /// the on-screen controls and keyboard send, so a remote command cannot
    /// drift from local behavior.
    #[must_use]
    pub(crate) fn message(&self) -> Message {
        match self {
            Self::Play => Message::Play,
            Self::Pause => Message::Pause,
            Self::Stop => Message::Stop,
            Self::FadeStop => Message::FadeOutAndStop,
            // Quit is the title bar's close button: the same `Message::CloseWindow`
            // the `✕` publishes, so a remote quit exits through one path.
            Self::Quit => Message::CloseWindow,
            Self::Next => Message::NextTrack,
            Self::Previous => Message::PreviousTrack,
            Self::NextAlbum => Message::NextAlbum,
            Self::PreviousAlbum => Message::PreviousAlbum,
            Self::FirstTrack => Message::FirstTrack,
            Self::LastTrack => Message::LastTrack,
            Self::Shade => Message::SetWindowShade(true),
            Self::Unshade => Message::SetWindowShade(false),
            Self::PlaylistWindow => Message::TogglePlaylistWindow,
            Self::VisualizationWindow => Message::ToggleVisualizationWindow,
            Self::EqualizerPanel => Message::ToggleEqualizerPanel,
            Self::LibraryPanel => Message::ToggleLibraryPanel,
            Self::Repeat => Message::ToggleRepeat,
            Self::Shuffle => Message::ToggleShuffle,
            Self::StopAfterCurrent => Message::ToggleStopAfterCurrent,
            Self::ManualAdvance => Message::ToggleManualAdvance,
            Self::AlwaysOnTop => Message::ToggleAlwaysOnTop,
            Self::TimeDisplay => Message::ToggleTimeDisplay,
            Self::Autoscroll => Message::ToggleAutoscroll,
            // The player's volume is a 0.0–1.0 fraction; the wire uses the
            // same 0–100 percentage the slider shows.
            Self::Volume(level) => Message::VolumeChange(f32::from(*level) / 100.0),
            // The player's balance is a -1.0 (left) to 1.0 (right) fraction;
            // the wire uses 0–100 with 50 as the center the slider snaps to.
            Self::Balance(level) => Message::BalanceChange(f32::from(*level) / 50.0 - 1.0),
            Self::Seek(seconds) => Message::RemoteSeek(*seconds),
            Self::SeekBack => Message::SeekBackward,
            Self::SeekForward => Message::SeekForward,
            Self::FadeOut(seconds) => Message::RemoteFadeOut(*seconds),
            Self::Visualizer(mode) => Message::SetVisualizerMode(*mode),
            Self::PlayUrl(url) => Message::PlayUrlRemote(url.clone()),
        }
    }
}

/// Parses one socket line into a [`Command`].
///
/// The grammar is one command per line: a lower-case command name, for
/// [`Command::Volume`] and [`Command::Balance`] one whole-number level from 0
/// to 100, for [`Command::Seek`] one non-negative whole number of seconds, for
/// [`Command::FadeOut`] one whole number of seconds from
/// [`MIN_FADE_OUT_SECS`] to [`MAX_FADE_OUT_SECS`], for
/// [`Command::Visualizer`] one of the three mode words, and for
/// [`Command::PlayUrl`] the whole remainder of the line after the name,
/// trimmed, so a URL's own spaces and punctuation survive. The panel commands
/// [`Command::EqualizerPanel`], [`Command::LibraryPanel`], [`Command::FadeStop`],
/// [`Command::FirstTrack`], [`Command::LastTrack`], and the relative seeks
/// [`Command::SeekBack`] and [`Command::SeekForward`], take no argument, like
/// the other toggles. Surrounding
/// whitespace (including the client's trailing newline) is ignored, but a
/// missing or extra argument is refused rather than guessed at, so a garbled
/// line cannot act as a different command.
///
/// # Errors
///
/// Returns the reason the line is not a command, ready to send back to the
/// client: an empty line, an unknown command name, a `play-url` with no URL or
/// a URL containing a control character, a volume or balance level that is not
/// a whole number from 0 to 100, a seek position that is not a non-negative
/// whole number of seconds, a fade-out length that is not a whole number from
/// 1 to 10 seconds, a visualizer mode that is not one of the three accepted
/// words, or an argument after a command that takes none.
pub fn parse_line(line: &str) -> Result<Command, String> {
    let trimmed = line.trim();
    // A URL carries its own punctuation and may contain spaces, so `play-url`
    // takes the whole remainder rather than the next whitespace-delimited
    // word. Any other name still falls through to the one-word grammar below.
    if trimmed == "play-url" {
        return Err("play-url needs a URL".to_string());
    }
    if let Some(rest) = trimmed.strip_prefix("play-url")
        && rest.starts_with(char::is_whitespace)
    {
        let url = rest.trim();
        // The line carries one command, and the URL is taken whole, so a
        // control character inside it (after the surrounding whitespace is
        // trimmed) cannot ride the protocol: a newline would split the line,
        // and any other control would reach the UI and the reply echo raw.
        if url.chars().any(char::is_control) {
            return Err("play-url takes a URL with no control characters".to_string());
        }
        return Ok(Command::PlayUrl(url.to_string()));
    }
    let mut parts = line.split_whitespace();
    let Some(name) = parts.next() else {
        return Err("empty command".to_string());
    };
    let command = match name {
        "play" => Command::Play,
        "pause" => Command::Pause,
        "stop" => Command::Stop,
        "fade-stop" => Command::FadeStop,
        "quit" => Command::Quit,
        "next" => Command::Next,
        "prev" => Command::Previous,
        "next-album" => Command::NextAlbum,
        "prev-album" => Command::PreviousAlbum,
        "first-track" => Command::FirstTrack,
        "last-track" => Command::LastTrack,
        "shade" => Command::Shade,
        "unshade" => Command::Unshade,
        "playlist-window" => Command::PlaylistWindow,
        "visualization-window" => Command::VisualizationWindow,
        "equalizer" => Command::EqualizerPanel,
        "library" => Command::LibraryPanel,
        "repeat" => Command::Repeat,
        "shuffle" => Command::Shuffle,
        "stop-after-current" => Command::StopAfterCurrent,
        "manual-advance" => Command::ManualAdvance,
        "always-on-top" => Command::AlwaysOnTop,
        "time-display" => Command::TimeDisplay,
        "autoscroll" => Command::Autoscroll,
        "volume" => {
            let Some(value) = parts.next() else {
                return Err("volume needs a level from 0 to 100".to_string());
            };
            let level: u8 = value.parse().map_err(|_| {
                format!("volume level {value:?} is not a whole number from 0 to 100")
            })?;
            if level > 100 {
                return Err(format!(
                    "volume level {value:?} is above 100; the volume range is 0 to 100"
                ));
            }
            Command::Volume(level)
        }
        "balance" => {
            let Some(value) = parts.next() else {
                return Err("balance needs a level from 0 to 100".to_string());
            };
            let level: u8 = value.parse().map_err(|_| {
                format!("balance level {value:?} is not a whole number from 0 to 100")
            })?;
            if level > 100 {
                return Err(format!(
                    "balance level {value:?} is above 100; the balance range is 0 to 100"
                ));
            }
            Command::Balance(level)
        }
        "seek" => {
            let Some(value) = parts.next() else {
                return Err("seek needs a position in whole seconds".to_string());
            };
            let seconds: u64 = value.parse().map_err(|_| {
                format!("seek position {value:?} is not a non-negative whole number of seconds")
            })?;
            Command::Seek(seconds)
        }
        "seek-back" => Command::SeekBack,
        "seek-forward" => Command::SeekForward,
        "fade-out" => {
            let Some(value) = parts.next() else {
                return Err("fade-out needs a length from 1 to 10 seconds".to_string());
            };
            let seconds: u8 = value.parse().map_err(|_| {
                format!("fade-out length {value:?} is not a whole number from 1 to 10 seconds")
            })?;
            if !(MIN_FADE_OUT_SECS..=MAX_FADE_OUT_SECS).contains(&seconds) {
                return Err(format!(
                    "fade-out length {value:?} is not a whole number from 1 to 10 seconds"
                ));
            }
            Command::FadeOut(seconds)
        }
        "visualizer" => {
            let Some(value) = parts.next() else {
                return Err("visualizer needs one of spectrum, scope, or off".to_string());
            };
            let Some(mode) = VisualizerMode::from_key(value) else {
                return Err(format!(
                    "visualizer mode {value:?} is not one of spectrum, scope, or off"
                ));
            };
            Command::Visualizer(mode)
        }
        other => return Err(format!("unknown command {other:?}")),
    };
    if let Some(extra) = parts.next() {
        return Err(format!("unexpected argument {extra:?} after {name:?}"));
    }
    Ok(command)
}

/// Why [`send`] could not deliver one command to the running player.
///
/// The two problems need different error lines: a player that is not there
/// and a player that answered but refused the command are not the same, and
/// reporting the second as the first sends the reader looking for a process
/// that is already running.
#[derive(Debug)]
pub(crate) enum SendFailure {
    /// No player answered at the socket: the connect, write, or read failed.
    Unreachable(io::Error),
    /// A player answered, but did not accept the command; this is its reason.
    Refused(String),
}

impl SendFailure {
    /// The one error line `main` prints for this failure, naming the socket
    /// path and which of the two problems it was.
    pub(crate) fn report(&self, path: &Path) -> String {
        match self {
            Self::Unreachable(error) => format!(
                "nostalgia: no running player answered at {}: {error}",
                path.display()
            ),
            Self::Refused(reason) => format!(
                "nostalgia: the player at {} did not accept the command: {reason}",
                path.display()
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
fn refusal(reply: &str, command: &Command) -> Option<String> {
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
                path.display()
            );
            None
        }
    }
}

#[cfg(unix)]
pub(crate) use unix::{send, spawn_listener};
#[cfg(not(unix))]
pub(crate) use unix::{send, spawn_listener};

#[cfg(unix)]
mod unix {
    use std::io::{self, Read, Write};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::Path;
    use std::sync::mpsc::{Receiver, Sender};
    use std::time::{Duration, Instant};

    use super::{MAX_COMMAND_BYTES, MAX_REPLY_BYTES, Message, SendFailure};

    /// How long one client gets to send its line or read its reply. A client
    /// that connects and then stalls must not hold the accepting thread, which
    /// serves one connection at a time.
    const IO_TIMEOUT: Duration = Duration::from_secs(2);

    /// How long the listener pauses after an `accept` failure before trying
    /// again.
    ///
    /// A failure such as file-descriptor exhaustion (`EMFILE`) persists until
    /// something frees a descriptor, so retrying immediately would spin the
    /// listener thread at full CPU for as long as the condition lasts. The
    /// pause keeps the retry cheap while still recovering on its own; the
    /// failure is reported once per streak so it cannot flood stderr.
    const ACCEPT_RETRY_DELAY: Duration = Duration::from_millis(100);

    /// The thread name a panic in the listener is attributed to.
    const LISTENER_THREAD_NAME: &str = "nostalgia-ipc-listener";

    /// Binds `path` and starts a named thread that turns each accepted line
    /// into a [`Message`] on the returned channel.
    ///
    /// A socket file left by a dead player is replaced only after probing it:
    /// if another player answers a connection, binding fails with
    /// [`io::ErrorKind::AddrInUse`] rather than stealing the live socket. The
    /// file is created with mode `0600`, so only this user can connect.
    ///
    /// # Errors
    ///
    /// Returns the I/O error from creating the parent directory, binding the
    /// socket, setting its permissions, or starting the listener thread.
    pub(crate) fn spawn_listener(path: &Path) -> io::Result<Receiver<Message>> {
        let listener = bind(path)?;
        let (sender, receiver) = std::sync::mpsc::channel();
        if let Err(error) =
            crate::threads::spawn_named(LISTENER_THREAD_NAME, move || serve(&listener, &sender))
        {
            let _ = std::fs::remove_file(path);
            return Err(error);
        }
        Ok(receiver)
    }

    fn bind(path: &Path) -> io::Result<UnixListener> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            // The fallback socket sits beside the settings file, so the
            // listener may create the settings tree before the first save
            // does. Build it owner-only like the save and the browse cache:
            // the default umask can make a new directory group-writable, and
            // the save deliberately leaves an existing directory's mode alone
            // before refusing to write a token-bearing file into it.
            crate::settings::file_store::create_owner_only_dir(parent)?;
        }
        let listener = match UnixListener::bind(path) {
            Ok(listener) => listener,
            Err(error) if error.kind() == io::ErrorKind::AddrInUse => {
                if UnixStream::connect(path).is_ok() {
                    return Err(io::Error::new(
                        io::ErrorKind::AddrInUse,
                        format!("another player is already listening at {}", path.display()),
                    ));
                }
                // The probe failed, so the file is a stale socket from a
                // player that exited without cleaning up; replace it.
                std::fs::remove_file(path)?;
                UnixListener::bind(path)?
            }
            Err(error) => return Err(error),
        };
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
        Ok(listener)
    }

    fn serve(listener: &UnixListener, sender: &Sender<Message>) {
        serve_connections(
            listener.incoming(),
            sender,
            |error| eprintln!("{}", accept_failure_report(error)),
            || std::thread::sleep(ACCEPT_RETRY_DELAY),
        );
    }

    /// Serves each connection the iterator yields, with the accept error
    /// report and retry pause injected so a test can drive a failure without
    /// relying on the OS to produce one.
    pub(super) fn serve_connections<I, R, P>(
        connections: I,
        sender: &Sender<Message>,
        mut report: R,
        mut pause: P,
    ) where
        I: IntoIterator<Item = io::Result<UnixStream>>,
        R: FnMut(&io::Error),
        P: FnMut(),
    {
        let mut reported = false;
        for connection in connections {
            match connection {
                Ok(stream) => {
                    reported = false;
                    let (reply, after_reply) = reply_for(&stream, sender);
                    let _ = (&stream).write_all(reply.as_bytes());
                    if let Some(message) = after_reply {
                        let _ = sender.send(message);
                    }
                }
                // A signal interrupted the call, not the listener, so it is
                // not reported and does not start a failure streak. Every
                // error still pauses, so no error path can spin the loop.
                Err(error) => {
                    if error.kind() != io::ErrorKind::Interrupted && !reported {
                        reported = true;
                        report(&error);
                    }
                    pause();
                }
            }
        }
    }

    /// The line reporting an `accept` failure the listener is about to retry.
    fn accept_failure_report(error: &io::Error) -> String {
        format!("remote control: accepting a command failed ({error}); retrying after a pause")
    }

    /// The reply to one connection and, for `quit` alone, the message to
    /// deliver after that reply is written: `ok <command>` after the message
    /// is queued, or `error: <reason>` when the line is refused or the UI has
    /// gone away.
    ///
    /// Every command is queued before its acceptance is written, so a reply
    /// never accepts a command the UI will not receive. `quit` is the
    /// exception: its close message starts the player exiting, so its `ok` is
    /// written first — a client must not report a refusal for a player that is
    /// already going away. `serve_connections` writes the reply and then sends
    /// the returned message, preserving the queued-then-reply order for every
    /// other command.
    fn reply_for(stream: &UnixStream, sender: &Sender<Message>) -> (String, Option<Message>) {
        match read_line(stream) {
            Ok(line) => match super::parse_line(&line) {
                Ok(command) => {
                    let reply = format!("ok {}\n", command.line());
                    if matches!(command, super::Command::Quit) {
                        return (reply, Some(command.message()));
                    }
                    match sender.send(command.message()) {
                        Ok(()) => (reply, None),
                        Err(_) => (
                            "error: the player is not accepting commands\n".to_string(),
                            None,
                        ),
                    }
                }
                Err(error) => (format!("error: {error}\n"), None),
            },
            Err(error) => (format!("error: {error}\n"), None),
        }
    }

    /// Reads one command line, bounding the *whole* read by [`IO_TIMEOUT`]
    /// from the first byte to the newline.
    fn read_line(stream: &UnixStream) -> io::Result<String> {
        read_line_within(stream, IO_TIMEOUT)
    }

    /// [`read_line`] with an injectable deadline, so a test can prove a client
    /// that keeps dripping bytes is still bounded by one deadline rather than
    /// resetting it on every read.
    ///
    /// Each read waits no longer than the time left, so a peer that sends one
    /// byte just before every per-read timeout cannot hold the listener thread
    /// (which serves one connection at a time) for the cap's worth of reads.
    /// The reply's write bound is armed here too, before any bytes are
    /// consumed, and a failure to arm either timeout is returned rather than
    /// ignored: without a read bound the next read could wait forever.
    pub(super) fn read_line_within(
        mut stream: &UnixStream,
        budget: Duration,
    ) -> io::Result<String> {
        stream.set_write_timeout(Some(IO_TIMEOUT))?;
        let deadline = Instant::now() + budget;
        let mut bytes = Vec::new();
        let mut chunk = [0u8; 32];
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "the command line was not sent within the connection deadline",
                ));
            }
            stream.set_read_timeout(Some(remaining))?;
            let room = (MAX_COMMAND_BYTES + 1).saturating_sub(bytes.len());
            let limit = room.min(chunk.len());
            match stream.read(&mut chunk[..limit]) {
                Ok(0) => break,
                Ok(read) => {
                    bytes.extend_from_slice(&chunk[..read]);
                    if bytes.len() > MAX_COMMAND_BYTES {
                        return Err(command_line_too_long());
                    }
                    if let Some(newline) = bytes.iter().position(|byte| *byte == b'\n') {
                        bytes.truncate(newline + 1);
                        break;
                    }
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock
                            | io::ErrorKind::TimedOut
                            | io::ErrorKind::Interrupted
                    ) =>
                {
                    continue;
                }
                Err(error) => return Err(error),
            }
        }
        String::from_utf8(bytes).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "the command line is not UTF-8")
        })
    }

    /// The error for a command line longer than [`MAX_COMMAND_BYTES`].
    fn command_line_too_long() -> io::Error {
        io::Error::new(io::ErrorKind::InvalidData, "the command line is too long")
    }

    /// Sends `command` to the listener at `path` and checks that it was
    /// accepted: `Ok(())` only after the listener answers `ok`.
    ///
    /// # Errors
    ///
    /// Returns [`SendFailure::Unreachable`] with the connection or write
    /// error when no player answers (the usual `ConnectionRefused`/`NotFound`
    /// when none is running), or [`SendFailure::Refused`] carrying the
    /// listener's reason when it rejects the command.
    pub(crate) fn send(path: &Path, command: super::Command) -> Result<(), SendFailure> {
        let mut stream = UnixStream::connect(path).map_err(SendFailure::Unreachable)?;
        stream
            .set_read_timeout(Some(IO_TIMEOUT))
            .map_err(SendFailure::Unreachable)?;
        stream
            .set_write_timeout(Some(IO_TIMEOUT))
            .map_err(SendFailure::Unreachable)?;
        writeln!(stream, "{}", command.line()).map_err(SendFailure::Unreachable)?;
        stream.flush().map_err(SendFailure::Unreachable)?;

        let mut reader = std::io::BufReader::new(stream.take(MAX_REPLY_BYTES));
        let mut reply = String::new();
        reader
            .read_to_string(&mut reply)
            .map_err(SendFailure::Unreachable)?;
        match super::refusal(&reply, &command) {
            None => Ok(()),
            Some(reason) => Err(SendFailure::Refused(reason)),
        }
    }
}

#[cfg(not(unix))]
mod unix {
    use std::io;
    use std::path::Path;
    use std::sync::mpsc::Receiver;

    use super::{Command, Message};

    /// Reports that remote control is unsupported: the listener needs a
    /// Unix-domain socket, which std exposes only on Unix, so the flags still
    /// parse but no listener can exist.
    pub(crate) fn spawn_listener(_path: &Path) -> io::Result<Receiver<Message>> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "remote control needs a Unix-domain socket",
        ))
    }

    /// Reports that remote control is unsupported: sending a command needs a
    /// Unix-domain socket, which std exposes only on Unix.
    pub(crate) fn send(_path: &Path, _command: Command) -> Result<(), super::SendFailure> {
        Err(super::SendFailure::Unreachable(io::Error::new(
            io::ErrorKind::Unsupported,
            "remote control needs a Unix-domain socket",
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_parses_back_from_its_wire_line() {
        let commands = [
            Command::Play,
            Command::Pause,
            Command::Stop,
            Command::FadeStop,
            Command::Quit,
            Command::Next,
            Command::Previous,
            Command::NextAlbum,
            Command::PreviousAlbum,
            Command::FirstTrack,
            Command::LastTrack,
            Command::Shade,
            Command::Unshade,
            Command::PlaylistWindow,
            Command::VisualizationWindow,
            Command::EqualizerPanel,
            Command::LibraryPanel,
            Command::Repeat,
            Command::Shuffle,
            Command::StopAfterCurrent,
            Command::ManualAdvance,
            Command::AlwaysOnTop,
            Command::TimeDisplay,
            Command::Autoscroll,
            Command::Volume(0),
            Command::Volume(42),
            Command::Volume(100),
            Command::Balance(0),
            Command::Balance(50),
            Command::Balance(100),
            Command::Seek(0),
            Command::Seek(42),
            Command::Seek(0),
            Command::Seek(42),
            Command::SeekBack,
            Command::SeekForward,
            Command::FadeOut(1),
            Command::FadeOut(10),
            Command::Visualizer(VisualizerMode::Spectrum),
            Command::Visualizer(VisualizerMode::Scope),
            Command::Visualizer(VisualizerMode::Off),
            Command::PlayUrl("https://example.com/live.mp3?token=a&format=%20raw".to_string()),
        ];
        for command in commands {
            assert_eq!(
                parse_line(&command.line()),
                Ok(command.clone()),
                "{command:?}"
            );
        }
    }

    #[test]
    fn each_command_maps_to_its_player_message() {
        assert!(matches!(Command::Play.message(), Message::Play));
        assert!(matches!(Command::Pause.message(), Message::Pause));
        assert!(matches!(Command::Stop.message(), Message::Stop));
        assert!(matches!(
            Command::FadeStop.message(),
            Message::FadeOutAndStop
        ));
        assert!(matches!(Command::Quit.message(), Message::CloseWindow));
        assert!(matches!(Command::Next.message(), Message::NextTrack));
        assert!(matches!(
            Command::Previous.message(),
            Message::PreviousTrack
        ));
        assert!(matches!(Command::NextAlbum.message(), Message::NextAlbum));
        assert!(matches!(
            Command::PreviousAlbum.message(),
            Message::PreviousAlbum
        ));
        assert!(matches!(Command::FirstTrack.message(), Message::FirstTrack));
        assert!(matches!(Command::LastTrack.message(), Message::LastTrack));
        assert!(matches!(
            Command::Shade.message(),
            Message::SetWindowShade(true)
        ));
        assert!(matches!(
            Command::Unshade.message(),
            Message::SetWindowShade(false)
        ));
        assert!(matches!(
            Command::PlaylistWindow.message(),
            Message::TogglePlaylistWindow
        ));
        assert!(matches!(
            Command::VisualizationWindow.message(),
            Message::ToggleVisualizationWindow
        ));
        assert!(matches!(
            Command::EqualizerPanel.message(),
            Message::ToggleEqualizerPanel
        ));
        assert!(matches!(
            Command::LibraryPanel.message(),
            Message::ToggleLibraryPanel
        ));
        assert!(matches!(Command::Repeat.message(), Message::ToggleRepeat));
        assert!(matches!(Command::Shuffle.message(), Message::ToggleShuffle));
        assert!(matches!(
            Command::StopAfterCurrent.message(),
            Message::ToggleStopAfterCurrent
        ));
        assert!(matches!(
            Command::ManualAdvance.message(),
            Message::ToggleManualAdvance
        ));
        assert!(matches!(
            Command::AlwaysOnTop.message(),
            Message::ToggleAlwaysOnTop
        ));
        assert!(matches!(
            Command::TimeDisplay.message(),
            Message::ToggleTimeDisplay
        ));
        assert!(matches!(
            Command::Autoscroll.message(),
            Message::ToggleAutoscroll
        ));
        match Command::Volume(25).message() {
            Message::VolumeChange(volume) => assert_eq!(volume, 0.25),
            other => panic!("volume mapped to {other:?}"),
        }
        for (level, expected) in [(0, -1.0), (50, 0.0), (100, 1.0)] {
            match Command::Balance(level).message() {
                Message::BalanceChange(balance) => assert_eq!(balance, expected),
                other => panic!("balance mapped to {other:?}"),
            }
        }
        match Command::Seek(42).message() {
            Message::RemoteSeek(seconds) => assert_eq!(seconds, 42),
            other => panic!("seek mapped to {other:?}"),
        }
        match Command::FadeOut(3).message() {
            Message::RemoteFadeOut(seconds) => assert_eq!(seconds, 3),
            other => panic!("fade-out mapped to {other:?}"),
        }
        assert!(matches!(Command::SeekBack.message(), Message::SeekBackward));
        assert!(matches!(
            Command::SeekForward.message(),
            Message::SeekForward
        ));
        for mode in [
            VisualizerMode::Spectrum,
            VisualizerMode::Scope,
            VisualizerMode::Off,
        ] {
            assert!(
                matches!(Command::Visualizer(mode).message(), Message::SetVisualizerMode(selected) if selected == mode),
                "{mode:?}"
            );
        }
        let url = "https://example.com/live.mp3".to_string();
        match Command::PlayUrl(url.clone()).message() {
            Message::PlayUrlRemote(selected) => assert_eq!(selected, url),
            other => panic!("play-url mapped to {other:?}"),
        }
    }

    #[test]
    fn a_trailing_newline_and_surrounding_whitespace_are_ignored() {
        assert_eq!(parse_line("  next\r\n"), Ok(Command::Next));
        assert_eq!(parse_line("volume\t55\n"), Ok(Command::Volume(55)));
    }

    // `play-url` takes the whole remainder as the URL, trimmed, so a URL that
    // carries spaces, a query's `?`/`&`, or a percent escape round-trips
    // intact; a bare or blank one is refused rather than playing an empty box.
    #[test]
    fn a_play_url_line_without_a_url_is_refused() {
        for line in ["play-url", "play-url   ", "play-url\t\r\n"] {
            assert_eq!(
                parse_line(line),
                Err("play-url needs a URL".to_string()),
                "{line:?}"
            );
        }
        assert_eq!(
            parse_line("  play-url  https://example.com/a b?x=1&y=%20 \n"),
            Ok(Command::PlayUrl(
                "https://example.com/a b?x=1&y=%20".to_string()
            ))
        );
        assert_eq!(
            parse_line("play-urlx"),
            Err("unknown command \"play-urlx\"".to_string())
        );
    }

    // A URL with a control character is refused at the listener too, not just
    // by the CLI client: the socket is reachable by any local process, and the
    // acceptance reply echoes the URL. The line carries one command and the URL
    // is taken whole, so a control character inside it (rather than in the
    // surrounding whitespace `trim` removes) would reach the UI raw; a newline
    // would split the line. Leading and trailing whitespace is still trimmed
    // from an ordinary URL.
    #[test]
    fn a_play_url_with_an_embedded_control_character_is_refused() {
        for line in [
            "play-url https://example.com/a\tb",
            "play-url https://example.com/a\rb",
            "play-url https://example.com/a\u{7f}b",
            "play-url https://example.com/a\0b",
        ] {
            assert_eq!(
                parse_line(line),
                Err("play-url takes a URL with no control characters".to_string()),
                "{line:?}"
            );
        }
        assert_eq!(
            parse_line("play-url\thttps://example.com/a b\r\n"),
            Ok(Command::PlayUrl("https://example.com/a b".to_string()))
        );
    }
    // The listener's read is bounded by the command cap: a line one byte over
    // it is refused before parsing, and one that fits at the new, larger cap is
    // accepted, so the cap raised for `play-url` still bounds the read.
    #[cfg(unix)]
    #[test]
    fn a_command_line_over_the_cap_is_refused() {
        use std::io::{Read, Write};
        use std::os::unix::net::UnixStream;
        use std::time::Duration;

        let path = test_socket_path();
        let receiver = spawn_listener(&path).expect("the test listener should start");

        let mut stream = UnixStream::connect(&path).expect("the listener should be reachable");
        // Exactly one byte over the cap with no newline: the listener consumes
        // all of it, refuses it, and closes with nothing unread, so the reply
        // is not discarded by a connection reset.
        let over_cap = "x".repeat(MAX_COMMAND_BYTES + 1);
        stream
            .write_all(over_cap.as_bytes())
            .expect("the command line should be written");
        let mut reply = String::new();
        stream
            .read_to_string(&mut reply)
            .expect("the listener should reply");
        assert_eq!(reply, "error: the command line is too long\n");
        assert!(
            receiver.recv_timeout(Duration::from_millis(200)).is_err(),
            "a refused line must not deliver a message"
        );

        let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
    }

    // A URL longer than the old 64-byte cap but inside the new cap round-trips
    // through the real listener: the command reaches the UI with its URL
    // intact, and the client accepts the `ok` reply that echoes the whole line
    // because the reply cap fits it.
    #[cfg(unix)]
    #[test]
    fn a_long_play_url_round_trips_through_the_listener() {
        use std::time::Duration;

        let path = test_socket_path();
        let receiver = spawn_listener(&path).expect("the test listener should start");
        let url = format!("https://example.com/live.mp3?q={}", "x".repeat(100));
        assert!(url.len() > 64 && url.len() < MAX_COMMAND_BYTES);

        send(&path, Command::PlayUrl(url.clone())).expect("the listener should accept the URL");
        match receiver.recv_timeout(Duration::from_millis(200)) {
            Ok(Message::PlayUrlRemote(selected)) => assert_eq!(selected, url),
            other => panic!("expected the URL message, got {other:?}"),
        }

        let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
    }

    // A quit is acknowledged before its close message is queued: `send`
    // returning Ok proves the listener wrote `ok quit`, and the message then
    // reaches the UI through the same `Message::CloseWindow` the title bar's
    // `✕` publishes.
    #[cfg(unix)]
    #[test]
    fn a_quit_command_is_acknowledged_and_reaches_the_player() {
        use std::time::Duration;

        let path = test_socket_path();
        let receiver = spawn_listener(&path).expect("the test listener should start");

        send(&path, Command::Quit).expect("the listener should accept quit");
        match receiver.recv_timeout(Duration::from_millis(200)) {
            Ok(Message::CloseWindow) => {}
            other => panic!("expected the close message, got {other:?}"),
        }

        let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
    }

    #[test]
    fn an_out_of_range_or_malformed_volume_is_refused() {
        for line in [
            "volume",
            "volume 101",
            "volume 255",
            "volume -1",
            "volume loud",
            "volume 12.5",
            "volume 50 60",
        ] {
            assert!(parse_line(line).is_err(), "{line:?}");
        }
    }

    #[test]
    fn a_malformed_balance_is_refused() {
        for line in [
            "balance",
            "balance 101",
            "balance 255",
            "balance -1",
            "balance centered",
            "balance 12.5",
            "balance 50 60",
        ] {
            assert!(parse_line(line).is_err(), "{line:?}");
        }
    }

    #[test]
    fn a_malformed_seek_is_refused() {
        for line in ["seek", "seek -1", "seek 1.5", "seek 42 43", "seek soon"] {
            assert!(parse_line(line).is_err(), "{line:?}");
        }
    }

    #[test]
    fn a_malformed_fade_out_is_refused() {
        for line in [
            "fade-out",
            "fade-out 0",
            "fade-out 11",
            "fade-out 1.5",
            "fade-out soon",
            "fade-out 3 4",
        ] {
            assert!(parse_line(line).is_err(), "{line:?}");
        }
    }

    #[test]
    fn a_visualizer_mode_is_one_of_the_three_saved_words() {
        for (word, mode) in [
            ("spectrum", VisualizerMode::Spectrum),
            ("scope", VisualizerMode::Scope),
            ("off", VisualizerMode::Off),
        ] {
            assert_eq!(
                parse_line(&format!("visualizer {word}")),
                Ok(Command::Visualizer(mode)),
                "{word}"
            );
        }
        for line in [
            "visualizer",
            "visualizer loud",
            "visualizer Scope",
            "visualizer scope extra",
        ] {
            assert!(parse_line(line).is_err(), "{line:?}");
        }
    }

    #[test]
    fn an_unknown_or_malformed_line_is_refused() {
        for line in [
            "",
            "  ",
            "PLAY",
            "play now",
            "nextt",
            "shade on",
            "quit now",
            "stop-after-current on",
            "fade-stop on",
            "manual-advance now",
            "equalizer on",
            "library on",
            "time-display remaining",
            "autoscroll on",
            "seek-back now",
            "seek-forward 5",
            "first-track now",
            "last-track now",
        ] {
            assert!(parse_line(line).is_err(), "{line:?}");
        }
    }

    #[test]
    fn an_accepted_reply_is_not_a_refusal() {
        assert_eq!(refusal("ok next\n", &Command::Next), None);
        assert_eq!(refusal("ok fade-stop\n", &Command::FadeStop), None);
        assert_eq!(refusal("  ok volume 25\r\n", &Command::Volume(25)), None);
        assert_eq!(refusal("ok balance 50\n", &Command::Balance(50)), None);
        assert_eq!(
            refusal("ok stop-after-current\n", &Command::StopAfterCurrent),
            None
        );
        assert_eq!(
            refusal("ok manual-advance\n", &Command::ManualAdvance),
            None
        );
        assert_eq!(refusal("ok time-display\n", &Command::TimeDisplay), None);
        assert_eq!(refusal("ok autoscroll\n", &Command::Autoscroll), None);
        assert_eq!(refusal("ok first-track\n", &Command::FirstTrack), None);
        assert_eq!(refusal("ok last-track\n", &Command::LastTrack), None);
        assert_eq!(refusal("ok seek 42\n", &Command::Seek(42)), None);
        assert_eq!(refusal("ok seek-back\n", &Command::SeekBack), None);
        assert_eq!(refusal("ok seek-forward\n", &Command::SeekForward), None);
        assert_eq!(refusal("ok fade-out 3\n", &Command::FadeOut(3)), None);
        assert_eq!(
            refusal(
                "ok visualizer scope\n",
                &Command::Visualizer(VisualizerMode::Scope)
            ),
            None
        );
        assert_eq!(
            refusal(
                "ok play-url https://example.com/live?x=1\n",
                &Command::PlayUrl("https://example.com/live?x=1".to_string())
            ),
            None
        );
    }

    #[test]
    fn a_reply_other_than_acceptance_is_reported_as_refused() {
        assert_eq!(
            refusal("error: unknown command \"dance\"\n", &Command::Play),
            Some("unknown command \"dance\"".to_string())
        );
        assert_eq!(
            refusal("", &Command::Play),
            Some("the player closed the connection without a reply".to_string())
        );
        let unexpected = refusal("hello\n", &Command::Play).expect("hello is not an acceptance");
        assert!(unexpected.contains("\"hello\""), "{unexpected}");
    }

    #[test]
    fn a_refusal_reason_escapes_terminal_controls() {
        // The reply comes from whatever owns the socket, which may not be this
        // program's listener. A control or direction-override character in it
        // must read as text instead of reaching the terminal raw.
        let reason = refusal("error: \u{1b}[2Jowned \u{202e}txet\n", &Command::Play)
            .expect("an error reply is not an acceptance");
        assert!(!reason.contains('\u{1b}'), "{reason:?}");
        assert!(!reason.contains('\u{202e}'), "{reason:?}");
        assert!(reason.contains("\\u{1b}"), "{reason:?}");
        assert!(reason.contains("owned"), "{reason:?}");
    }

    #[test]
    fn a_refusal_report_does_not_claim_no_player_answered() {
        let path = Path::new("/run/user/1000/nostalgia.sock");
        let report =
            SendFailure::Refused("the player is not accepting commands".to_string()).report(path);
        assert!(report.contains("did not accept the command"), "{report}");
        assert!(
            report.contains(path.to_str().expect("a UTF-8 path")),
            "{report}"
        );
        assert!(!report.contains("no running player"), "{report}");
    }

    #[test]
    fn an_unreachable_report_names_the_socket_and_the_io_error() {
        let path = Path::new("/run/user/1000/nostalgia.sock");
        let report = SendFailure::Unreachable(std::io::Error::new(
            std::io::ErrorKind::ConnectionRefused,
            "connection refused",
        ))
        .report(path);
        assert!(report.contains("no running player answered"), "{report}");
        assert!(
            report.contains(path.to_str().expect("a UTF-8 path")),
            "{report}"
        );
        assert!(report.contains("connection refused"), "{report}");
    }

    #[test]
    fn the_unresolved_socket_path_report_names_the_variables_that_resolve_one() {
        let report = unresolved_socket_path_report();
        assert!(
            report.contains("no remote-control socket path could be resolved"),
            "{report}"
        );
        for variable in [
            "XDG_RUNTIME_DIR",
            "NOSTALGIA_SETTINGS_PATH",
            "XDG_CONFIG_HOME",
            "HOME",
        ] {
            assert!(report.contains(variable), "{report}");
        }
        assert!(!report.contains("no running player"), "{report}");
    }

    #[test]
    fn the_listener_unresolved_socket_path_report_names_the_same_variables() {
        let report = listener_unresolved_socket_path_report();
        assert!(report.starts_with("remote control is off:"), "{report}");
        assert!(report.contains("then restart"), "{report}");
        for variable in [
            "XDG_RUNTIME_DIR",
            "NOSTALGIA_SETTINGS_PATH",
            "XDG_CONFIG_HOME",
            "HOME",
        ] {
            assert!(report.contains(variable), "{report}");
        }
        assert!(!report.contains("no player is reachable"), "{report}");
        assert!(!report.contains("no running player"), "{report}");
    }

    #[test]
    fn the_runtime_directory_wins_when_it_is_absolute() {
        let path = socket_path(
            Some(OsString::from("/run/user/1000")),
            Some(Path::new("/home/user/.config/nostalgia/settings.ini")),
        );
        assert_eq!(path, Some(PathBuf::from("/run/user/1000/nostalgia.sock")));
    }

    #[test]
    fn a_relative_or_empty_runtime_directory_falls_back_to_the_settings_file() {
        let settings = Path::new("/home/user/.config/nostalgia/settings.ini");
        assert_eq!(
            socket_path(Some(OsString::from("run/user/1000")), Some(settings)),
            Some(PathBuf::from("/home/user/.config/nostalgia/nostalgia.sock"))
        );
        assert_eq!(
            socket_path(Some(OsString::new()), Some(settings)),
            Some(PathBuf::from("/home/user/.config/nostalgia/nostalgia.sock"))
        );
    }

    #[test]
    fn no_runtime_directory_and_no_settings_path_resolve_no_socket() {
        assert_eq!(socket_path(None, None), None);
        assert_eq!(socket_path(None, Some(Path::new("settings.ini"))), None);
    }

    // The listener can create the settings directory before the first save
    // when the socket falls back beside the settings file. Under a permissive
    // umask `create_dir_all` would leave it group-writable, and the later save
    // then refuses to write a token-bearing file into it; the listener must
    // build the tree owner-only like the save and the browse cache do.
    #[cfg(unix)]
    #[test]
    fn a_listener_created_socket_directory_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;

        let path = test_socket_path();
        let parent = path.parent().expect("the test path has a directory");
        let receiver = spawn_listener(&path).expect("the test listener should start");
        let mode = std::fs::metadata(parent)
            .expect("the socket directory should exist")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o700, "the socket directory must be owner-only");

        let _ = std::fs::remove_dir_all(parent);
        drop(receiver);
    }

    /// A fresh test directory named for this process and a counter, so
    /// concurrent test runs on the shared host cannot collide on a socket path.
    #[cfg(unix)]
    fn test_socket_path() -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let unique = NEXT.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir()
            .join(format!(
                "nostalgia-ipc-test-{}-{unique}",
                std::process::id()
            ))
            .join(SOCKET_FILE_NAME)
    }

    #[cfg(unix)]
    #[test]
    fn a_socket_round_trip_delivers_the_mapped_message() {
        use std::time::Duration;

        let path = test_socket_path();
        let receiver = spawn_listener(&path).expect("the test listener should start");

        send(&path, Command::Next).expect("the listener should accept next");
        let message = receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("the listener should deliver a message");
        assert!(matches!(message, Message::NextTrack));

        let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
    }

    #[cfg(unix)]
    #[test]
    fn an_accept_failure_reports_once_per_streak_and_pauses_before_retrying() {
        use std::os::unix::net::UnixStream;

        use crate::ipc::unix::serve_connections;

        let (sender, receiver) = std::sync::mpsc::channel();
        let (server, mut client) = UnixStream::pair().expect("the test streams should pair");
        std::io::Write::write_all(&mut client, b"next\n")
            .expect("the command line should be written");
        let connections = vec![
            Err(io::Error::from(io::ErrorKind::Other)),
            Err(io::Error::from(io::ErrorKind::Interrupted)),
            Err(io::Error::from(io::ErrorKind::Other)),
            Ok(server),
            Err(io::Error::from(io::ErrorKind::Other)),
        ];
        let mut reports = 0;
        let mut pauses = 0;
        serve_connections(connections, &sender, |_| reports += 1, || pauses += 1);
        assert!(matches!(receiver.try_recv(), Ok(Message::NextTrack)));
        // Two failure streaks, separated by the accepted connection: the
        // second error before it and the interrupted call between them are
        // one report, and the error after it starts a new streak.
        assert_eq!(reports, 2);
        // Every failure, interrupted or not, pauses before the next accept,
        // so no accept-error path can spin the listener thread.
        assert_eq!(pauses, 4);
    }

    #[cfg(unix)]
    #[test]
    fn a_slow_client_is_bounded_by_one_deadline_for_the_whole_line() {
        use std::os::unix::net::UnixStream;
        use std::time::{Duration, Instant};

        use crate::ipc::unix::read_line_within;

        let (server, mut client) = UnixStream::pair().expect("the test streams should pair");
        // One byte every 20ms with no newline: each read completes well inside
        // the 100ms deadline, so a per-read timeout would keep resetting and
        // eventually accept the 10-byte line. Only a single deadline for the
        // whole line bounds this client.
        let writer = std::thread::spawn(move || {
            for _ in 0..10 {
                if std::io::Write::write_all(&mut client, b"x").is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        });

        let started = Instant::now();
        let error = read_line_within(&server, Duration::from_millis(100))
            .expect_err("a client that never finishes its line must time out");
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(
            started.elapsed() < Duration::from_secs(1),
            "the whole line must be bounded by its deadline, not by each read"
        );
        writer.join().expect("the slow writer should finish");
    }

    #[cfg(unix)]
    #[test]
    fn a_garbled_line_gets_an_error_reply_and_delivers_nothing() {
        use std::io::{Read, Write};
        use std::os::unix::net::UnixStream;
        use std::time::Duration;

        let path = test_socket_path();
        let receiver = spawn_listener(&path).expect("the test listener should start");

        let mut stream = UnixStream::connect(&path).expect("the listener should be reachable");
        stream
            .write_all(b"dance\n")
            .expect("the command line should be written");
        let mut reply = String::new();
        stream
            .read_to_string(&mut reply)
            .expect("the listener should reply");
        assert!(reply.starts_with("error:"), "{reply:?}");
        assert!(
            receiver.recv_timeout(Duration::from_millis(200)).is_err(),
            "a refused line must not deliver a message"
        );

        let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
    }

    #[cfg(unix)]
    #[test]
    fn a_refusal_from_a_running_player_is_not_reported_as_no_player() {
        let path = test_socket_path();
        let receiver = spawn_listener(&path).expect("the test listener should start");
        // Dropping the channel leaves the listener running with nowhere to
        // deliver the command, so its next reply is a refusal.
        drop(receiver);

        let failure = send(&path, Command::Play).expect_err("the listener should refuse");
        match &failure {
            SendFailure::Refused(reason) => {
                assert!(reason.contains("not accepting commands"), "{reason}");
            }
            other => panic!("expected a refusal, got {other:?}"),
        }
        assert!(!failure.report(&path).contains("no running player"));

        let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
    }

    #[cfg(unix)]
    #[test]
    fn sending_with_no_listener_is_an_error() {
        let path = test_socket_path();
        let failure = send(&path, Command::Play).expect_err("no listener should fail");
        assert!(matches!(failure, SendFailure::Unreachable(_)));
    }
}
