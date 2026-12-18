//! The saved-map printers' stream and exit-code contract, end to end through
//! the real binary: `--print-list-remotes` and `--print-resume-positions`
//! each run an arm of `src/cli/dispatch.rs` that loads the settings file
//! read-only through `FileStore::load_from_environment()` and prints the
//! saved map — or the family's empty case — on stdout, then exits 0 before
//! sign-in or the window. The renderers and the parser are pinned
//! in-process (`src/cli/tests.rs`, `src/settings/tests/`); only a child
//! process of the binary can pin that each arm reads the map its flag names,
//! routes the text to stdout, stays silent on stderr, and exits 0 — the glue
//! no in-process test reaches. The saved-content case gives the two maps
//! distinct, recognizable content — `<name>: <playlist-id>` lines whose ids
//! look like API replies beside `<song-id>: <seconds>` lines whose seconds
//! are plain decimals — so an arm that renders the other flag's map, or reads
//! the wrong field, prints the wrong text and fails.

mod common;

#[test]
fn the_list_remotes_and_resume_positions_printers_print_the_saved_maps_and_exit_0() {
    // The file's rows are the loader's own accepted shapes, and the remote
    // rows follow the `user_playlist=` rows they name: the loader applies a
    // `user_playlist_remote=<name>:<id>` line only against a saved list
    // already parsed from an earlier `user_playlist=<name>:<ids>` line, so a
    // file the writer produced reads back in one pass. The rows are
    // deliberately out of map order — the remote rows list `Zed Radio`
    // before `Alpha Mix`, the resume rows list `song-2` before `song-10`
    // and `album-9` — so the printed order can only be the loaded map's
    // `BTreeMap` order the two renderers document, never the file's row
    // order: `Alpha Mix` precedes `Zed Radio`, and `song-10` precedes
    // `song-2` in byte order.
    //
    // The expected text is each renderer's documented contract
    // (`saved_list_remotes_text` and `saved_resume_positions_text` in
    // `src/cli/print.rs`): every remote as `<name>: <remote>` and every
    // position as `<song-id>: <seconds>` — the song id with the `resume-`
    // key prefix stripped, the seconds the stored `u64` decimal, zero
    // included — one per line, in the loaded map's order. The two maps'
    // content is distinct in shape and value, so the two arms' closures
    // swapped — `--print-list-remotes` rendering the resume positions or
    // the reverse — print each other's text and fail the exact-string
    // asserts below.
    let dir = common::scratch_dir("saved-maps");
    let path = dir.join("settings.ini");
    std::fs::write(
        &path,
        "user_playlist=Zed Radio:song-1,song-2\n\
         user_playlist=Alpha Mix:song-3\n\
         user_playlist_remote=Zed Radio:p.zed.111\n\
         user_playlist_remote=Alpha Mix:p.alpha.222\n\
         resume-song-2=42\n\
         resume-song-10=0\n\
         resume-album-9=305\n",
    )
    .expect("the scratch settings file writes");
    let cases = [
        (
            "--print-list-remotes",
            "Alpha Mix: p.alpha.222\nZed Radio: p.zed.111\n".to_string(),
        ),
        (
            "--print-resume-positions",
            "album-9: 305\nsong-10: 0\nsong-2: 42\n".to_string(),
        ),
    ];
    for (flag, expected) in cases {
        // The helper pins the success shape — exit 0, silent stderr — so a
        // refusal, a loader report, or a panic fails with the args named.
        // Every row above is one the loader accepts, so a report on stderr
        // here would mean the arm fed the loader a shape it did not.
        assert_eq!(
            common::run_success(&[flag], &path),
            expected,
            "{flag} prints its own saved map"
        );
    }
}

#[test]
fn the_list_remotes_and_resume_positions_printers_with_no_settings_file_print_nothing_and_exit_0() {
    // The no-file case: the settings override points at a path that was never
    // created, so the read-only load hands the arm `None` and each renderer's
    // documented empty case — the empty `String` — is what prints. The arm
    // still exits 0 and stays silent on stderr: a missing file is the print
    // family's empty case, not a refusal, and not a loader report. This pins
    // the `None` wiring the saved-content case cannot see — an arm that
    // refused on a missing file, or rendered some default text, would fail
    // here while passing the saved-content case.
    let dir = common::scratch_dir("saved-maps-missing");
    let path = dir.join("settings.ini");
    for flag in ["--print-list-remotes", "--print-resume-positions"] {
        assert_eq!(
            common::run_success(&[flag], &path),
            "",
            "{flag} prints its empty case on a missing file"
        );
    }
}
