//! The `--print-preset` arm's stream and exit-code contract, end to end
//! through the real binary: `src/cli/dispatch.rs`'s `PrintPreset` arm loads the
//! settings file `NOSTALGIA_SETTINGS_PATH` points at through
//! `FileStore::load_from_environment()` and hands it with the typed name to
//! `cli::print_preset_text` — the settings file is the only authority on
//! saved custom names for this local diagnostic. The outcome decision table
//! (the `eq_ignore_ascii_case` match, first match wins, the near-miss
//! suggestion) is pinned in-process by `print_preset_text_prints_the_matched_
//! preset_curve_and_refuses_other_names` in `src/cli/tests.rs`; only a child
//! process of the binary can pin that the arm's load reaches that matcher,
//! that the matched curve goes to stdout with exit 0 and silence on stderr,
//! and that an unknown name — or no settings loaded at all — refuses on
//! stderr with exit 2.

mod common;

/// The settings file the match cases load: one saved custom, the shape the
/// settings writer stores (`eq_custom_preset=<name>:<preamp>,<ten gains>`).
/// `Warm` is a custom's name, not a built-in's, so an arm that consulted the
/// built-in vocabulary instead of the saved customs prints nothing or the
/// wrong text and fails the stdout assert.
const SAVED_WARM: &str = "eq_custom_preset=Warm:2,1,0,-1,0,2,3,0,-2,-3,0\n";

/// The stdout text `--print-preset Warm` renders for the file above:
/// `preset_curve_text`'s contract — `preset <name>` in the stored spelling,
/// `preamp <g> dB`, then the ten `band <n> <g> dB` lines numbered 1–10, each
/// gain in the f32 `Display` format the settings writer's lines use. The
/// file stores preamp 2 and bands 1,0,-1,0,2,3,0,-2,-3,0, so those are the
/// numbers the lines carry.
const WARM_CURVE: &str = "preset Warm\npreamp 2 dB\nband 1 1 dB\nband 2 0 dB\n\
band 3 -1 dB\nband 4 0 dB\nband 5 2 dB\nband 6 3 dB\nband 7 0 dB\n\
band 8 -2 dB\nband 9 -3 dB\nband 10 0 dB\n";

/// `error_text` in `src/cli/errors.rs` wraps every refusal's problem line
/// with the fixed help hint, and `refuse`'s `eprintln!` closes the line, so
/// each refusal is exactly two lines on stderr.
const HELP_HINT: &str = "\nTry 'nostalgia --help' for more information.\n";

/// The saved custom prints its persisted curve on stdout and exits 0: the
/// arm's read-only load reaches the matcher, the matched curve is the file's
/// own, and the flag adds nothing to stderr. An arm that passed no settings
/// (or skipped the load) refuses with exit 2 and fails both asserts.
#[test]
fn print_preset_prints_the_saved_custom_curve_and_exits_0() {
    let dir = common::scratch_dir("preset");
    let path = dir.join("settings.ini");
    std::fs::write(&path, SAVED_WARM).expect("the scratch settings file writes");
    let (code, stdout, stderr) = common::run(&["--print-preset", "Warm"], &path);
    assert_eq!(stdout, WARM_CURVE, "the matched custom's curve: {stdout:?}");
    assert_eq!(
        stderr, "",
        "the success path is silent on stderr: {stderr:?}"
    );
    assert_eq!(code, Some(0), "the match exits 0: {stderr:?}");
}

/// The arm passes the typed name to the matcher's `eq_ignore_ascii_case`
/// rule: `warm` renders the stored spelling `Warm`. An arm that lowercased,
/// uppercased, or otherwise rewrote the name before matching, or that matched
/// case-sensitively, refuses and fails on the exit code.
#[test]
fn print_preset_matches_the_saved_name_ignoring_ascii_case() {
    let dir = common::scratch_dir("preset-case");
    let path = dir.join("settings.ini");
    std::fs::write(&path, SAVED_WARM).expect("the scratch settings file writes");
    let (code, stdout, stderr) = common::run(&["--print-preset", "warm"], &path);
    assert_eq!(
        stdout, WARM_CURVE,
        "the case-insensitive match prints the stored spelling: {stdout:?}"
    );
    assert_eq!(code, Some(0), "the match exits 0: {stderr:?}");
}

/// A name no saved custom carries refuses through the arm: the exact two
/// lines of `print_preset_unknown_name_text` on stderr — the typed value
/// `Debug`-escaped, the near miss `"Warm"` named from the loaded file's own
/// customs — nothing on stdout, exit 2. The suggestion proves the arm's load
/// reached the matcher with the file's customs as candidates; a refusal with
/// no candidates, or a candidate from another source, fails the text.
#[test]
fn print_preset_refuses_an_unknown_name_and_exits_2() {
    let dir = common::scratch_dir("preset-unknown");
    let path = dir.join("settings.ini");
    std::fs::write(&path, SAVED_WARM).expect("the scratch settings file writes");
    let (code, stdout, stderr) = common::run(&["--print-preset", "Warmm"], &path);
    assert_eq!(
        stderr,
        format!(
            "nostalgia: --print-preset takes a saved preset name, \
             not \"Warmm\"; did you mean \"Warm\"?{HELP_HINT}"
        ),
        "the refusal's exact two lines: {stderr:?}"
    );
    assert_eq!(
        stdout, "",
        "the refusal prints nothing on stdout: {stdout:?}"
    );
    assert_eq!(code, Some(2), "the refusal exits 2: {stdout:?}");
}

/// With no settings loaded the arm still refuses — the same rule with no
/// candidates, so no `did you mean` clause — because the settings file is
/// the only authority on saved custom names. The override points at a path
/// no test writes, the load answers `None`, and the refusal's exit 2 is the
/// discriminator. An arm that treated a missing file as an empty match
/// space but exited 0, or that panicked on the `None`, fails the exit code
/// or the stderr assert.
#[test]
fn print_preset_refuses_with_no_candidates_when_no_settings_load() {
    // A path nothing writes inside a private scratch directory: the loader
    // refuses a settings file whose parent directory another account can write
    // with its own stderr report, so only a private directory keeps the
    // missing file the loader's silent `None` case, the normal first run —
    // `std::env::temp_dir()` is not private on every platform the check runs
    // on, and the refusal's exact stderr would then carry that report too.
    let dir = common::scratch_dir("preset-no-load");
    let path = dir.join("absent.ini");
    let (code, stdout, stderr) = common::run(&["--print-preset", "Warm"], &path);
    assert_eq!(
        stderr,
        format!(
            "nostalgia: --print-preset takes a saved preset name, \
             not \"Warm\"{HELP_HINT}"
        ),
        "the no-candidates refusal's exact two lines: {stderr:?}"
    );
    assert_eq!(
        stdout, "",
        "the refusal prints nothing on stdout: {stdout:?}"
    );
    assert_eq!(code, Some(2), "the refusal exits 2: {stdout:?}");
}
