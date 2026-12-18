//! The saved-state printers' stream and exit-code contract, end to end
//! through the real binary: `--print-lists`, `--print-bookmarks`, `--print-recently-played`,
//! `--print-notes`, `--print-keys`, `--print-eq`, `--print-repeat`,
//! `--print-shuffle`, `--print-always-on-top`, `--print-autoscroll`,
//! `--print-time-display`, and `--print-playlist-window-shade` each run an arm of
//! `src/cli/dispatch.rs` that loads the settings file read-only through
//! `FileStore::load_from_environment()` and prints the saved state — or the
//! family's empty or default case — on stdout, then exits 0 before sign-in
//! or the window. The renderers and the parser are pinned in-process
//! (`src/cli/tests.rs`); only a child process of the binary can pin that
//! each arm reads the state its flag names, routes the text to stdout, stays
//! silent on stderr, and exits 0 — the glue no in-process test reaches. The
//! saved-content case gives every collection, the eq state, the two
//! transport toggles, the always-on-top toggle, the autoscroll flag, the
//! time-display mode, and the playlist-window shade flag a distinct shape —
//! the toggles opposite booleans, the autoscroll flag's saved `false`, the
//! mode the file's own saved word, the shade flag's saved `true` — so a
//! swapped renderer fails — so an arm that renders another flag's state
//! prints the wrong text and fails.

mod common;

/// The eq state `--print-eq` renders for the bands and preamp the saved case
/// below stores: `eq on`, `auto off`, `preset Rock`, `preamp 3.5 dB`, then
/// the ten `band <n> <g> dB` lines numbered 1–10, band *n* showing the
/// file's 0-based `eq_band_{n-1}` gain in the f32 `Display` format the
/// writer's lines use (`eq_state_text`'s documented contract, pinned
/// in-process by `eq_state_text_renders_the_saved_eq_state`).
fn saved_eq_text() -> String {
    let mut text = String::from("eq on\nauto off\npreset Rock\npreamp 3.5 dB\n");
    for band in 1..=10 {
        text.push_str(&format!("band {band} {} dB\n", band - 1));
    }
    text
}

/// The eq state `--print-eq` renders with no settings loaded: the defaults
/// the next launch resumes with — `eq off`, `auto off`, `preset none`,
/// `preamp 0 dB`, every band `0 dB` (`eq_state_text`'s documented `None`
/// case).
fn default_eq_text() -> String {
    let mut text = String::from("eq off\nauto off\npreset none\npreamp 0 dB\n");
    for band in 1..=10 {
        text.push_str(&format!("band {band} 0 dB\n"));
    }
    text
}

#[test]
fn the_saved_state_printers_print_the_saved_content_on_stdout_and_exit_0() {
    // Every collection, the eq state, the two transport toggles, the
    // always-on-top toggle, the autoscroll flag, the time-display mode, the
    // playlist-window flag, and the playlist-window shade flag carry
    // distinct, recognizable content — the toggles opposite booleans, the
    // autoscroll flag's saved `false`, the mode the file's saved `remaining`
    // word, the playlist flags' saved `true`, so a swapped renderer fails —
    // so an arm that renders another flag's state — or reads the wrong field
    // — prints the wrong text and fails. The file's rows are the loader's
    // own accepted shapes:
    // `user_playlist=<name>:<ids>`,
    // `bookmark=<url>`, `recently_played=<id>,<id>`,
    // `note-<song-id>=<note>`, `key-<action>=<keysym>`
    // (an empty value the explicit unbind), the `eq_` keys, the
    // `repeat=`/`shuffle=`/`always_on_top=`/`playlist_window_visible=`/
    // `playlist_window_shaded=` Rust-boolean lines, `autoscroll=<bool>`, and
    // the `time_display=` word line. The expected text is each renderer's
    // documented contract: list names and bookmark URLs one per line in
    // stored order, the Recently Played ids one per line in stored order —
    // newest first; notes as `<song-id>:
    // <note>` in the loaded map's `BTreeMap` id order, so `song-10`
    // precedes `song-2` in byte order; key overrides as `<action>
    // <keysym>` in action-name order with the keysym in canonical form
    // (`key-play=CTRL+alt+p` prints `play ctrl+alt+p`, `key-shuffle=`
    // prints `shuffle unbound`); the eq state as `saved_eq_text` builds it.
    let dir = common::scratch_dir("saved");
    let path = dir.join("settings.ini");
    std::fs::write(
        &path,
        "user_playlist=Morning Drive:song-1,song-2\n\
         user_playlist=Late Night:song-3\n\
         bookmark=https://one.example/live\n\
         bookmark=https://two.example/stream\n\
         recently_played=song-7,song-3\n\
         note-song-2=Buy this one\n\
         note-song-10=Second note\n\
         key-play=CTRL+alt+p\n\
         key-shuffle=\n\
         eq_enabled=true\n\
         eq_auto=false\n\
         eq_preamp=3.5\n\
         eq_band_0=0\neq_band_1=1\neq_band_2=2\neq_band_3=3\neq_band_4=4\n\
         eq_band_5=5\neq_band_6=6\neq_band_7=7\neq_band_8=8\neq_band_9=9\n\
         eq_preset=Rock\n\
         repeat=true\n\
         shuffle=false\n\
         always_on_top=true\n\
         autoscroll=false\n\
         time_display=remaining\n\
         playlist_window_visible=true\n\
         playlist_window_shaded=true\n",
    )
    .expect("the scratch settings file writes");
    let cases = [
        ("--print-lists", "Morning Drive\nLate Night\n".to_string()),
        (
            "--print-bookmarks",
            "https://one.example/live\nhttps://two.example/stream\n".to_string(),
        ),
        (
            "--print-notes",
            "song-10: Second note\nsong-2: Buy this one\n".to_string(),
        ),
        (
            "--print-keys",
            "play ctrl+alt+p\nshuffle unbound\n".to_string(),
        ),
        ("--print-recently-played", "song-7\nsong-3\n".to_string()),
        ("--print-eq", saved_eq_text()),
        ("--print-repeat", "repeat on\n".to_string()),
        ("--print-shuffle", "shuffle off\n".to_string()),
        ("--print-always-on-top", "always on top on\n".to_string()),
        ("--print-autoscroll", "autoscroll off\n".to_string()),
        (
            "--print-time-display",
            "time display remaining\n".to_string(),
        ),
        (
            "--print-playlist-window",
            "playlist window on\n".to_string(),
        ),
        (
            "--print-playlist-window-shade",
            "playlist window shade on\n".to_string(),
        ),
    ];
    for (flag, expected) in cases {
        // The helper pins the success shape — exit 0, silent stderr — so a
        // refusal, a warning, or a panic report fails with the args named.
        assert_eq!(
            common::run_success(&[flag], &path),
            expected,
            "{flag} prints its own saved state"
        );
    }
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}

#[test]
fn the_saved_state_printers_with_no_settings_file_print_the_empty_cases_and_eq_defaults_and_exit_0()
{
    // A path nothing writes inside a private scratch directory: the loader's
    // missing-file case, the normal first run, which records nothing on
    // stderr.
    let dir = common::scratch_dir("missing");
    let path = dir.join("absent.ini");
    // The five collection printers' empty case: `None` renders nothing —
    // the family's empty case, not a refusal and not an empty line.
    for flag in [
        "--print-lists",
        "--print-bookmarks",
        "--print-recently-played",
        "--print-notes",
        "--print-keys",
    ] {
        let stdout = common::run_success(&[flag], &path);
        assert_eq!(
            stdout, "",
            "{flag} prints nothing with no settings file: {stdout:?}"
        );
    }
    // `--print-eq` always prints a state: a missing file falls back to the
    // defaults the next launch resumes with — `eq_state_text`'s documented
    // `None` case, the same text the in-process test pins.
    let stdout = common::run_success(&["--print-eq"], &path);
    assert_eq!(
        stdout,
        default_eq_text(),
        "--print-eq prints the default state: {stdout:?}"
    );
    // The transport toggles, the always-on-top toggle, the playlist-window
    // shade flag, and the time-display mode always print a state too: a
    // missing file falls back to the defaults the next launch resumes with —
    // `off` and `time display elapsed`, the `eq_state_text` no-file shape the
    // renderers document, not the empty string the collection printers show.
    for (flag, expected) in [
        ("--print-repeat", "repeat off\n"),
        ("--print-shuffle", "shuffle off\n"),
        ("--print-always-on-top", "always on top off\n"),
        ("--print-time-display", "time display elapsed\n"),
        (
            "--print-playlist-window-shade",
            "playlist window shade off\n",
        ),
    ] {
        let stdout = common::run_success(&[flag], &path);
        assert_eq!(
            stdout, expected,
            "{flag} prints the default state: {stdout:?}"
        );
    }
    // `--print-autoscroll` also always prints a state: the flag defaults to
    // on, so the missing file prints `autoscroll on`, the default the next
    // launch resumes with (`autoscroll_state_text`'s documented `None` case).
    let stdout = common::run_success(&["--print-autoscroll"], &path);
    assert_eq!(
        stdout, "autoscroll on\n",
        "--print-autoscroll prints the default: {stdout:?}"
    );
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}

#[test]
fn the_toggle_printers_with_an_unusable_line_print_the_default_and_report_and_exit_0() {
    // Hand-edited `repeat=abc`, `shuffle=maybe`, `always_on_top=abc`,
    // `time_display=abc`, and `playlist_window_shaded=abc`: the loader's
    // `parse_into` refuses each value, the
    // slots keep the default `false`, and the loader's own stderr report for
    // the line stands — the flags print the default the next launch restores.
    let dir = common::scratch_dir("toggle-unusable");
    let path = dir.join("settings.ini");
    std::fs::write(
        &path,
        "repeat=abc\nshuffle=maybe\nalways_on_top=abc\ntime_display=abc\nplaylist_window_shaded=abc\n",
    )
    .expect("the scratch settings file writes");
    for (flag, expected, report) in [
        (
            "--print-repeat",
            "repeat off\n",
            "the 'repeat' value 'abc' cannot be used",
        ),
        (
            "--print-shuffle",
            "shuffle off\n",
            "the 'shuffle' value 'maybe' cannot be used",
        ),
        (
            "--print-always-on-top",
            "always on top off\n",
            "the 'always_on_top' value 'abc' cannot be used",
        ),
        (
            "--print-time-display",
            "time display elapsed\n",
            "the 'time_display' value 'abc' cannot be used",
        ),
        (
            "--print-playlist-window-shade",
            "playlist window shade off\n",
            "the 'playlist_window_shaded' value 'abc' cannot be used",
        ),
    ] {
        let (code, stdout, stderr) = common::run(&[flag], &path);
        assert_eq!(code, Some(0), "{flag} exits 0: {stderr:?}");
        assert_eq!(stdout, expected, "{flag} prints the default: {stdout:?}");
        assert!(
            stderr.contains(report),
            "{flag} carries the loader's report for the unusable line: {stderr:?}"
        );
    }
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}

#[test]
fn the_manual_advance_printer_prints_the_saved_flag_on_stdout_and_exit_0() {
    // The saved case carries `manual_advance=true` — the file's boolean,
    // not the printed word — so a default-rendering or swapped arm prints
    // `manual advance off` and fails.
    let dir = common::scratch_dir("manual-advance");
    let path = dir.join("settings.ini");
    std::fs::write(&path, "manual_advance=true\n").expect("the scratch settings file writes");
    assert_eq!(
        common::run_success(&["--print-manual-advance"], &path),
        "manual advance on\n",
        "the saved flag prints its own state"
    );

    // The no-file case prints the default the next launch restores, the
    // `--print-eq` shape: a path nothing writes inside the same private
    // scratch directory.
    assert_eq!(
        common::run_success(&["--print-manual-advance"], &dir.join("absent.ini")),
        "manual advance off\n",
        "no settings file prints the default off"
    );

    // A hand-edited unusable line prints the default too; the loader's own
    // stderr report for the line stands, so stderr is not empty here.
    let malformed = dir.join("malformed.ini");
    std::fs::write(&malformed, "manual_advance=abc\n").expect("the malformed settings file writes");
    let (code, stdout, stderr) = common::run(&["--print-manual-advance"], &malformed);
    assert_eq!(code, Some(0), "--print-manual-advance exits 0: {stderr:?}");
    assert_eq!(
        stdout, "manual advance off\n",
        "an unusable line prints the default off"
    );
    assert!(
        !stderr.is_empty(),
        "the loader reports the unusable line on stderr"
    );
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}

#[test]
fn the_shade_printer_prints_the_saved_flag_on_stdout_and_exit_0() {
    // The saved case carries `shade=true` — the file's boolean, not the
    // printed word — so a default-rendering or swapped arm prints `shade
    // off` and fails; the `shade=false` rewrite pins the other side.
    let dir = common::scratch_dir("shade");
    let path = dir.join("settings.ini");
    std::fs::write(&path, "shade=true\n").expect("the scratch settings file writes");
    let stdout = common::run_success(&["--print-shade"], &path);
    assert_eq!(
        stdout, "shade on\n",
        "the saved flag prints its own state: {stdout:?}"
    );

    // `shade=false` prints the other word — a renderer stuck on `on` fails.
    std::fs::write(&path, "shade=false\n").expect("the scratch settings file writes");
    let stdout = common::run_success(&["--print-shade"], &path);
    assert_eq!(
        stdout, "shade off\n",
        "the saved flag prints its own state: {stdout:?}"
    );

    // The no-file case prints the default the next launch restores, the
    // `--print-eq` shape: a path nothing writes inside the same private
    // scratch directory.
    let stdout = common::run_success(&["--print-shade"], &dir.join("absent.ini"));
    assert_eq!(
        stdout, "shade off\n",
        "no settings file prints the default off: {stdout:?}"
    );

    // A hand-edited unusable line prints the default too; the loader's own
    // stderr report for the line stands, so stderr is not empty here.
    let malformed = dir.join("malformed.ini");
    std::fs::write(&malformed, "shade=abc\n").expect("the malformed settings file writes");
    let (code, stdout, stderr) = common::run(&["--print-shade"], &malformed);
    assert_eq!(code, Some(0), "--print-shade exits 0: {stderr:?}");
    assert_eq!(
        stdout, "shade off\n",
        "an unusable line prints the default off"
    );
    assert!(
        !stderr.is_empty(),
        "the loader reports the unusable line on stderr"
    );
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}

#[test]
fn the_playlist_window_printer_prints_the_saved_flag_on_stdout_and_exit_0() {
    // The saved case carries `playlist_window_visible=true` — the file's
    // boolean, not the printed word — so a default-rendering or swapped arm
    // prints `playlist window off` and fails.
    let dir = common::scratch_dir("playlist-window");
    let path = dir.join("settings.ini");
    std::fs::write(&path, "playlist_window_visible=true\n")
        .expect("the scratch settings file writes");
    assert_eq!(
        common::run_success(&["--print-playlist-window"], &path),
        "playlist window on\n",
        "the saved flag prints its own state"
    );

    // The no-file case prints the default the next launch resumes with, the
    // `--print-eq` shape: a path nothing writes inside the same private
    // scratch directory.
    assert_eq!(
        common::run_success(&["--print-playlist-window"], &dir.join("absent.ini")),
        "playlist window off\n",
        "no settings file prints the default off"
    );

    // A hand-edited unusable line prints the default too; the loader's own
    // stderr report for the line stands, so stderr is not empty here.
    let malformed = dir.join("malformed.ini");
    std::fs::write(&malformed, "playlist_window_visible=abc\n")
        .expect("the malformed settings file writes");
    let (code, stdout, stderr) = common::run(&["--print-playlist-window"], &malformed);
    assert_eq!(code, Some(0), "--print-playlist-window exits 0: {stderr:?}");
    assert_eq!(
        stdout, "playlist window off\n",
        "an unusable line prints the default off"
    );
    assert!(
        !stderr.is_empty(),
        "the loader reports the unusable line on stderr"
    );
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}

#[test]
fn the_visualization_window_printer_prints_the_saved_flag_on_stdout_and_exit_0() {
    // The saved case carries `visualization_window_visible=true` — the
    // file's boolean, not the printed word — so a default-rendering or
    // swapped arm prints `visualization window off` and fails.
    let dir = common::scratch_dir("visualization-window");
    let path = dir.join("settings.ini");
    std::fs::write(&path, "visualization_window_visible=true\n")
        .expect("the scratch settings file writes");
    assert_eq!(
        common::run_success(&["--print-visualization-window"], &path),
        "visualization window on\n",
        "the saved flag prints its own state"
    );

    // A path nothing writes inside the scratch directory — the loader's
    // missing-file case — prints the `visualization window off` default the
    // next launch resumes with.
    assert_eq!(
        common::run_success(&["--print-visualization-window"], &dir.join("absent.ini")),
        "visualization window off\n",
        "no settings file prints the default off"
    );

    // A hand-edited unusable line prints the default too; the loader's own
    // stderr report for the line stands, so stderr is not empty here.
    let malformed = dir.join("malformed.ini");
    std::fs::write(&malformed, "visualization_window_visible=abc\n")
        .expect("the malformed settings file writes");
    let (code, stdout, stderr) = common::run(&["--print-visualization-window"], &malformed);
    assert_eq!(
        code,
        Some(0),
        "--print-visualization-window exits 0: {stderr:?}"
    );
    assert_eq!(
        stdout, "visualization window off\n",
        "an unusable line prints the default off"
    );
    assert!(
        !stderr.is_empty(),
        "the loader reports the unusable line on stderr"
    );
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}

#[test]
fn the_eq_panel_printer_prints_the_saved_flag_on_stdout_and_exit_0() {
    // The saved case carries `eq_panel_visible=true` — the file's boolean,
    // not the printed word — so a default-rendering or swapped arm prints
    // `eq panel off` and fails. The panel flags default to on, unlike the
    // transport toggles, so the no-file and malformed cases print `on`.
    let dir = common::scratch_dir("eq-panel");
    let path = dir.join("settings.ini");
    std::fs::write(&path, "eq_panel_visible=true\n").expect("the scratch settings file writes");
    assert_eq!(
        common::run_success(&["--print-eq-panel"], &path),
        "eq panel on\n",
        "the saved flag prints its own state"
    );

    // The saved `false` prints `off` — the renderer's other direction.
    let off = dir.join("off.ini");
    std::fs::write(&off, "eq_panel_visible=false\n").expect("the off settings file writes");
    assert_eq!(
        common::run_success(&["--print-eq-panel"], &off),
        "eq panel off\n",
        "the saved false prints off"
    );

    // The no-file case prints the default the next launch resumes with,
    // `on` — the panel flags default to true — with the loader's
    // missing-file silence: a path nothing writes inside the same private
    // scratch directory.
    assert_eq!(
        common::run_success(&["--print-eq-panel"], &dir.join("absent.ini")),
        "eq panel on\n",
        "no settings file prints the default on"
    );

    // A hand-edited unusable line prints the default too; the loader's own
    // stderr report for the line stands, so stderr is not empty here.
    let malformed = dir.join("malformed.ini");
    std::fs::write(&malformed, "eq_panel_visible=abc\n")
        .expect("the malformed settings file writes");
    let (code, stdout, stderr) = common::run(&["--print-eq-panel"], &malformed);
    assert_eq!(code, Some(0), "--print-eq-panel exits 0: {stderr:?}");
    assert_eq!(
        stdout, "eq panel on\n",
        "an unusable line prints the default on"
    );
    assert!(
        !stderr.is_empty(),
        "the loader reports the unusable line on stderr"
    );
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}

#[test]
fn the_library_panel_printer_prints_the_saved_flag_on_stdout_and_exit_0() {
    // The library twin of the eq panel's printer test: the saved
    // `library_panel_visible=true` prints `library panel on`, the saved
    // `false` prints `off`, and — because the field defaults to true — the
    // no-file and malformed cases print `on`.
    let dir = common::scratch_dir("library-panel");
    let path = dir.join("settings.ini");
    std::fs::write(&path, "library_panel_visible=true\n")
        .expect("the scratch settings file writes");
    assert_eq!(
        common::run_success(&["--print-library-panel"], &path),
        "library panel on\n",
        "the saved flag prints its own state"
    );

    let off = dir.join("off.ini");
    std::fs::write(&off, "library_panel_visible=false\n").expect("the off settings file writes");
    assert_eq!(
        common::run_success(&["--print-library-panel"], &off),
        "library panel off\n",
        "the saved false prints off"
    );

    assert_eq!(
        common::run_success(&["--print-library-panel"], &dir.join("absent.ini")),
        "library panel on\n",
        "no settings file prints the default on"
    );

    let malformed = dir.join("malformed.ini");
    std::fs::write(&malformed, "library_panel_visible=abc\n")
        .expect("the malformed settings file writes");
    let (code, stdout, stderr) = common::run(&["--print-library-panel"], &malformed);
    assert_eq!(code, Some(0), "--print-library-panel exits 0: {stderr:?}");
    assert_eq!(
        stdout, "library panel on\n",
        "an unusable line prints the default on"
    );
    assert!(
        !stderr.is_empty(),
        "the loader reports the unusable line on stderr"
    );
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}

#[test]
fn the_visualizer_mode_printer_prints_the_saved_mode_on_stdout_and_exit_0() {
    // The three saved modes each print back under their own word: a file
    // carrying `visualizer_mode=scope` prints `visualizer scope`, and the
    // `off` and `spectrum` files print their own words — an arm that
    // rendered a toggle word, or stuck to the default, prints the wrong
    // text and fails.
    let dir = common::scratch_dir("visualizer-mode");
    let path = dir.join("settings.ini");
    std::fs::write(&path, "visualizer_mode=scope\n").expect("the scratch settings file writes");
    assert_eq!(
        common::run_success(&["--print-visualizer-mode"], &path),
        "visualizer scope\n",
        "the saved scope mode prints its own word"
    );

    std::fs::write(&path, "visualizer_mode=off\n").expect("the scratch settings file writes");
    assert_eq!(
        common::run_success(&["--print-visualizer-mode"], &path),
        "visualizer off\n",
        "the saved off mode prints its own word"
    );

    std::fs::write(&path, "visualizer_mode=spectrum\n").expect("the scratch settings file writes");
    assert_eq!(
        common::run_success(&["--print-visualizer-mode"], &path),
        "visualizer spectrum\n",
        "the saved spectrum mode prints its own word"
    );

    // The legacy line maps at load — `visualizer_visible=false` becomes the
    // `off` mode, `true` the spectrum — so the flag reports what the file
    // actually holds after the loader's mapping, not the raw line.
    std::fs::write(&path, "visualizer_visible=false\n").expect("the legacy settings file writes");
    assert_eq!(
        common::run_success(&["--print-visualizer-mode"], &path),
        "visualizer off\n",
        "the legacy visible=false line maps to off"
    );
    std::fs::write(&path, "visualizer_visible=true\n").expect("the legacy settings file writes");
    assert_eq!(
        common::run_success(&["--print-visualizer-mode"], &path),
        "visualizer spectrum\n",
        "the legacy visible=true line maps to spectrum"
    );

    // A path nothing writes inside the scratch directory — the loader's
    // missing-file case — prints the `visualizer spectrum` default the next
    // launch resumes with.
    assert_eq!(
        common::run_success(&["--print-visualizer-mode"], &dir.join("absent.ini")),
        "visualizer spectrum\n",
        "no settings file prints the spectrum default"
    );

    // A hand-edited unusable line keeps the default; the loader's own stderr
    // report for the line stands, so stderr is not empty here.
    let malformed = dir.join("malformed.ini");
    std::fs::write(&malformed, "visualizer_mode=maybe\n")
        .expect("the malformed settings file writes");
    let (code, stdout, stderr) = common::run(&["--print-visualizer-mode"], &malformed);
    assert_eq!(code, Some(0), "--print-visualizer-mode exits 0: {stderr:?}");
    assert_eq!(
        stdout, "visualizer spectrum\n",
        "an unusable line prints the spectrum default"
    );
    assert!(
        !stderr.is_empty(),
        "the loader reports the unusable line on stderr"
    );
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}

#[test]
fn the_library_view_printer_prints_the_saved_view_on_stdout_and_exit_0() {
    // The saved case carries `library_view=all_songs` — the file's own word,
    // not the default — so a default-rendering or swapped arm prints
    // `library view artists` and fails; `playlists` pins the other direction.
    let dir = common::scratch_dir("library-view");
    let path = dir.join("settings.ini");
    std::fs::write(&path, "library_view=all_songs\n").expect("the scratch settings file writes");
    assert_eq!(
        common::run_success(&["--print-library-view"], &path),
        "library view all_songs\n",
        "the saved view prints its own word"
    );

    std::fs::write(&path, "library_view=playlists\n").expect("the scratch settings file writes");
    assert_eq!(
        common::run_success(&["--print-library-view"], &path),
        "library view playlists\n",
        "a second saved view prints its own word"
    );

    // A valid file with no `library_view=` line prints the default too.
    let lineless = dir.join("no-view.ini");
    std::fs::write(&lineless, "shade=true\n").expect("the line-less settings file writes");
    assert_eq!(
        common::run_success(&["--print-library-view"], &lineless),
        "library view artists\n",
        "a file with no library_view line prints the default"
    );

    // The no-file case prints the default the next launch resumes with —
    // `artists`, the `LibraryView::default()` word — with the loader's
    // missing-file silence: a path nothing writes inside the same private
    // scratch directory.
    assert_eq!(
        common::run_success(&["--print-library-view"], &dir.join("absent.ini")),
        "library view artists\n",
        "no settings file prints the default artists"
    );

    // A hand-edited unusable word prints the default too — the loader's
    // `from_key` arm keeps the default — and the loader's own stderr report
    // for the line stands, naming the unusable value.
    let malformed = dir.join("malformed.ini");
    std::fs::write(&malformed, "library_view=abc\n").expect("the malformed settings file writes");
    let (code, stdout, stderr) = common::run(&["--print-library-view"], &malformed);
    assert_eq!(code, Some(0), "--print-library-view exits 0: {stderr:?}");
    assert_eq!(
        stdout, "library view artists\n",
        "an unusable word prints the default artists"
    );
    assert!(
        stderr.contains("the 'library_view' value 'abc' cannot be used"),
        "the loader reports the unusable line on stderr: {stderr:?}"
    );
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}
