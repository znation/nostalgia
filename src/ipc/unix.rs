//! The Unix-domain socket transport: binding the listener, serving one
//! connection at a time, and sending one command from a client.
//!
//! Only Unix has a local socket in `std`; the non-Unix module below keeps the
//! flags parseable and reports that no listener can exist.

#[cfg(unix)]
mod transport {
    use std::io::{self, Read, Write};
    use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::Path;
    use std::sync::mpsc::{Receiver, Sender};
    use std::time::{Duration, Instant};

    use crate::ipc::{Command, MAX_COMMAND_BYTES, MAX_REPLY_BYTES, SendFailure};
    use crate::report_text::report_path;
    use crate::ui::Message;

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

    /// How long a launch waits for another launch that is replacing the same
    /// stale socket before it gives up rather than risk stealing a live one.
    const SOCKET_LOCK_WAIT: Duration = Duration::from_secs(5);

    /// Binds `path` and starts a named thread that turns each accepted line
    /// into a [`Message`] on the returned channel.
    ///
    /// A socket file left by a dead player is replaced only after probing it:
    /// if another player answers a connection, binding fails with
    /// [`io::ErrorKind::AddrInUse`] rather than stealing the live socket. The
    /// stale-file replacement is serialized with a sibling lock file and
    /// re-probes under it, so two launches starting together cannot both
    /// replace the file and leave one of them on an unlinked path. The socket
    /// is created with mode `0600`, so only this user can connect.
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
        bind_with_hook(path, || {})
    }

    /// [`bind`] with a hook run after the liveness probe and before the
    /// stale-socket lock is taken, so a test can drive two launches to the same
    /// replacement point. Production passes a no-op.
    pub(crate) fn bind_with_hook(
        path: &Path,
        before_replace: impl FnOnce(),
    ) -> io::Result<UnixListener> {
        check_socket_directory(path)?;
        let listener = match UnixListener::bind(path) {
            Ok(listener) => listener,
            Err(error) if error.kind() == io::ErrorKind::AddrInUse => {
                replace_stale_socket(path, before_replace)?
            }
            Err(error) => return Err(error),
        };
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
        Ok(listener)
    }

    /// Refuses a socket path whose directory another account can change.
    fn check_socket_directory(path: &Path) -> io::Result<()> {
        let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        else {
            return Ok(());
        };
        // The fallback socket sits beside the settings file, so the listener
        // may create the settings tree before the first save does. Build it
        // owner-only like the save and the browse cache: the default umask can
        // make a new directory group-writable, and the save deliberately
        // leaves an existing directory's mode alone before refusing to write a
        // token-bearing file into it.
        crate::settings::file_store::create_owner_only_dir(parent)?;
        // `create_owner_only_dir` leaves an existing directory's mode alone,
        // so a legacy group-writable settings directory is still writable by
        // another account. Such an account could unlink the socket and leave a
        // symlink at its name, which the `set_permissions` in `bind_with_hook`
        // follows, or answer the client itself. Refuse to bind there, exactly
        // as the settings save refuses to stage a token-bearing file there,
        // rather than trust a directory another account can change.
        if !crate::settings::file_store::settings_directory_is_private(parent)? {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "the remote-control socket directory or a directory above it is writable by group or other accounts, so another account could replace the socket; make every directory on that path owner-only (chmod 700)",
            ));
        }
        // `bind` creates the socket with the umask's mode and only then chmods
        // it to `0600`, so a directory another account can search would let
        // that account connect during the window and keep the descriptor
        // after the chmod. Refuse to bind there, rather than relying on the
        // socket's own mode being restored quickly.
        if !crate::settings::file_store::socket_directory_is_private(parent)? {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "the remote-control socket directory or a directory above it is reachable by group or other accounts, so another account could connect before the socket is made owner-only; make every directory on that path owner-only (chmod 700)",
            ));
        }
        Ok(())
    }

    /// Replaces a stale socket file, serializing the replacement with another
    /// launch that reached the same stale path.
    fn replace_stale_socket(
        path: &Path,
        before_replace: impl FnOnce(),
    ) -> io::Result<UnixListener> {
        if UnixStream::connect(path).is_ok() {
            return Err(another_player_error(path));
        }
        // The probe failed, so the file is a stale socket from a player that
        // exited without cleaning up. Two launches can reach this point
        // together; the lock makes one wait, and the re-probe under it sees
        // the socket that launch has since bound instead of unlinking it and
        // taking over its path.
        before_replace();
        let _lock = SocketLock::acquire(path).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!(
                    "could not serialize replacing the stale remote-control socket at {}: \
                     {error}",
                    report_path(path)
                ),
            )
        })?;
        if UnixStream::connect(path).is_ok() {
            return Err(another_player_error(path));
        }
        // A launch that crashed while replacing the file can leave no path at
        // all; binding a fresh socket is the right recovery, so a missing file
        // is not an error here.
        match std::fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        UnixListener::bind(path)
    }

    /// The error for a socket another player is already listening on.
    fn another_player_error(path: &Path) -> io::Error {
        io::Error::new(
            io::ErrorKind::AddrInUse,
            format!(
                "another player is already listening at {}",
                report_path(path)
            ),
        )
    }

    /// The advisory lock a launch holds while it replaces a stale socket, so
    /// two launches cannot both remove and bind the path and leave one of
    /// them listening on an unlinked file.
    struct SocketLock {
        /// The open lock file. Closing it, including by the process exiting or
        /// crashing, releases the lock.
        _file: std::fs::File,
    }

    impl SocketLock {
        /// Takes the lock beside the socket, waiting at most
        /// [`SOCKET_LOCK_WAIT`]. The lock file is created owner-only and is
        /// never followed if it was replaced with a symlink. The lock file is
        /// left in place: removing it would race another launch that has just
        /// opened it, while `flock` releases it when the holder exits.
        fn acquire(socket_path: &Path) -> io::Result<Self> {
            let file_name = socket_path.file_name().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "the socket path has no file name to lock",
                )
            })?;
            let mut lock_name = file_name.to_os_string();
            lock_name.push(".lock");
            let lock_path = socket_path.with_file_name(lock_name);
            let file = crate::flock::open_lock_file(&lock_path)?;
            crate::flock::lock_exclusively(
                &file,
                SOCKET_LOCK_WAIT,
                "launch",
                "socket replacement",
            )?;
            Ok(Self { _file: file })
        }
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
    pub(crate) fn serve_connections<I, R, P>(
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
            let stream = match connection {
                Ok(stream) => stream,
                Err(error) => {
                    note_accept_failure(&error, &mut reported, &mut report, &mut pause);
                    continue;
                }
            };
            reported = false;
            let (reply, after_reply) = reply_for(&stream, sender);
            let _ = (&stream).write_all(reply.as_bytes());
            if let Some(message) = after_reply {
                let _ = sender.send(message);
            }
        }
    }

    /// Records one failed `accept`: reports it unless it is an interrupted
    /// signal or the streak is already reported, and always pauses so no
    /// error path can spin the loop.
    fn note_accept_failure(
        error: &io::Error,
        reported: &mut bool,
        report: &mut dyn FnMut(&io::Error),
        pause: &mut dyn FnMut(),
    ) {
        // A signal interrupted the call, not the listener, so it is not
        // reported and does not start a failure streak.
        if error.kind() != io::ErrorKind::Interrupted && !*reported {
            *reported = true;
            report(error);
        }
        pause();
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
    ///
    /// A read-only query is the exception to the `ok` contract: its message
    /// carries the listener's reply channel, the query is queued first, and
    /// this function waits on that channel under the connection's own
    /// [`IO_TIMEOUT`] deadline for the one payload line the UI computes. The
    /// payload is the reply; a timeout or a closed channel reports the
    /// existing `error: the player is not accepting commands` line, so the
    /// client reports a refusal, never an absent player.
    fn reply_for(stream: &UnixStream, sender: &Sender<Message>) -> (String, Option<Message>) {
        let line = match read_line(stream) {
            Ok(line) => line,
            Err(error) => return (format!("error: {error}\n"), None),
        };
        let command = match crate::ipc::parse_line(&line) {
            Ok(command) => command,
            Err(error) => return (format!("error: {error}\n"), None),
        };
        if command.is_query() {
            return answer_query(sender);
        }
        let reply = format!("ok {}\n", command.line());
        if matches!(command, Command::Quit) {
            return match command.message() {
                Some(message) => (reply, Some(message)),
                // Unreachable: `quit` is an action and only queries map to no
                // message. A missing message reports the existing refusal.
                None => (
                    "error: the player is not accepting commands\n".to_string(),
                    None,
                ),
            };
        }
        match command.message() {
            Some(message) => match sender.send(message) {
                Ok(()) => (reply, None),
                Err(_) => (
                    "error: the player is not accepting commands\n".to_string(),
                    None,
                ),
            },
            // Unreachable: every non-query command is an action, and the
            // query branch above already returned. A missing message reports
            // the existing refusal.
            None => (
                "error: the player is not accepting commands\n".to_string(),
                None,
            ),
        }
    }

    /// Queues a query's message and waits for the one payload line the UI
    /// computes, returning it as the connection's reply. A closed channel or
    /// a UI that does not answer within [`IO_TIMEOUT`] reports the existing
    /// `error: the player is not accepting commands` line, so the client
    /// reports a refusal rather than an absent player.
    fn answer_query(sender: &Sender<Message>) -> (String, Option<Message>) {
        let (reply_sender, reply_receiver) = std::sync::mpsc::channel();
        if sender
            .send(Message::RemoteNowPlaying(reply_sender))
            .is_err()
        {
            return (
                "error: the player is not accepting commands\n".to_string(),
                None,
            );
        }
        match reply_receiver.recv_timeout(IO_TIMEOUT) {
            Ok(payload) => (format!("{payload}\n"), None),
            Err(_) => (
                "error: the player is not accepting commands\n".to_string(),
                None,
            ),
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
    pub(crate) fn read_line_within(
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
            let read = match stream.read(&mut chunk[..limit]) {
                Ok(0) => break,
                Ok(read) => read,
                Err(error) if retryable_read(error.kind()) => continue,
                Err(error) => return Err(error),
            };
            if append_read(&mut bytes, &chunk[..read])? {
                break;
            }
        }
        String::from_utf8(bytes).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "the command line is not UTF-8")
        })
    }

    /// Appends one read to the command buffer. Returns whether the buffer now
    /// holds a whole line, truncating it through the first newline so bytes a
    /// client sent after its command are not parsed as part of it; an
    /// over-long line is an error rather than an unbounded buffer.
    fn append_read(bytes: &mut Vec<u8>, read: &[u8]) -> io::Result<bool> {
        bytes.extend_from_slice(read);
        if bytes.len() > MAX_COMMAND_BYTES {
            return Err(command_line_too_long());
        }
        let Some(newline) = bytes.iter().position(|byte| *byte == b'\n') else {
            return Ok(false);
        };
        bytes.truncate(newline + 1);
        Ok(true)
    }

    /// Whether a failed read is one this loop retries: a data wait, an expired
    /// per-read timeout, or an interruption, rather than a real transport
    /// failure the caller should see.
    fn retryable_read(kind: io::ErrorKind) -> bool {
        matches!(
            kind,
            io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted
        )
    }

    /// The error for a command line longer than [`MAX_COMMAND_BYTES`], naming
    /// the cap so a client that does not enforce it knows what the socket's
    /// limit is.
    fn command_line_too_long() -> io::Error {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("the command line is over the {MAX_COMMAND_BYTES}-byte remote-control limit"),
        )
    }

    /// Sends `command` to the listener at `path` and checks that it was
    /// accepted: `Ok(())` only after the listener answers `ok`.
    ///
    /// The reply is read under one [`IO_TIMEOUT`] deadline for the whole
    /// reply, not one bound per read, so a socket owner that drips bytes
    /// cannot hold this invocation past that deadline (see
    /// [`read_reply_within`]).
    ///
    /// # Errors
    ///
    /// Returns [`SendFailure::Unsafe`] when the socket destination is not one
    /// this account controls, [`SendFailure::Unreachable`] with the connection
    /// or write error when no player answers (the usual
    /// `ConnectionRefused`/`NotFound` when none is running),
    /// [`SendFailure::Unanswered`] when the command was written but its reply
    /// is not whole within the deadline or is not UTF-8, or
    /// [`SendFailure::Refused`] carrying the listener's reason when it rejects
    /// the command.
    pub(crate) fn send(path: &Path, command: Command) -> Result<(), SendFailure> {
        send_within(path, command, IO_TIMEOUT)
    }

    /// Sends a read-only query command to the listener at `path` and returns
    /// its payload line: `Ok(payload)` once the listener answers with the one
    /// line the running player computed, or the [`SendFailure`] its refusal or
    /// missing player produces.
    ///
    /// Mirrors [`send`]: the same socket-trust checks before anything is
    /// written, the same [`IO_TIMEOUT`] write bound, and the same whole-reply
    /// deadline through [`read_reply_within`]. A query's wire line is
    /// argument-free and tiny, so the [`MAX_COMMAND_BYTES`] cap cannot bite in
    /// practice, but the same pre-write check keeps a malformed command from
    /// reaching the socket.
    ///
    /// # Errors
    ///
    /// Returns the same [`SendFailure`] cases [`send`] does, except that a
    /// player that answered carries its reason in [`SendFailure::Refused`]
    /// only when its reply is an `error:` line; any other whole reply is the
    /// payload, escaped by the player's own handler before it was written.
    pub(crate) fn send_query(path: &Path, command: Command) -> Result<String, SendFailure> {
        send_query_within(path, command, IO_TIMEOUT)
    }

    /// [`send_query`] with an injectable reply deadline, so a test can bound a
    /// query the way [`send_within`] bounds an action.
    pub(crate) fn send_query_within(
        path: &Path,
        command: Command,
        budget: Duration,
    ) -> Result<String, SendFailure> {
        let reply = send_line_and_read_reply(
            path,
            &command,
            budget,
            crate::settings::file_store::effective_uid(),
        )?;
        query_reply_payload(&reply)
    }

    /// Classifies the listener's reply to a query: `Ok(payload)` when the
    /// reply is the payload line, or the [`SendFailure::Refused`] carrying the
    /// listener's reason when it is an `error:` line.
    ///
    /// An empty reply means the connection closed before the listener
    /// answered. The reason is escaped because it came from whatever owns the
    /// socket, not necessarily from this program's listener; the payload is
    /// the player's own one line, whose handler escaped its untrusted track
    /// text before writing it.
    pub(crate) fn query_reply_payload(reply: &str) -> Result<String, SendFailure> {
        let reply = reply.trim();
        if reply.is_empty() {
            return Err(SendFailure::Refused(
                "the player closed the connection without a reply".to_string(),
            ));
        }
        match reply.strip_prefix("error:") {
            Some(reason) if !reason.trim().is_empty() => Err(SendFailure::Refused(
                crate::report_text::escape_terminal_text(reason.trim()),
            )),
            Some(_) => Err(SendFailure::Refused(
                "the player sent an empty error reply".to_string(),
            )),
            None => Ok(reply.to_string()),
        }
    }

    /// Refuses a socket destination another account can control, before a
    /// command is written to it.
    ///
    /// The client resolves the socket path from this process's environment and
    /// then trusts whatever is bound there, while the listener refuses to bind
    /// in a directory another account can write or search. A client started
    /// with a different `XDG_RUNTIME_DIR` — a shared directory, or one another
    /// account owns — could therefore connect to a socket that account bound
    /// at the same path, hand it the command, and believe its forged `ok`. The
    /// same directory rule the listener applies keeps the client on a socket
    /// directory this program would have bound in. A symlink at the socket
    /// path is refused too, since `bind` never creates one, and a socket file
    /// owned by another account is refused even if its directory passed.
    ///
    /// A missing directory or socket file is not a refusal: no player could
    /// have bound there, and the connect reports it as the ordinary
    /// unreachable case.
    ///
    /// The sender's effective user is a parameter rather than a read of this
    /// process's uid, so a test can prove a foreign-owned socket file is
    /// refused without owning a second account it could bind a socket as; the
    /// directory rule reads the process's own uid through
    /// `socket_directory_is_private`.
    fn trusted_socket_destination(path: &Path, effective_uid: u32) -> Result<(), SendFailure> {
        let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        else {
            return Ok(());
        };
        match crate::settings::file_store::socket_directory_is_private(parent) {
            Ok(true) => {}
            Ok(false) => {
                return Err(SendFailure::Unsafe(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "the socket path's directory is owned by another account or is writable \
                     or searchable by group or other accounts, so another account could \
                     replace the socket; make every directory on that path owner-only \
                     (chmod 700)",
                )));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(SendFailure::Unreachable(error)),
        }
        let metadata = match std::fs::symlink_metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(SendFailure::Unreachable(error)),
        };
        let problem = if metadata.file_type().is_symlink() {
            Some("the socket path is a symbolic link, which the listener never creates")
        } else if metadata.file_type().is_socket() && metadata.uid() != effective_uid {
            Some("the socket file is owned by another account")
        } else {
            None
        };
        match problem {
            Some(problem) => Err(SendFailure::Unsafe(io::Error::new(
                io::ErrorKind::PermissionDenied,
                problem,
            ))),
            None => Ok(()),
        }
    }

    /// [`send`] with an injectable reply deadline, so a test can prove a
    /// server that drips its reply is bounded by one deadline rather than by
    /// each read.
    ///
    /// A command whose wire line (with its newline) would exceed
    /// [`MAX_COMMAND_BYTES`] is refused as [`SendFailure::Oversized`] before
    /// the socket destination is checked or opened: the listener rejects such
    /// a line anyway, so connecting to report that would only make a missing
    /// player look like the cause.
    ///
    /// At most [`MAX_REPLY_BYTES`] are buffered, and a reply that is not
    /// whole within `budget` is a [`SendFailure::Unanswered`] naming the
    /// timeout, never an empty reply mistaken for a refusal. A reply that
    /// fills the cap without a terminating newline is `Unanswered` too,
    /// naming the cap rather than returning a truncated line as the answer.
    pub(crate) fn send_within(
        path: &Path,
        command: Command,
        budget: Duration,
    ) -> Result<(), SendFailure> {
        send_classified_reply(
            path,
            &command,
            budget,
            crate::settings::file_store::effective_uid(),
        )
    }

    /// [`send_within`] with the sender's effective user injected, so a test can
    /// prove a socket file owned by another account is refused before the
    /// connection is made, without owning a second account it could bind a
    /// socket as.
    #[cfg(test)]
    pub(crate) fn send_within_as(
        path: &Path,
        command: Command,
        budget: Duration,
        effective_uid: u32,
    ) -> Result<(), SendFailure> {
        send_classified_reply(path, &command, budget, effective_uid)
    }

    /// The send core [`send_within`] and its injected-uid test twin run
    /// through: send the command's line through [`send_line_and_read_reply`],
    /// then classify the reply the way an action send does.
    fn send_classified_reply(
        path: &Path,
        command: &Command,
        budget: Duration,
        effective_uid: u32,
    ) -> Result<(), SendFailure> {
        let reply = send_line_and_read_reply(path, command, budget, effective_uid)?;
        match crate::ipc::refusal(&reply, command) {
            None => Ok(()),
            Some(reason) => Err(SendFailure::Refused(reason)),
        }
    }

    /// The shared client send path both [`send_within`] and [`send_query_within`]
    /// run through: refuses an oversized wire line before anything is checked or
    /// opened, applies the socket-trust check, connects, writes the one line
    /// under the [`IO_TIMEOUT`] write bound, and reads the whole reply within
    /// `budget`. Returns the raw reply line for the caller to classify —
    /// [`crate::ipc::refusal`] for an action, [`query_reply_payload`] for a
    /// query.
    fn send_line_and_read_reply(
        path: &Path,
        command: &Command,
        budget: Duration,
        effective_uid: u32,
    ) -> Result<String, SendFailure> {
        let line = command.line();
        let wire_bytes = line.len() + 1;
        if wire_bytes > MAX_COMMAND_BYTES {
            return Err(SendFailure::Oversized { bytes: wire_bytes });
        }
        trusted_socket_destination(path, effective_uid)?;
        let mut stream = UnixStream::connect(path).map_err(SendFailure::Unreachable)?;
        stream
            .set_write_timeout(Some(IO_TIMEOUT))
            .map_err(SendFailure::Unreachable)?;
        writeln!(stream, "{line}").map_err(SendFailure::Unreachable)?;
        stream.flush().map_err(SendFailure::Unreachable)?;
        read_reply_within(&mut stream, budget).map_err(SendFailure::Unanswered)
    }

    /// Reads the listener's reply, bounding the *whole* read by `budget` from
    /// the moment the read starts to EOF or the [`MAX_REPLY_BYTES`] cap.
    ///
    /// Each read is armed with only the time left, so a peer that sends one
    /// byte just before every per-read timeout cannot keep the client waiting:
    /// the same bound the listener puts on the command line it reads. A peer
    /// that stops before its reply is whole is reported as
    /// [`io::ErrorKind::TimedOut`], so a stalled socket owner is not mistaken
    /// for a player that answered and refused. A reply that fills
    /// [`MAX_REPLY_BYTES`] without a terminating newline is reported as
    /// [`io::ErrorKind::InvalidData`] naming the cap, so the client never
    /// prints a cut-off reply as though it were the player's whole answer.
    ///
    /// One arming failure is tolerated: the listener writes its reply and
    /// closes the connection in one step, and macOS refuses a fresh read
    /// deadline on a socket whose peer is gone (`EINVAL` from
    /// `setsockopt` `SO_RCVTIMEO`). That is not a transport failure — the
    /// reply is already buffered, or the read ends at EOF at once — so the
    /// read proceeds un-armed instead of losing the player's answer. Any
    /// other arming failure is returned.
    pub(crate) fn read_reply_within(
        stream: &mut UnixStream,
        budget: Duration,
    ) -> io::Result<String> {
        let deadline = Instant::now() + budget;
        let mut bytes = Vec::new();
        let mut chunk = [0u8; 256];
        loop {
            let room = (MAX_REPLY_BYTES as usize).saturating_sub(bytes.len());
            if room == 0 {
                break;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!(
                        "the player did not finish its reply within the {budget:?} reply deadline"
                    ),
                ));
            }
            // A peer that already closed the connection refuses a fresh
            // deadline on macOS (EINVAL); the reply is buffered or the read
            // ends at EOF at once, so read on un-armed instead of losing it.
            if let Err(error) = stream.set_read_timeout(Some(remaining))
                && error.kind() != io::ErrorKind::InvalidInput
            {
                return Err(error);
            }
            let limit = room.min(chunk.len());
            match stream.read(&mut chunk[..limit]) {
                Ok(0) => break,
                Ok(read) => bytes.extend_from_slice(&chunk[..read]),
                Err(error) if retryable_read(error.kind()) => continue,
                Err(error) => return Err(error),
            }
        }
        if bytes.len() == MAX_REPLY_BYTES as usize && !bytes.ends_with(b"\n") {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "the player's reply did not end within the {MAX_REPLY_BYTES}-byte reply cap"
                ),
            ));
        }
        String::from_utf8(bytes).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "the player's reply is not UTF-8",
            )
        })
    }
}

#[cfg(not(unix))]
mod unsupported {
    use std::io;
    use std::path::Path;
    use std::sync::mpsc::Receiver;

    use crate::ipc::{Command, SendFailure};
    use crate::ui::Message;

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
    pub(crate) fn send(_path: &Path, _command: Command) -> Result<(), SendFailure> {
        Err(SendFailure::Unreachable(io::Error::new(
            io::ErrorKind::Unsupported,
            "remote control needs a Unix-domain socket",
        )))
    }

    /// Reports that remote control is unsupported: querying the running player
    /// needs a Unix-domain socket, which std exposes only on Unix.
    pub(crate) fn send_query(_path: &Path, _command: Command) -> Result<String, SendFailure> {
        Err(SendFailure::Unreachable(io::Error::new(
            io::ErrorKind::Unsupported,
            "remote control needs a Unix-domain socket",
        )))
    }
}

#[cfg(all(unix, test))]
pub(crate) use transport::{
    bind_with_hook, query_reply_payload, read_line_within, read_reply_within, send_within,
    send_within_as, serve_connections,
};
#[cfg(unix)]
pub(crate) use transport::{send, send_query, spawn_listener};
#[cfg(not(unix))]
pub(crate) use unsupported::{send, send_query, spawn_listener};
