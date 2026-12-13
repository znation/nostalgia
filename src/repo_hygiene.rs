//! Repository-hygiene guards: no backup artifacts are committed, the `--help`
//! text, README.md and `docs/usage.md` stay in step with the CLI flags the
//! `src/cli` module accepts; README's Usage section stays a summary of
//! `docs/usage.md`, and `docs/invariants.md`
//! carries a bulleted `**Pinned by.**` list under every section, each entry
//! naming a test the file it cites defines.

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    /// Editor and tool backups (`*.bak`, `*.orig`, `*~`, reject and swap files)
    /// must not ride along in commits: they are stale duplicates of tracked text
    /// and rot.
    #[test]
    fn no_backup_artifacts_ship_in_the_repository() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut found = Vec::new();
        collect_backup_artifacts(root, &mut found);
        assert!(
            found.is_empty(),
            "stray backup artifacts in the repository: {found:?}"
        );
    }

    /// The checkout above is clean, so it exercises only the empty result. This
    /// fixture pins the walk itself: it must report every backup name, and
    /// nothing under `.git` or `target`. Both are known from the inputs, not
    /// from the walk, so a walk that stopped detecting (or recursing) fails
    /// here instead of staying green.
    #[test]
    fn collect_backup_artifacts_reports_artifacts_and_skips_git_and_target() {
        let root = scratch_dir();
        for file in [
            "clean.txt",
            "draft.md~",
            "lock.swp",
            "main.rs.orig",
            "nested/deep/keep.txt",
            "nested/plan.bak",
            "notes.bak",
            "patch.rej",
            "session.swo",
            ".git/config.bak",
            "target/debug/build.bak",
        ] {
            let path = root.join(file);
            let parent = path.parent().expect("every fixture file has a parent");
            std::fs::create_dir_all(parent).expect("fixture directories are creatable");
            std::fs::write(&path, b"fixture").expect("fixture files are writable");
        }

        let mut found = Vec::new();
        collect_backup_artifacts(&root, &mut found);
        let mut relative: Vec<String> = found
            .iter()
            .map(|path| {
                Path::new(path)
                    .strip_prefix(&root)
                    .expect("the walk reports paths under its root")
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        relative.sort_unstable();

        let expected: Vec<String> = [
            "draft.md~",
            "lock.swp",
            "main.rs.orig",
            "nested/plan.bak",
            "notes.bak",
            "patch.rej",
            "session.swo",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        assert_eq!(relative, expected);

        std::fs::remove_dir_all(&root).expect("the fixture directory is removable");
    }

    /// A per-process scratch directory under the system temp dir, never inside
    /// the checkout the other test walks.
    fn scratch_dir() -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("nostalgia-repo-hygiene-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("the scratch directory is creatable");
        root
    }

    /// Depth-first walk collecting backup filenames, skipping `.git` and `target`.
    fn collect_backup_artifacts(dir: &Path, found: &mut Vec<String>) {
        let mut entries: Vec<_> = match std::fs::read_dir(dir) {
            Ok(entries) => entries.flatten().collect(),
            Err(_) => return,
        };
        entries.sort_unstable_by_key(|e| e.file_name());
        for entry in entries {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let path = entry.path();
            if path.is_dir() && (name == ".git" || name == "target") {
                continue;
            }
            if is_backup_artifact(&name) {
                found.push(path.to_string_lossy().into_owned());
            }
            if path.is_dir() {
                collect_backup_artifacts(&path, found);
            }
        }
    }

    fn is_backup_artifact(name: &str) -> bool {
        name.ends_with(".bak")
            || name.ends_with(".orig")
            || name.ends_with(".rej")
            || name.ends_with(".swp")
            || name.ends_with(".swo")
            || name.ends_with('~')
    }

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
        let readme =
            std::fs::read_to_string(root.join("README.md")).expect("README.md is readable");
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
        let readme =
            std::fs::read_to_string(root.join("README.md")).expect("README.md is readable");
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
    /// `docs/usage.md`. A CLI flag that contains a marker (`--always-on-top`) is a
    /// flag name, not a control reference, so an occurrence right after `--` is
    /// ignored.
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
                    .any(|(index, _)| !text[..index].ends_with("--"))
            })
            .collect()
    }

    /// A CLI flag whose name contains a marker is not per-control prose: the
    /// README must name `--always-on-top` among the flags it documents.
    #[test]
    fn the_usage_prose_scan_ignores_a_cli_flag_name() {
        assert!(control_reference_prose("`--always-on-top` sends the command").is_empty());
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

    /// Every `**Pinned by.**` entry in `docs/invariants.md` must name a test the
    /// file it cites defines: one bullet per test, reading ``- `name` (in `path`)``.
    /// A renamed, moved, or deleted pinned test then breaks the check until the
    /// invariant file is updated in the same commit, instead of leaving a section
    /// asserting a pin that no longer exists.
    #[test]
    fn every_pinned_by_entry_names_a_test_its_file_defines() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let doc = std::fs::read_to_string(root.join("docs/invariants.md"))
            .expect("read docs/invariants.md");
        let violations = pinned_by_violations(root, &doc);
        assert!(
            violations.is_empty(),
            "stale Pinned-by pins in docs/invariants.md:\n{}",
            violations.join("\n")
        );
    }

    /// Every `## ` section in `docs/invariants.md` must carry a `**Pinned by.**`
    /// list. A section that names its pins in prose instead — however accurate —
    /// is invisible to the scan above, so its tests can be renamed or deleted
    /// without breaking the build. A section without a list is a hole in the
    /// convention, not a free pass.
    #[test]
    fn every_invariant_section_has_a_pinned_by_list() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let doc = std::fs::read_to_string(root.join("docs/invariants.md"))
            .expect("read docs/invariants.md");
        let missing = sections_without_pinned_by_list(&doc);
        assert!(
            missing.is_empty(),
            "sections in docs/invariants.md with no `**Pinned by.**` list:\n{}",
            missing.join("\n")
        );
    }

    /// The section scan flags a section whose pins are prose, including a
    /// `**Pinned by.**` marker with no bullets, and accepts one that carries
    /// the list.
    #[test]
    fn the_section_scan_flags_a_section_with_no_pinned_by_list() {
        let doc = concat!(
            "# Invariants\n\n",
            "Prose before the first section is not a section.\n\n",
            "## Prose pins\n\n",
            "**Pinned by:** `some_test` and `another_test`.\n\n",
            "## Marker with prose pins\n\n",
            "**Pinned by.** `some_test` and `another_test`.\n\n",
            "## Listed pins\n\n",
            "**Pinned by.**\n\n",
            "- `stale_flat_list_replies_superseded_before_update_are_not_stored` (in `src/ui/tests/stale_replies_tests.rs`)\n",
        );
        assert_eq!(
            sections_without_pinned_by_list(doc),
            vec![
                "## Prose pins".to_string(),
                "## Marker with prose pins".to_string()
            ],
            "expected only the prose-pinned and marker-only sections to be flagged"
        );
    }

    /// The `## ` headings of `docs/invariants.md` whose `**Pinned by.**` marker
    /// does not lead a bulleted list, each reported with its heading.
    fn sections_without_pinned_by_list(doc: &str) -> Vec<String> {
        let mut missing = Vec::new();
        let mut heading: Option<String> = None;
        let mut marker = false;
        let mut listed = false;
        for line in doc.lines() {
            if let Some(title) = line.strip_prefix("## ") {
                if !listed && let Some(done) = heading.take() {
                    missing.push(done);
                }
                heading = Some(format!("## {title}"));
                marker = false;
                listed = false;
                continue;
            }
            if line.starts_with("**Pinned by.**") {
                marker = true;
                continue;
            }
            if line.starts_with("**") {
                marker = false;
                continue;
            }
            if marker && line.starts_with("- ") {
                listed = true;
                marker = false;
            }
        }
        if !listed && let Some(done) = heading.take() {
            missing.push(done);
        }
        missing
    }

    /// The scan fails on a pinned name no cited file defines.
    #[test]
    fn the_pinned_by_scan_fails_on_a_name_no_file_defines() {
        let doc = concat!(
            "**Pinned by.**\n",
            "\n",
            "- `no_such_test_exists_anywhere` (in `src/ui/tests/loading_tests.rs`)\n",
            "\n",
            "## Next section\n",
        );
        let violations = pinned_by_violations(Path::new(env!("CARGO_MANIFEST_DIR")), doc);
        assert!(
            violations
                .iter()
                .any(|v| v.contains("no_such_test_exists_anywhere")),
            "expected the undefined name to be flagged, got: {violations:?}"
        );
    }

    /// A production function is not a test, so the scan flags a pin that
    /// names one (`message_for` is real but not a test).
    #[test]
    fn the_pinned_by_scan_fails_on_a_function_that_is_not_a_test() {
        let doc = concat!(
            "**Pinned by.**\n",
            "\n",
            "- `message_for` (in `src/ui/shortcuts.rs`)\n",
            "\n",
            "## Next section\n",
        );
        let violations = pinned_by_violations(Path::new(env!("CARGO_MANIFEST_DIR")), doc);
        assert!(
            violations
                .iter()
                .any(|v| v.contains("does not define test")),
            "expected the non-test function to be flagged, got: {violations:?}"
        );
    }

    /// The scan fails on an explicit path pointing at a file that does not
    /// define the name it carries (`src/ui/bevel.rs` is real but does not
    /// define the cited test).
    #[test]
    fn the_pinned_by_scan_fails_on_a_path_that_does_not_define_the_name() {
        let doc = concat!(
            "**Pinned by.**\n",
            "\n",
            "- `stale_flat_list_replies_superseded_before_update_are_not_stored` (in `src/ui/bevel.rs`)\n",
            "\n",
            "## Next section\n",
        );
        let violations = pinned_by_violations(Path::new(env!("CARGO_MANIFEST_DIR")), doc);
        assert!(
            violations.iter().any(|v| v.contains("does not define")),
            "expected the wrong path to be flagged, got: {violations:?}"
        );
    }

    /// A resolvable entry passes; the scan reads repository text only.
    #[test]
    fn the_pinned_by_scan_accepts_a_resolvable_entry() {
        let doc = concat!(
            "**Pinned by.**\n",
            "\n",
            "- `stale_flat_list_replies_superseded_before_update_are_not_stored` (in `src/ui/tests/stale_replies_tests.rs`)\n",
            "\n",
            "## Next section\n",
        );
        let violations = pinned_by_violations(Path::new(env!("CARGO_MANIFEST_DIR")), doc);
        assert!(
            violations.is_empty(),
            "expected no violations, got: {violations:?}"
        );
    }

    /// A list entry with trailing text is malformed even when its name and path look valid.
    #[test]
    fn the_pinned_by_scan_rejects_trailing_text_in_an_entry() {
        let doc = concat!(
            "**Pinned by.**\n",
            "\n",
            "- `stale_flat_list_replies_superseded_before_update_are_not_stored` (in `src/ui/tests/stale_replies_tests.rs`) trailing\n",
            "\n",
            "## Next section\n",
        );
        let violations = pinned_by_violations(Path::new(env!("CARGO_MANIFEST_DIR")), doc);
        assert!(
            violations.iter().any(|v| v.contains("entry does not read")),
            "expected the malformed entry to be flagged, got: {violations:?}"
        );
    }

    /// Walk the `**Pinned by.**` lists of `doc` and report every entry that does
    /// not resolve against the repository rooted at `root`: a list line not
    /// shaped ``- `name` (in `path`)``, a name its cited file does not define, or
    /// a path that cannot be read. The scan reads repository text only; it never
    /// runs the suite.
    fn pinned_by_violations(root: &Path, doc: &str) -> Vec<String> {
        let mut violations = Vec::new();
        let mut in_list = false;
        for (index, line) in doc.lines().enumerate() {
            let line_no = index + 1;
            if line.starts_with("**Pinned by.**") {
                in_list = true;
                continue;
            }
            if line.starts_with("## ") || line.starts_with("**") {
                in_list = false;
                continue;
            }
            if !in_list || line.trim().is_empty() {
                continue;
            }
            let parsed = line.strip_prefix("- ").and_then(parse_pinned_entry);
            let Some((name, path)) = parsed else {
                violations.push(format!(
                    "line {line_no}: entry does not read `- `name` (in `path`)`: {line}"
                ));
                continue;
            };
            if let Some(violation) = stale_pin_violation(root, line_no, &name, &path) {
                violations.push(violation);
            }
        }
        violations
    }

    /// Reports why a `**Pinned by.**` entry naming `name` in `path` does not
    /// resolve against the repository rooted at `root`, or `None` when it
    /// does: the cited path is unreadable, or the file it names never defines
    /// `name` as a test.
    fn stale_pin_violation(root: &Path, line_no: usize, name: &str, path: &str) -> Option<String> {
        let Ok(source) = std::fs::read_to_string(root.join(path)) else {
            return Some(format!(
                "line {line_no}: `{path}` is not a readable repository file"
            ));
        };
        if defines_test(&source, name) {
            return None;
        }
        Some(format!(
            "line {line_no}: `{path}` does not define test `{name}`"
        ))
    }

    /// Whether `source` defines a test function named `name`: a `fn name(`
    /// whose attribute block carries `#[test]` or `#[tokio::test…]`. Checking
    /// only for the function would let a pin name production code that is not
    /// a test at all.
    fn defines_test(source: &str, name: &str) -> bool {
        let lines: Vec<&str> = source.lines().collect();
        let needle = format!("fn {name}(");
        lines.iter().enumerate().any(|(index, line)| {
            line.contains(needle.as_str()) && has_test_attribute(&lines, index)
        })
    }

    /// Walk back over the attributes and doc comments above `index`, reporting
    /// whether any attribute marks the function as a test.
    fn has_test_attribute(lines: &[&str], index: usize) -> bool {
        let mut cursor = index;
        while let Some(previous) = cursor.checked_sub(1).map(|i| lines[i].trim()) {
            if previous.is_empty() || previous.starts_with("//") {
                cursor -= 1;
                continue;
            }
            if !previous.starts_with("#[") && !previous.starts_with("#![") {
                return false;
            }
            if previous == "#[test]" || previous.starts_with("#[tokio::test") {
                return true;
            }
            cursor -= 1;
        }
        false
    }

    /// Split `` `name` (in `path`) `` into its name and path, rejecting anything
    /// else so a malformed entry cannot slip through unparseable.
    fn parse_pinned_entry(entry: &str) -> Option<(String, String)> {
        let rest = entry.strip_prefix('`')?;
        let close = rest.find('`')?;
        let name = &rest[..close];
        let well_formed_name = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !well_formed_name {
            return None;
        }
        let rest = rest[close + 1..].strip_prefix(" (in `")?;
        let close = rest.find('`')?;
        let path = &rest[..close];
        if rest.get(close + 1..) != Some(")") {
            return None;
        }
        Some((name.to_string(), path.to_string()))
    }
}
