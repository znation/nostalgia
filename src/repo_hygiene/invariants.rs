//! Guards that keep every `docs/invariants.md` pin resolvable to a test its file defines.

use std::path::Path;

/// Every `**Pinned by.**` entry in `docs/invariants.md` must name a test the
/// file it cites defines: one bullet per test, reading ``- `name` (in `path`)``.
/// A renamed, moved, or deleted pinned test then breaks the check until the
/// invariant file is updated in the same commit, instead of leaving a section
/// asserting a pin that no longer exists.
#[test]
fn every_pinned_by_entry_names_a_test_its_file_defines() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let doc =
        std::fs::read_to_string(root.join("docs/invariants.md")).expect("read docs/invariants.md");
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
    let doc =
        std::fs::read_to_string(root.join("docs/invariants.md")).expect("read docs/invariants.md");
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
    lines
        .iter()
        .enumerate()
        .any(|(index, line)| line.contains(needle.as_str()) && has_test_attribute(&lines, index))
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
