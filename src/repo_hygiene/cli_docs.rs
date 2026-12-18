//! Guards that keep the CLI flags in step across `--help`, README.md, and `docs/usage.md`.

use std::path::Path;

/// Lines of `readme` that claim the program takes no command-line flags.
/// The line is lowercased with hyphens turned into spaces first, so a
/// "no-command-line-argument" spelling is caught as well as "no flags yet".
fn stale_cli_doc_claims(readme: &str) -> Vec<&str> {
    const STALE: [&str; 9] = [
        "no flag",
        "no cli flag",
        "no command line flag",
        "no cli option",
        "no command line option",
        "no cli argument",
        "no command line argument",
        "takes no argument",
        "accepts no argument",
    ];
    readme
        .lines()
        .filter(|line| {
            let lower = line.to_lowercase().replace('-', " ");
            STALE.iter().any(|phrase| lower.contains(phrase))
        })
        .collect()
}

/// The stale-claim scan catches every common wording that denies the flags,
/// including the "no flags yet" sentence this guard exists for, and leaves
/// accurate CLI prose alone.
#[test]
fn the_stale_cli_claim_scan_catches_a_no_flags_sentence() {
    for line in [
        "There are no CLI flags yet.",
        "There are no flags yet.",
        "The program takes no command-line arguments.",
    ] {
        assert_eq!(
            stale_cli_doc_claims(line),
            vec![line],
            "the scan must flag a stale claim: {line:?}"
        );
    }
    assert!(
        stale_cli_doc_claims(
            "`nostalgia --version` prints the version; any other argument exits with status 2."
        )
        .is_empty(),
        "the scan must leave accurate CLI prose alone"
    );
}

/// README.md's usage prose must not contradict the flags `src/cli/parse.rs` implements:
/// it may not claim the program takes no CLI flags, and it must name every flag
/// the `--help` text lists, which `cli::inventory` ties to the parser's own match
/// arms. A stale "no flags yet" sentence costs a first-time user the flags that
/// exist, since the README is the only thing they read.
#[test]
fn the_readme_documents_the_cli_flags() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).expect("README.md is readable");
    let stale = stale_cli_doc_claims(&readme);
    assert!(
        stale.is_empty(),
        "README.md claims the program takes no CLI flags while src/cli/parse.rs accepts them: {stale:?}"
    );
    // The required list is derived rather than hand-copied: HELP_TEXT is
    // the user-facing list, and `inventory::accepted` reads the parser's
    // own match arms, so a flag documented in --help cannot escape this
    // README check. A flag accepted only by the parser is caught first by
    // `the_help_text_documents_the_cli_flags`, which keeps HELP_TEXT
    // complete for this and the usage-reference check below.
    let help_flags = crate::cli::inventory::flags_in(crate::cli::HELP_TEXT);
    let readme_flags = crate::cli::inventory::flags_in(&readme);
    let undocumented: Vec<String> = help_flags.difference(&readme_flags).cloned().collect();
    assert!(
        undocumented.is_empty(),
        "README.md does not document the flags the --help text lists: {undocumented:?}"
    );
}

/// The `--help` text must list every flag the parser accepts. `HELP_TEXT` is
/// the user-facing list the README and usage-reference checks are keyed to,
/// so a flag accepted only by `src/cli/parse.rs` would otherwise ship with
/// no documentation at all: the README is what a first-time user reads, and
/// the usage reference is the full one, but neither is compared with the
/// parser directly.
#[test]
fn the_help_text_documents_the_cli_flags() {
    let accepted = crate::cli::inventory::accepted();
    let help_flags = crate::cli::inventory::flags_in(crate::cli::HELP_TEXT);
    let undocumented = undocumented_flags(&accepted, &help_flags);
    assert!(
        undocumented.is_empty(),
        "the --help text does not list the flags src/cli/parse.rs accepts: {undocumented:?}"
    );
}

/// The comparison behind the `--help` guard flags a flag only the parser
/// accepts, and leaves a fully documented set alone, independently of the
/// real parser and help text — so a comparison that stopped subtracting (or
/// one that reported every shared flag) fails here with known inputs.
#[test]
fn the_undocumented_flag_scan_names_a_flag_only_the_parser_accepts() {
    let accepted = flag_set(["--play", "--quiet"]);
    let help = flag_set(["--play"]);
    assert_eq!(
        undocumented_flags(&accepted, &help),
        vec!["--quiet".to_string()]
    );
    assert!(undocumented_flags(&help, &accepted).is_empty());
    assert!(undocumented_flags(&help, &help).is_empty());
}

/// The entries of `required` absent from `documented`, sorted.
fn undocumented_flags(
    required: &std::collections::BTreeSet<String>,
    documented: &std::collections::BTreeSet<String>,
) -> Vec<String> {
    required.difference(documented).cloned().collect()
}

/// A flag set from string literals, for the comparison fixtures above.
fn flag_set<const N: usize>(flags: [&str; N]) -> std::collections::BTreeSet<String> {
    flags.into_iter().map(str::to_string).collect()
}

/// `docs/usage.md` must name every flag the `--help` text lists, and must
/// not name a flag the parser rejects. It is the full usage reference a
/// user reads for the controls, so a flag documented only in `--help`
/// leaves that reference stale, while prose naming a removed flag sends a
/// user to a status-2 usage error. Both sides are derived from the source:
/// [`crate::cli::HELP_TEXT`] is the user-facing list and
/// [`crate::cli::inventory::accepted`] reads the parser's own match arms.
#[test]
fn the_usage_reference_documents_the_cli_flags() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let usage =
        std::fs::read_to_string(root.join("docs/usage.md")).expect("docs/usage.md is readable");
    let help_flags = crate::cli::inventory::flags_in(crate::cli::HELP_TEXT);
    let usage_flags = crate::cli::inventory::flags_in(&usage);
    let undocumented: Vec<String> = help_flags.difference(&usage_flags).cloned().collect();
    assert!(
        undocumented.is_empty(),
        "docs/usage.md does not document the flags the --help text lists: {undocumented:?}"
    );
    let accepted = crate::cli::inventory::accepted();
    let stale: Vec<String> = usage_flags.difference(&accepted).cloned().collect();
    assert!(
        stale.is_empty(),
        "docs/usage.md names flags src/cli/parse.rs does not accept: {stale:?}"
    );
}

/// README.md's `## Usage` must stay a brief summary that points at
/// `docs/usage.md`, not a second copy of the control reference. The drift this
/// pins: README's Usage grew into a near-duplicate of `docs/usage.md` and
/// contradicted the running app — it called the LCD strip's `O`, `I`, and `D`
/// letters decorative after `src/ui/views/now_playing/indicator.rs` had wired
/// `O` to the options menu and `I` to the File info panel — so a user who reads
/// only the README is told live controls are decoration. Per-control prose
/// belongs in `docs/usage.md`, where the roles that change a control update it.
#[test]
fn the_readme_stays_a_summary_of_the_usage_reference() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).expect("README.md is readable");
    assert!(
        readme.contains("docs/usage.md"),
        "README.md must point at docs/usage.md, the full usage reference"
    );
    let found = control_reference_prose(&readme);
    assert!(
        found.is_empty(),
        "README.md carries per-control reference prose that drifts from the app; \
         it belongs in docs/usage.md: {found:?}"
    );
}

/// Markers that only appear in per-control usage prose — the letters' meaning,
/// the window-title state suffixes, the equalizer `AUTO` button, always-on-top.
/// None belongs in README.md's summary; all of them are documented in
/// `docs/usage.md`. A CLI flag that contains a marker (`--always-on-top`,
/// `--print-always-on-top`) is a flag name, not a control reference, so an
/// occurrence inside a `--flag` token is ignored.
fn control_reference_prose(text: &str) -> Vec<&'static str> {
    const MARKERS: [&str; 6] = [
        "decorative",
        "O A I D V",
        "[Paused]",
        "[Stopped]",
        "always-on-top",
        "AUTO",
    ];
    MARKERS
        .iter()
        .copied()
        .filter(|marker| {
            text.match_indices(marker)
                .any(|(index, _)| !inside_flag_name(&text[..index]))
        })
        .collect()
}

/// Whether `before` — the text preceding a marker occurrence — ends inside a
/// `--flag` token: the maximal backward run of flag-name characters
/// (`[a-z0-9-]`) starts with `--`, so the occurrence is part of a flag name
/// (`--always-on-top`, `--print-always-on-top`) rather than prose about the
/// control. A bare `--` run stops at a non-flag character before it, so
/// prose like "whose `A` toggles always-on-top" still flags.
fn inside_flag_name(before: &str) -> bool {
    let run_len = before
        .bytes()
        .rev()
        .take_while(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-')
        .count();
    before[before.len() - run_len..].starts_with("--")
}

/// A CLI flag whose name contains a marker is not per-control prose: the
/// README must name `--always-on-top` and `--print-always-on-top` among the
/// flags it documents.
#[test]
fn the_usage_prose_scan_ignores_a_cli_flag_name() {
    assert!(control_reference_prose("`--always-on-top` sends the command").is_empty());
    assert!(
        control_reference_prose("`nostalgia --print-always-on-top` prints the saved toggle")
            .is_empty()
    );
    assert_eq!(
        control_reference_prose("whose `A` toggles always-on-top"),
        vec!["always-on-top"]
    );
}

/// The scan catches the prose it exists to catch. The first three lines are
/// README.md's own wording (re-wrapped) from before `6ab8f88c6` trimmed it; the
/// rest stands for the same family of per-control prose the entry reports
/// drifted elsewhere in that README (the `[Paused]` / `[Stopped]` title
/// suffixes, the equalizer `AUTO` button).
#[test]
fn the_usage_prose_scan_flags_a_control_reference_in_the_readme() {
    let trimmed = concat!(
        "small `O A I D V` strip down the LCD's left edge, whose `A` toggles\n",
        "always-on-top and whose `V` hides and restores the visualizer while\n",
        "`O`, `I`, and `D` stay decorative;\n",
        "the title reads `nostalgia [Paused]` when playback is paused\n",
        "and `nostalgia [Stopped]` when it stops,\n",
        "and the equalizer panel has an AUTO button.\n",
    );
    let found = control_reference_prose(trimmed);
    assert_eq!(
        found,
        vec![
            "decorative",
            "O A I D V",
            "[Paused]",
            "[Stopped]",
            "always-on-top",
            "AUTO"
        ],
        "expected the scan to flag every marker in that prose"
    );
}
