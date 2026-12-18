//! The saved-scalar printers' stream and exit-code contract, end to end
//! through the real binary: `--print-title-format`, `--print-skin`,
//! `--print-current-track`, `--print-last-play-url`, `--print-fade-out`,
//! `--print-volume`, `--print-balance`, and `--print-output-device` each run an arm of
//! `src/cli/dispatch.rs` that loads the settings file read-only through
//! `FileStore::load_from_environment()` and prints the saved scalar — or the
//! family's empty case — on stdout, then exits 0 before sign-in or the
//! window. The renderers and the parser are pinned in-process
//! (`src/cli/tests.rs`); only a child process of the binary can pin that
//! each arm reads the field its flag names, routes the text to stdout, stays
//! silent on stderr, and exits 0 — the glue no in-process test reaches. The
//! saved-values case gives every key a distinct value, so an arm that reads
//! the wrong field prints the wrong value and fails.

mod common;

#[test]
fn the_saved_scalar_printers_print_the_saved_values_on_stdout_and_exit_0() {
    // One distinct value per key, so an arm that reads the wrong field
    // prints the wrong value. The loader keeps the `title_format=`, `skin=`,
    // `current_track=`, `last_play_url=`, and `audio_device=` lines' text as
    // written, and
    // `fade_out_secs=7` sits inside the loader's accepted range, so each flag's
    // stdout is exactly the value the file holds on one line —
    // `saved_setting_value_text`, `saved_fade_out_secs_text`, and
    // `saved_output_device_text`'s contract: the value or number followed by
    // one newline, printable text passing through the escape unchanged. The
    // mixer lines hold the clamped fractions, so their flags print the 0–100
    // level those map to — `saved_mixer_level_text`'s contract: `volume=0.73`
    // prints `73` and `balance=-0.5` prints `25`, one newline each.
    let dir = common::scratch_dir("saved");
    let path = dir.join("settings.ini");
    std::fs::write(
        &path,
        "title_format=%n%a - %t\n\
         skin=/home/me/packs/classic.wsz\n\
         current_track=song-7\n\
         last_play_url=https://example.com/live?x=1&y=2\n\
         fade_out_secs=7\n\
         volume=0.73\n\
         balance=-0.5\n\
         audio_device=Kitchen Speaker\n",
    )
    .expect("the scratch settings file writes");
    let cases = [
        ("--print-title-format", "%n%a - %t\n"),
        ("--print-skin", "/home/me/packs/classic.wsz\n"),
        ("--print-current-track", "song-7\n"),
        (
            "--print-last-play-url",
            "https://example.com/live?x=1&y=2\n",
        ),
        ("--print-fade-out", "7\n"),
        ("--print-volume", "73\n"),
        ("--print-balance", "25\n"),
        ("--print-output-device", "Kitchen Speaker\n"),
    ];
    for (flag, expected) in cases {
        assert_eq!(
            common::run_success(&[flag], &path),
            expected,
            "{flag} prints its own saved value"
        );
    }
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}

#[test]
fn the_saved_scalar_printers_with_no_settings_file_print_the_empty_cases_and_exit_0() {
    // A path nothing writes inside a private scratch directory: the loader's
    // missing-file case, the normal first run, which records nothing on
    // stderr.
    let dir = common::scratch_dir("missing");
    let path = dir.join("absent.ini");
    // `--print-fade-out` always prints a number: a missing file falls back to
    // the default the next launch resumes with — `DEFAULT_FADE_OUT_SECS`,
    // which `src/settings.rs` defines as 2, the value the arm's `map_or`
    // names.
    let stdout = common::run_success(&["--print-fade-out"], &path);
    assert_eq!(
        stdout, "2\n",
        "--print-fade-out prints the default length: {stdout:?}"
    );
    // The seven scalar printers' empty case: `None` renders nothing — the
    // family's empty case, not a refusal and not an empty line.
    for flag in [
        "--print-title-format",
        "--print-skin",
        "--print-current-track",
        "--print-last-play-url",
        "--print-volume",
        "--print-balance",
        "--print-output-device",
    ] {
        let stdout = common::run_success(&[flag], &path);
        assert_eq!(
            stdout, "",
            "{flag} prints nothing with no settings file: {stdout:?}"
        );
    }
    std::fs::remove_dir_all(&dir).expect("the scratch directory removes");
}
