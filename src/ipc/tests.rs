//! Tests for the remote-control protocol, socket path, client transport, and
//! listener transport.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use super::*;
use crate::settings::VisualizerMode;
use crate::ui::Message;
use crate::ui::{SortField as UiSortField, SortOrder as UiSortOrder};

mod command_mapping;
mod connection_io;
mod failure_reports;
mod query;
mod remainder_commands;
mod remainder_helpers;
mod remainder_list_commands;
mod socket_path;
mod value_validation;

#[test]
fn sort_fields_round_trip_and_refuse_unknown_words() {
    for field in SortField::ALL {
        assert_eq!(
            parse_line(&format!("sort {}", field.key())),
            Ok(Command::Sort(field)),
            "{}",
            field.key()
        );
        assert_eq!(
            parse_line(&format!("sort-desc {}", field.key())),
            Ok(Command::SortDescending(field)),
            "{}",
            field.key()
        );
    }
    for line in ["sort", "sort tempo", "sort-desc tempo", "sort artist desc"] {
        let message = parse_line(line).expect_err(line);
        assert!(!message.is_empty(), "{line:?}");
    }
    for line in ["sort", "sort tempo", "sort-desc tempo", "sort artist desc"] {
        let message = parse_line(line).expect_err(line);
        for word in ["name", "artist", "album", "track", "length", "year"] {
            assert!(message.contains(word), "{line:?}: {message}");
        }
    }
}

#[test]
fn a_view_name_is_one_of_the_eight_roots() {
    for name in ViewName::ALL {
        assert_eq!(
            parse_line(&format!("view {}", name.key())),
            Ok(Command::View(name)),
            "{}",
            name.key()
        );
    }
    for line in ["view", "view songs", "view Genres", "view genres extra"] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
}

#[test]
fn a_trailing_newline_and_surrounding_whitespace_are_ignored() {
    assert_eq!(parse_line("  next\r\n"), Ok(Command::Next));
    assert_eq!(parse_line("volume\t55\n"), Ok(Command::Volume(55)));
}

// `visualization-fullscreen` and `visualization-windowed` take no argument, so
// trailing text is refused by the same extra-argument check as the other
// no-argument window commands.
#[test]
fn visualization_mode_commands_take_no_argument() {
    for (name, command) in [
        ("visualization-fullscreen", Command::VisualizationFullscreen),
        ("visualization-windowed", Command::VisualizationWindowed),
    ] {
        assert_eq!(parse_line(name), Ok(command));
        assert_eq!(
            parse_line(&format!("{name} extra")),
            Err(format!("unexpected argument \"extra\" after \"{name}\"")),
            "{name}"
        );
    }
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
    remainder_helpers::assert_control_characters_refused("play-url", "URL");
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
    assert_eq!(
        reply,
        format!(
            "error: the command line is over the {MAX_COMMAND_BYTES}-byte remote-control limit\n"
        )
    );
    assert!(
        receiver.recv_timeout(Duration::from_millis(200)).is_err(),
        "a refused line must not deliver a message"
    );

    let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
}

// The client refuses a line the listener could not accept before it touches
// the socket, naming the size and the cap; a line exactly at the cap still
// reaches the connect attempt, so the boundary matches the listener's own.
#[cfg(unix)]
#[test]
fn a_command_line_over_the_cap_is_refused_before_connecting() {
    let path = test_socket_path();
    let prefix = "search ".len();
    let at_cap = Command::Search("x".repeat(MAX_COMMAND_BYTES - 1 - prefix));
    assert_eq!(at_cap.line().len() + 1, MAX_COMMAND_BYTES);
    let failure = send(&path, at_cap).expect_err("no listener should answer");
    assert!(
        matches!(failure, SendFailure::Unreachable(_)),
        "{failure:?}"
    );

    let over_cap = Command::Search("x".repeat(MAX_COMMAND_BYTES - prefix));
    assert_eq!(over_cap.line().len() + 1, MAX_COMMAND_BYTES + 1);
    let failure = send(&path, over_cap).expect_err("an over-cap line should be refused");
    match &failure {
        SendFailure::Oversized { bytes } => assert_eq!(*bytes, MAX_COMMAND_BYTES + 1),
        other => panic!("expected an oversized refusal, got {other:?}"),
    }
    let report = failure.report(&path);
    assert!(
        report.contains(&format!("{}-byte wire line", MAX_COMMAND_BYTES + 1)),
        "{report}"
    );
    assert!(
        report.contains(&format!("{MAX_COMMAND_BYTES}-byte remote-control limit")),
        "{report}"
    );
    assert!(!report.contains("no running player"), "{report}");
}

// The note cap the Edit note box's submit enforces must sit at or above the
// longest note the wire can carry: the client refuses a `set-note` line over
// MAX_COMMAND_BYTES including its newline, and the command name, its space,
// and the newline leave the text below MAX_NOTE_BYTES, so every note the
// remote route can deliver is within the box's cap and needs no refusal of
// its own.
#[test]
fn the_note_cap_sits_above_the_longest_note_the_wire_can_carry() {
    let overhead = "set-note ".len() + 1; // the name, one space, and the newline
    let longest_wire_note = MAX_COMMAND_BYTES - overhead;
    assert!(
        crate::settings::MAX_NOTE_BYTES >= longest_wire_note,
        "MAX_NOTE_BYTES {} must be at least the {}-byte longest note the wire can carry",
        crate::settings::MAX_NOTE_BYTES,
        longest_wire_note
    );
}

// The title-format cap the Preferences title box's submit enforces must sit at
// or above the longest format the wire can carry: the client refuses a
// `set-title-format` line over MAX_COMMAND_BYTES including its newline, and the
// command name, its space, and the newline leave the text below
// MAX_TITLE_FORMAT_BYTES, so every format the remote route can deliver is
// within the box's cap and needs no refusal of its own.
#[test]
fn the_title_format_cap_sits_above_the_longest_format_the_wire_can_carry() {
    let overhead = "set-title-format ".len() + 1; // the name, one space, and the newline
    let longest_wire_format = MAX_COMMAND_BYTES - overhead;
    assert!(
        crate::settings::MAX_TITLE_FORMAT_BYTES >= longest_wire_format,
        "MAX_TITLE_FORMAT_BYTES {} must be at least the {}-byte longest format the wire can carry",
        crate::settings::MAX_TITLE_FORMAT_BYTES,
        longest_wire_format
    );
}

// The name cap the shared `naming::checked_name` rule enforces must sit at or
// above the longest name the wire can carry: the client refuses a command line
// over MAX_COMMAND_BYTES including its newline, and the longest name-carrying
// command name, its space, and the newline leave the name below
// MAX_NAME_BYTES, so every name the remote routes can deliver passes the rule
// and needs no refusal of its own.
#[test]
fn the_name_cap_sits_above_the_longest_name_the_wire_can_carry() {
    let overhead = "add-current-to-list ".len() + 1; // the command, its space, and the newline
    let longest_wire_name = MAX_COMMAND_BYTES - overhead;
    assert!(
        crate::settings::MAX_NAME_BYTES >= longest_wire_name,
        "MAX_NAME_BYTES {} must be at least the {}-byte longest name the wire can carry",
        crate::settings::MAX_NAME_BYTES,
        longest_wire_name
    );
}

// The play-URL cap the Play URL panel's submit enforces must sit at or above
// the longest URL the wire can carry: the client refuses a `play-url` line
// over MAX_COMMAND_BYTES including its newline, and the command name, its
// space, and the newline leave the URL below MAX_PLAY_URL_BYTES, so every URL
// the remote route can deliver is within the panel's cap and needs no refusal
// of its own.
#[test]
fn the_play_url_cap_sits_above_the_longest_url_the_wire_can_carry() {
    let overhead = "play-url ".len() + 1; // the command, its space, and the newline
    let longest_wire_url = MAX_COMMAND_BYTES - overhead;
    assert!(
        crate::settings::MAX_PLAY_URL_BYTES >= longest_wire_url,
        "MAX_PLAY_URL_BYTES {} must be at least the {}-byte longest URL the wire can carry",
        crate::settings::MAX_PLAY_URL_BYTES,
        longest_wire_url
    );
}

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
fn an_accepted_reply_is_not_a_refusal() {
    assert_eq!(refusal("ok next\n", &Command::Next), None);
    assert_eq!(refusal("ok fade-stop\n", &Command::FadeStop), None);
    assert_eq!(refusal("  ok volume 25\r\n", &Command::Volume(25)), None);
    assert_eq!(refusal("ok balance 50\n", &Command::Balance(50)), None);
    assert_eq!(refusal("ok volume-up\n", &Command::VolumeUp), None);
    assert_eq!(refusal("ok volume-down\n", &Command::VolumeDown), None);
    assert_eq!(refusal("ok balance-left\n", &Command::BalanceLeft), None);
    assert_eq!(refusal("ok balance-right\n", &Command::BalanceRight), None);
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
    assert_eq!(refusal("ok back-10\n", &Command::BackTen), None);
    assert_eq!(refusal("ok forward-10\n", &Command::ForwardTen), None);
    assert_eq!(refusal("ok back\n", &Command::Back), None);
    assert_eq!(refusal("ok clear-search\n", &Command::ClearSearch), None);
    assert_eq!(
        refusal("ok reload-library\n", &Command::ReloadLibrary),
        None
    );
    assert_eq!(refusal("ok options\n", &Command::OptionsMenu), None);
    assert_eq!(refusal("ok sort-menu\n", &Command::SortMenu), None);
    assert_eq!(refusal("ok file-info\n", &Command::FileInfo), None);
    assert_eq!(
        refusal(
            "ok set-note Great take\n",
            &Command::SetNote("Great take".to_string())
        ),
        None
    );
    assert_eq!(refusal("ok clear-note\n", &Command::ClearNote), None);
    assert_eq!(
        refusal(
            "ok set-title-format %a - %t\n",
            &Command::SetTitleFormat("%a - %t".to_string())
        ),
        None
    );
    assert_eq!(
        refusal("ok clear-title-format\n", &Command::ClearTitleFormat),
        None
    );
    assert_eq!(
        refusal(
            "ok set-output-device Headphones\n",
            &Command::SetOutputDevice("Headphones".to_string())
        ),
        None
    );
    assert_eq!(
        refusal("ok clear-output-device\n", &Command::ClearOutputDevice),
        None
    );
    assert_eq!(
        refusal(
            "ok visualization-fullscreen\n",
            &Command::VisualizationFullscreen
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok visualization-windowed\n",
            &Command::VisualizationWindowed
        ),
        None
    );
    assert_eq!(refusal("ok preferences\n", &Command::Preferences), None);
    assert_eq!(refusal("ok jump-time\n", &Command::JumpTime), None);
    assert_eq!(refusal("ok jump-file\n", &Command::JumpFile), None);
    assert_eq!(refusal("ok about\n", &Command::About), None);
    assert_eq!(refusal("ok bookmarks\n", &Command::Bookmarks), None);
    assert_eq!(
        refusal("ok clear-bookmarks\n", &Command::ClearBookmarks),
        None
    );
    assert_eq!(
        refusal(
            "ok delete-bookmark https://radio.example/live\n",
            &Command::DeleteBookmark("https://radio.example/live".to_string())
        ),
        None
    );
    assert_eq!(refusal("ok save-list\n", &Command::SaveList), None);
    assert_eq!(refusal("ok save-preset\n", &Command::SavePreset), None);
    assert_eq!(
        refusal(
            "ok save-preset-as My Studio\n",
            &Command::SavePresetAs("My Studio".to_string())
        ),
        None
    );
    assert_eq!(
        refusal("ok remove-selected\n", &Command::RemoveSelected),
        None
    );
    assert_eq!(refusal("ok play-group\n", &Command::PlayGroup), None);
    assert_eq!(refusal("ok remove-all\n", &Command::RemoveAll), None);
    assert_eq!(
        refusal("ok remove-duplicates\n", &Command::RemoveDuplicates),
        None
    );
    assert_eq!(refusal("ok crop\n", &Command::Crop), None);
    assert_eq!(refusal("ok eq-processing\n", &Command::EqProcessing), None);
    assert_eq!(refusal("ok eq-auto\n", &Command::EqAuto), None);
    assert_eq!(
        refusal("ok reverse-browse\n", &Command::ReverseBrowse),
        None
    );
    assert_eq!(
        refusal("ok randomize-browse\n", &Command::RandomizeBrowse),
        None
    );
    assert_eq!(refusal("ok move-row-up\n", &Command::MoveRowUp), None);
    assert_eq!(refusal("ok move-row-down\n", &Command::MoveRowDown), None);
    assert_eq!(
        refusal("ok move-row-to-top\n", &Command::MoveRowToTop),
        None
    );
    assert_eq!(
        refusal("ok move-row-to-bottom\n", &Command::MoveRowToBottom),
        None
    );
    assert_eq!(refusal("ok move-list-up\n", &Command::MoveListUp), None);
    assert_eq!(refusal("ok move-list-down\n", &Command::MoveListDown), None);
    assert_eq!(
        refusal("ok move-list-to-top\n", &Command::MoveListToTop),
        None
    );
    assert_eq!(
        refusal("ok move-list-to-bottom\n", &Command::MoveListToBottom),
        None
    );
    assert_eq!(refusal("ok delete-list\n", &Command::DeleteList), None);
    assert_eq!(refusal("ok open-selected\n", &Command::OpenSelected), None);
    assert_eq!(
        refusal("ok open-browse-context\n", &Command::OpenBrowseContext),
        None
    );
    assert_eq!(refusal("ok dismiss\n", &Command::Dismiss), None);
    assert_eq!(refusal("ok scroll-top\n", &Command::ScrollTop), None);
    assert_eq!(refusal("ok scroll-bottom\n", &Command::ScrollBottom), None);
    assert_eq!(refusal("ok scroll-page-up\n", &Command::ScrollPageUp), None);
    assert_eq!(
        refusal("ok scroll-page-down\n", &Command::ScrollPageDown),
        None
    );
    assert_eq!(
        refusal("ok move-selection-up\n", &Command::MoveSelectionUp),
        None
    );
    assert_eq!(
        refusal("ok move-selection-down\n", &Command::MoveSelectionDown),
        None
    );
    assert_eq!(refusal("ok select-row 3\n", &Command::SelectRow(3)), None);
    assert_eq!(
        refusal("ok view genres\n", &Command::View(ViewName::Genres)),
        None
    );
    assert_eq!(
        refusal("ok search echo\n", &Command::Search("echo".to_string())),
        None
    );
    assert_eq!(
        refusal(
            "ok catalog-search catalog hit\n",
            &Command::CatalogSearch("catalog hit".to_string())
        ),
        None
    );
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
    assert_eq!(
        refusal(
            "ok add-current-to-list Morning Drive\n",
            &Command::AddCurrentToList("Morning Drive".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok add-all-to-list Morning Drive\n",
            &Command::AddAllToList("Morning Drive".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok add-album-to-list Morning Drive\n",
            &Command::AddAlbumToList("Morning Drive".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok add-artist-to-list Morning Drive\n",
            &Command::AddArtistToList("Morning Drive".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok add-list-to-list Morning Drive\n",
            &Command::AddListToList("Morning Drive".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok add-group-to-list Morning Drive\n",
            &Command::AddGroupToList("Morning Drive".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok open-list Morning Drive\n",
            &Command::OpenList("Morning Drive".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok play-list Morning Drive\n",
            &Command::PlayList("Morning Drive".to_string())
        ),
        None
    );
}

/// A fresh test directory named for this process and a counter, so
/// concurrent test runs on the shared host cannot collide on a socket path.
///
/// The directory name stays short (`np-<pid>-<counter>`): the socket path is
/// `TMPDIR/np-<pid>-<counter>/nostalgia.sock`, and a socket path must fit the
/// platform's `sun_path` budget (104 bytes on macOS) even under a deep
/// per-run TMPDIR — a 68-char one already spends most of it. The budget test
/// below pins the fit.
#[cfg(unix)]
fn test_socket_path() -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let unique = NEXT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir()
        .join(format!("np-{}-{unique}", std::process::id()))
        .join(SOCKET_FILE_NAME)
}

// The test socket path must bind: a path at or over the platform's `sun_path`
// budget is refused by `bind` with "path must be shorter than SUN_LEN" before
// it touches the filesystem. The deep per-run TMPDIR on this host (68 chars)
// is what pushed the old long directory name over the macOS 103-byte limit;
// this test names that cause instead of leaving the refusal to each listener
// test.
#[cfg(unix)]
#[test]
fn the_test_socket_path_fits_the_platform_socket_path_limit() {
    let path = test_socket_path();
    let len = path.as_os_str().len();
    // macOS `sun_path` is 104 bytes (so a path of 103 bytes is the longest
    // bindable); Linux and the other unix targets here allow 107.
    let limit = if cfg!(target_os = "macos") { 103 } else { 107 };
    assert!(
        len <= limit,
        "the test socket path is {len} bytes, over the {limit}-byte socket-path \n\
         limit on this platform; TMPDIR is {:?} ({} bytes) — shorten the test \n\
         directory name in test_socket_path or use a shallower TMPDIR",
        std::env::temp_dir(),
        std::env::temp_dir().as_os_str().len()
    );
}

/// A fresh socket path whose directory is created with `mode`, for tests that
/// start from an existing socket directory (a fake or stale player's, or one
/// another account left writable) instead of letting the listener create it.
#[cfg(unix)]
fn test_socket_path_with_dir_mode(mode: u32) -> PathBuf {
    let path = test_socket_path();
    let parent = path.parent().expect("the test path has a directory");
    std::fs::create_dir_all(parent).expect("the test directory should be created");
    crate::test_support::set_mode(parent, mode);
    path
}
