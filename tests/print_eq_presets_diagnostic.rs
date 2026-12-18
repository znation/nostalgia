//! The `--print-eq-presets` arm's stream and exit-code contract, end to end
//! through the real binary: the `PrintEqPresets` arm of `src/cli/dispatch.rs`
//! loads the settings file `NOSTALGIA_SETTINGS_PATH` points at through
//! `FileStore::load_from_environment()`, takes the saved customs' names, and
//! prints `equalizer::preset_names`' list — the built-ins in `PRESETS` order,
//! then the customs in stored order — one per line, exit 0, nothing added to
//! stderr. The ordering rule itself is pinned in-process by
//! `preset_names_lists_built_ins_then_customs_in_order` in `src/equalizer.rs`,
//! and the flag's parse by `print_eq_presets_flag_prints_the_preset_names` in
//! `src/cli/tests.rs`; only a child process of the binary can pin that the
//! arm's load reaches those customs, that they are appended after the
//! built-ins in the file's own order and spelling, and that a missing file —
//! the load answering `None` — prints the built-ins alone instead of
//! refusing or panicking.

mod common;

/// The 19 built-in preset names in `PRESETS` table order, one per line —
/// the vocabulary `docs/invariants.md`'s command-line section promises the
/// flag prints first (`src/equalizer.rs`'s `PRESETS`, read from the source
/// table, the contract the flag exposes). A rename, a reorder, or an added
/// or dropped built-in fails both tests here.
const BUILT_INS: &str = "Flat\nClassical\nClub\nDance\nFull Bass\nFull Bass & Treble\n\
Full Treble\nHeadphones\nLarge Hall\nLive\nParty\nPop\nReggae\nRock\nSka\nSoft\n\
Soft Rock\nTechno\nVocal\n";

/// Two saved customs, the shape the settings writer stores
/// (`eq_custom_preset=<name>:<preamp>,<ten gains>`), in the order a file
/// lists them. `parse_eq_custom_preset` pushes each parsed line in file
/// order, so the flag must print `Warm` then `Chill` after the built-ins.
const SAVED_CUSTOMS: &str = "eq_custom_preset=Warm:2,1,0,-1,0,2,3,0,-2,-3,0\n\
eq_custom_preset=Chill:-3,0,0,0,0,0,0,0,0,0,0\n";

/// The saved customs print after the built-ins, in stored order and stored
/// spelling, one per line, and the flag exits 0 with silent stderr: the
/// arm's read-only load reaches the customs and appends them. An arm that
/// passed no settings (or an empty `customs`) prints the built-ins alone and
/// fails the stdout assert; one that printed the customs first, or in
/// another order or spelling, fails the same assert; one that wrote to
/// stderr or exited nonzero fails the other two.
#[test]
fn print_eq_presets_prints_the_built_ins_then_the_saved_customs_in_stored_order() {
    let dir = common::scratch_dir("eq-presets");
    let path = dir.join("settings.ini");
    std::fs::write(&path, SAVED_CUSTOMS).expect("the scratch settings file writes");
    let stdout = common::run_success(&["--print-eq-presets"], &path);
    assert_eq!(
        stdout,
        format!("{BUILT_INS}Warm\nChill\n"),
        "the built-ins then the saved customs in stored order: {stdout:?}"
    );
}

/// With no settings file the load answers `None`, the arm's
/// `unwrap_or_default` leaves the customs empty, and the built-ins alone
/// print — the normal first run, which records nothing and adds nothing to
/// stderr. An arm that refused, panicked on the `None`, or let the loader's
/// first-run silence become a report fails the exit code, the stdout, or the
/// stderr assert. The never-created file sits inside a per-test owner-only
/// scratch directory: the loader's directory-safety guard refuses a settings
/// path whose directory another account can write — even one that does not
/// exist — so a bare temp-root path would report on stderr wherever the temp
/// root is group- or world-writable (the CI runner's `/tmp`), failing the
/// silent-stderr assert.
#[test]
fn print_eq_presets_without_a_settings_file_prints_the_built_ins_alone() {
    let dir = common::scratch_dir("eq-presets-no-load");
    let path = dir.join("settings.ini");
    let stdout = common::run_success(&["--print-eq-presets"], &path);
    assert_eq!(
        stdout, BUILT_INS,
        "the built-ins alone without settings: {stdout:?}"
    );
}
