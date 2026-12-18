//! The accepted `--flag` spellings, read from the parser's own match arms
//! and the help text, so the help-text and README guards cannot drift
//! behind `parse`, and the near-miss suggestion for an unrecognized flag.

use std::collections::BTreeSet;

/// Every `--flag` in `text`, once each and sorted.
///
/// A flag is two hyphens followed by one or more ASCII lowercase letters,
/// digits, or hyphens; the scan stops at the first other character, so
/// `--volume <0-100>` yields `--volume`. A lone `--` and a short `-h` are
/// not flags.
pub(crate) fn flags_in(text: &str) -> BTreeSet<String> {
    let bytes = text.as_bytes();
    let mut flags = BTreeSet::new();
    let mut index = 0;
    while index + 2 <= bytes.len() {
        if &bytes[index..index + 2] == b"--" {
            let mut end = index + 2;
            while end < bytes.len()
                && (bytes[end].is_ascii_lowercase()
                    || bytes[end].is_ascii_digit()
                    || bytes[end] == b'-')
            {
                end += 1;
            }
            if end > index + 2 {
                flags.insert(text[index..end].to_string());
            }
            index = end.max(index + 2);
        } else {
            index += 1;
        }
    }
    flags
}

/// The flags [`super::parse()`] accepts, read from its match arms' source.
///
/// Only the function body is scanned, from its signature to the next
/// top-level item, so the doc comment above it, the help text, and the
/// error-message strings that also mention a flag do not count.
pub(crate) fn parser_flags(source: &str) -> BTreeSet<String> {
    let Some(start) = source.find("pub fn parse(") else {
        return BTreeSet::new();
    };
    let body = &source[start..];
    let end = body.find("\nfn extra_or(").unwrap_or(body.len());
    flags_in(&body[..end])
}

/// The flags [`super::parse()`] accepts, read from the parser's source.
pub(crate) fn accepted() -> BTreeSet<String> {
    parser_flags(include_str!("parse.rs"))
}

/// The most edits a mistyped long flag may differ from an accepted one and
/// still be named as the likely intended flag. Two covers a swapped pair
/// (`--hlep` for `--help`) and a dropped, added, or substituted character,
/// while keeping a different flag of similar length out of the message.
const MAX_SUGGESTION_DISTANCE: usize = 2;

/// The accepted long flag to suggest for `query`, or `None` when `query` is
/// not spelled like a long flag or no accepted flag is a near miss.
///
/// Only an argument beginning with `--` is considered: a track path or other
/// positional is not a mistyped flag, and suggesting one would send the
/// reader to the wrong word. Candidates come from [`accepted`], so a flag
/// added to or removed from the parser is suggested (or no longer suggested)
/// without a second list to update.
pub(crate) fn suggested_flag(query: &str) -> Option<String> {
    if !query.starts_with("--") {
        return None;
    }
    closest(query, accepted().iter().map(String::as_str)).map(str::to_string)
}

/// The candidate closest to `query`, when one is within
/// [`MAX_SUGGESTION_DISTANCE`] edits; ties keep the first candidate in the
/// iterator's order.
///
/// Both the flag suggestion and a refused flag value's suggestion read this
/// helper, so the edit budget is the same for a mistyped flag and a mistyped
/// `--view`, `--sort`, or `--visualizer` word.
pub(crate) fn closest<'a>(
    query: &str,
    candidates: impl IntoIterator<Item = &'a str>,
) -> Option<&'a str> {
    let mut best: Option<(&str, usize)> = None;
    for candidate in candidates {
        let distance = edit_distance(query, candidate);
        if distance <= MAX_SUGGESTION_DISTANCE
            && best.is_none_or(|(_, best_distance)| distance < best_distance)
        {
            best = Some((candidate, distance));
        }
    }
    best.map(|(candidate, _)| candidate)
}

/// The Levenshtein distance between `a` and `b`, counted in characters.
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0; b.len() + 1];
    for (row, &a_char) in a.iter().enumerate() {
        current[0] = row + 1;
        for (column, &b_char) in b.iter().enumerate() {
            let substitution = previous[column] + usize::from(a_char != b_char);
            let insertion = current[column] + 1;
            let deletion = previous[column + 1] + 1;
            current[column + 1] = substitution.min(insertion).min(deletion);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}

/// Every wire command name in `text`, read from the three shapes that spell
/// one: a match arm's leading `"name" =>` literal, a `REMAINDER_COMMANDS`
/// table row `("name", "noun", Command::Variant)`, and a
/// `remainder_argument(trimmed, "name", …)` literal, including calls that
/// `rustfmt` wraps across several lines. `ipc::protocol::parse_line` reads its
/// whole-remainder commands from the table; the call shape remains supported
/// for sources and tests that spell a command that way. A wrapped call is
/// scanned through its closing parenthesis rather than one line at a time.
///
/// The doc comment above the function and its error strings are prose, so
/// they contribute no matches; a remainder call's argument noun (such as
/// `"query"`) and a table row's noun are not commands, so only the first
/// literal is read.
#[cfg(test)]
pub(crate) fn wire_commands_in(text: &str) -> BTreeSet<String> {
    let mut commands = BTreeSet::new();
    let marker = "remainder_argument(";
    let mut rest = text;
    while let Some(start) = rest.find(marker) {
        rest = &rest[start + marker.len()..];
        let Some(trimmed) = rest.find("trimmed,") else {
            continue;
        };
        let call = &rest[trimmed + "trimmed,".len()..];
        let call = &call[..call.find(')').unwrap_or(call.len())];
        if let Some(name) = first_quoted(call) {
            commands.insert(name);
        }
    }
    for line in text.lines() {
        let line = line.trim_start();
        if let Some(rest) = line.strip_prefix('"') {
            if let Some((name, _)) = rest
                .split_once('"')
                .filter(|(_, tail)| tail.trim_start().starts_with("=>"))
            {
                commands.insert(name.to_string());
            }
        } else if let Some(rest) = line.strip_prefix("(\"")
            && line.contains("Command::")
            && let Some((name, _)) = rest.split_once('"')
        {
            commands.insert(name.to_string());
        }
    }
    commands
}

/// The first double-quoted string in `text`, or `None` when it has none.
#[cfg(test)]
fn first_quoted(text: &str) -> Option<String> {
    let start = text.find('"')? + 1;
    let rest = &text[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// The wire commands `ipc::protocol::parse_line` accepts, read from
/// `src/ipc/protocol/parse.rs`'s match arms and remainder-command table.
#[cfg(test)]
pub(crate) fn wire_accepted() -> BTreeSet<String> {
    wire_commands_in(include_str!("../ipc/protocol/parse.rs"))
}

#[test]
fn edit_distance_counts_insertions_deletions_and_substitutions() {
    assert_eq!(edit_distance("", ""), 0);
    assert_eq!(edit_distance("", "abc"), 3);
    assert_eq!(edit_distance("abc", ""), 3);
    assert_eq!(edit_distance("kitten", "sitting"), 3);
    assert_eq!(edit_distance("--help", "--hlep"), 2);
}

#[test]
fn closest_suggests_only_a_near_miss() {
    let candidates = ["--play", "--pause", "--volume", "--version"];
    assert_eq!(closest("--volum", candidates), Some("--volume"));
    assert_eq!(closest("--play", candidates), Some("--play"));
    assert_eq!(closest("--zzzzzzzzzz", candidates), None);
}

#[test]
fn closest_keeps_the_two_edit_budget_at_its_boundary() {
    // The budget's doc names two edits as the most a mistyped word may
    // differ: "--volu" is two insertions from "--volume" and must still be
    // suggested, while "--vol" is three and must not — the "keeping a
    // different flag of similar length out of the message" half of the
    // rule. A budget raised past two, or a comparison loosened at the
    // boundary, fails one of the two assertions.
    let candidates = ["--volume"];
    assert_eq!(closest("--volu", candidates), Some("--volume"));
    assert_eq!(closest("--vol", candidates), None);
}

#[test]
fn suggested_flag_names_a_near_miss_and_ignores_a_positional() {
    assert_eq!(suggested_flag("--volum"), Some("--volume".to_string()));
    assert_eq!(suggested_flag("--hlep"), Some("--help".to_string()));
    assert_eq!(suggested_flag("song.mp3"), None);
    assert_eq!(suggested_flag("--zzzzzzzzzz"), None);
}

#[test]
fn flags_in_reads_long_flags_once_each_and_skips_short_spellings() {
    let text = "  --play, --pause\n  -h, -V\n  --volume <0-100>\n  --play\n";
    assert_eq!(
        flags_in(text).into_iter().collect::<Vec<_>>(),
        vec!["--pause", "--play", "--volume"]
    );
}

#[test]
fn parser_flags_reads_the_parse_arms_and_skips_prose_and_errors() {
    let source = concat!(
        "/// `--doc-flag` is only prose.\n",
        "pub fn parse() {\n",
        "    let action = match first.as_str() {\n",
        "        \"--play\" => CliAction::Remote(Command::Play),\n",
        "        \"--search\" | \"--catalog-search\" => return search_action(&first, args),\n",
        "        _ => return CliAction::Unrecognized(first),\n",
        "    };\n",
        "}\n",
        "fn extra_or() {\n",
        "    let message = \"--error-prose takes a value\";\n",
        "}\n",
    );
    assert_eq!(
        parser_flags(source).into_iter().collect::<Vec<_>>(),
        vec!["--catalog-search", "--play", "--search"]
    );
}

#[test]
fn wire_commands_in_reads_command_literals_and_skips_prose() {
    let source = concat!(
        "/// `doc-command` is only prose.\n",
        "pub fn parse_line() {\n",
        "    if let Some(result) = remainder_argument(trimmed, \"open-list\", \"saved list name\", Command::OpenList) {\n",
        "        return result;\n",
        "    }\n",
        "    if let Some(result) = remainder_argument(\n",
        "        trimmed,\n",
        "        \"rename-list\",\n",
        "        \"saved list name\",\n",
        "        Command::RenameList,\n",
        "    ) {\n",
        "        return result;\n",
        "    }\n",
        "    let command = match name {\n",
        "        \"play\" => Command::Play,\n",
        "        \"move-row-up\" => Command::MoveRowUp,\n",
        "        other => return Err(format!(\"unknown command {other:?}\")),\n",
        "    };\n",
        "}\n",
    );
    assert_eq!(
        wire_commands_in(source).into_iter().collect::<Vec<_>>(),
        vec!["move-row-up", "open-list", "play", "rename-list"]
    );
}

#[test]
fn wire_commands_in_reads_a_remainder_command_table() {
    let source = concat!(
        "/// `doc-command` is only prose.\n",
        "const REMAINDER_COMMANDS: [RemainderCommand; 2] = [\n",
        "    (\"open-list\", \"saved list name\", Command::OpenList),\n",
        "    (\"set-note\", \"note\", Command::SetNote),\n",
        "];\n",
    );
    assert_eq!(
        wire_commands_in(source).into_iter().collect::<Vec<_>>(),
        vec!["open-list", "set-note"]
    );
}

#[test]
fn wire_commands_in_reads_a_wrapped_remainder_call_name() {
    let source = concat!(
        "pub fn parse_line() {\n",
        "    if let Some(result) = remainder_argument(\n",
        "        trimmed,\n",
        "        \"rename-list\",\n",
        "        \"saved list name\",\n",
        "        Command::RenameList,\n",
        "    ) {\n",
        "        return result;\n",
        "    }\n",
        "}\n",
    );
    assert_eq!(
        wire_commands_in(source).into_iter().collect::<Vec<_>>(),
        vec!["rename-list"]
    );
}

#[test]
fn wire_commands_in_reads_a_remainder_command_split_across_lines() {
    let source = concat!(
        "pub fn parse_line(line: &str) -> Result<Command, String> {\n",
        "    if let Some(result) = remainder_argument(\n",
        "        trimmed,\n",
        "        \"rename-list\",\n",
        "        \"saved list name\",\n",
        "        Command::RenameList,\n",
        "    ) {\n",
        "        return result;\n",
        "    }\n",
        "}\n",
    );
    assert_eq!(
        wire_commands_in(source).into_iter().collect::<Vec<_>>(),
        vec!["rename-list"]
    );
}

#[test]
fn wire_commands_in_reads_remainder_calls_wrapped_across_lines() {
    let source = concat!(
        "pub fn parse_line(line: &str) {\n",
        "    if let Some(result) = remainder_argument(\n",
        "        trimmed,\n",
        "        \"add-to-list\",\n",
        "        \"saved list name\",\n",
        "        Command::AddToList,\n",
        "    ) {\n",
        "        return result;\n",
        "    }\n",
        "    if let Some(result) = remainder_argument(trimmed,\n",
        "        \"rename-list\",\n",
        "        \"saved list name\",\n",
        "        Command::RenameList,\n",
        "    ) {\n",
        "        return result;\n",
        "    }\n",
        "}\n",
    );
    assert_eq!(
        wire_commands_in(source).into_iter().collect::<Vec<_>>(),
        vec!["add-to-list", "rename-list"]
    );
}

#[test]
fn the_parser_and_wire_protocol_name_the_same_commands() {
    let mut parser = accepted();
    for local_only in [
        "--help",
        "--version",
        "--settings-path",
        "--print-lists",
        "--print-list",
        "--print-bookmarks",
        "--print-recently-played",
        "--print-notes",
        "--print-list-remotes",
        "--print-resume-positions",
        "--print-keys",
        "--print-eq",
        "--print-eq-presets",
        "--print-preset",
        "--print-views",
        "--print-sort-fields",
        "--print-visualizers",
        "--print-title-format",
        "--print-skin",
        "--print-devices",
        "--print-fade-out",
        "--print-output-device",
        "--print-volume",
        "--print-balance",
        "--print-repeat",
        "--print-shuffle",
        "--print-always-on-top",
        "--print-manual-advance",
        "--print-autoscroll",
        "--print-time-display",
        "--print-shade",
        "--print-playlist-window",
        "--print-playlist-window-shade",
        "--print-visualization-window",
        "--print-eq-panel",
        "--print-library-panel",
        "--print-visualizer-mode",
        "--print-library-view",
        "--print-current-track",
        "--print-last-play-url",
        "--print-window-position",
        "--print-playlist-window-position",
        "--print-visualization-window-position",
        "--print-playlist-window-size",
        "--print-visualization-window-size",
        "--print-actions",
        "--print-signed-in",
    ] {
        parser.remove(local_only);
    }
    let parser: BTreeSet<String> = parser
        .into_iter()
        .map(|flag| flag.trim_start_matches("--").to_string())
        .collect();
    let wire = wire_accepted();
    assert!(
        !wire.is_empty(),
        "the wire scan found no commands in src/ipc/protocol/parse.rs"
    );
    let flags_without_wire: Vec<String> = parser.difference(&wire).cloned().collect();
    assert!(
        flags_without_wire.is_empty(),
        "src/cli/parse.rs accepts remote flags with no wire command: {flags_without_wire:?}"
    );
    let wire_without_flags: Vec<String> = wire.difference(&parser).cloned().collect();
    assert!(
        wire_without_flags.is_empty(),
        "src/ipc/protocol/parse.rs accepts commands with no CLI flag: {wire_without_flags:?}"
    );
}

#[test]
fn the_parser_and_help_text_name_the_same_flags() {
    let accepted = accepted();
    assert!(
        !accepted.is_empty(),
        "the parser scan found no flags in src/cli/parse.rs"
    );
    let help = flags_in(super::HELP_TEXT);
    let accepted_but_undocumented: Vec<String> = accepted.difference(&help).cloned().collect();
    assert!(
        accepted_but_undocumented.is_empty(),
        "src/cli/parse.rs accepts flags the --help text does not list: {accepted_but_undocumented:?}"
    );
    let documented_but_unaccepted: Vec<String> = help.difference(&accepted).cloned().collect();
    assert!(
        documented_but_unaccepted.is_empty(),
        "the --help text lists flags src/cli/parse.rs does not accept: {documented_but_unaccepted:?}"
    );
}
