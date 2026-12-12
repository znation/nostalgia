use super::super::Settings;
use super::state_with_every_field_set;

// A line the parse cannot use is reported, not silently dropped: a hand-edited
// or damaged file must say which lines were ignored and why, line by line,
// while the usable lines around them still load.
#[test]
fn from_text_reports_each_unusable_line_and_still_loads_the_others() {
    let text = "volume=0.25\n\
                a hand-edited note\n\
                volune=0.5\n\
                volume=abc\n\
                \n\
                eq_band_99=0.5\n\
                library_view=nothing\n\
                eq_preset=nope\n\
                volume=0.5\n";
    let (loaded, reports) = Settings::from_text_with_reports(text);
    // A later valid line still loads, and the malformed one never applied.
    assert_eq!(loaded.volume, 0.5, "line 8's valid value must load");
    assert!(loaded.window_position.is_none());
    assert_eq!(loaded.library_view, Settings::default().library_view);

    assert_eq!(reports.len(), 6, "{reports:?}");
    // The blank line 5 is not a defect and reports nothing, and each report
    // names its line number and what the line's problem was.
    assert!(reports[0].contains("line 2"), "{:?}", reports[0]);
    assert!(
        reports[0].contains("not a key=value line"),
        "{:?}",
        reports[0]
    );
    assert!(
        reports[0].contains("a hand-edited note"),
        "{:?}",
        reports[0]
    );
    assert!(reports[1].contains("line 3"), "{:?}", reports[1]);
    assert!(
        reports[1].contains("unknown key 'volune'"),
        "{:?}",
        reports[1]
    );
    assert!(reports[2].contains("line 4"), "{:?}", reports[2]);
    assert!(
        reports[2].contains("'volume' value 'abc' cannot be used"),
        "{:?}",
        reports[2]
    );
    // Line 4's volume follows a valid `volume=0.25`, so the skipped line
    // leaves that earlier value in place; the report must not claim a reset.
    assert!(
        reports[2].contains("keeps the value it already had"),
        "{:?}",
        reports[2]
    );
    assert!(
        !reports[2].contains("keeps its default"),
        "{:?}",
        reports[2]
    );
    assert!(reports[3].contains("line 6"), "{:?}", reports[3]);
    assert!(reports[4].contains("line 7"), "{:?}", reports[4]);
    assert!(reports[5].contains("line 8"), "{:?}", reports[5]);
    assert!(
        reports[5].contains("'eq_preset' value 'nope' cannot be used"),
        "{:?}",
        reports[5]
    );
}

// A malformed duplicate of a key an earlier line already set is skipped, not
// reset: the earlier value stands and the report says so, instead of claiming
// the setting fell back to its default while the earlier line still wins.
#[test]
fn a_malformed_duplicate_keeps_the_earlier_value_and_reports_the_skip() {
    let (loaded, reports) = Settings::from_text_with_reports("repeat=true\nrepeat=yes\n");
    assert!(loaded.repeat, "the earlier valid value must stand");
    assert!(
        loaded.to_text().contains("repeat=true"),
        "the next save must still write the earlier value: {}",
        loaded.to_text()
    );
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(reports[0].contains("line 2"), "{:?}", reports[0]);
    assert!(
        reports[0].contains("'repeat' value 'yes' cannot be used"),
        "{:?}",
        reports[0]
    );
    assert!(
        reports[0].contains("keeps the value it already had"),
        "{:?}",
        reports[0]
    );
    assert!(
        !reports[0].contains("keeps its default"),
        "{:?}",
        reports[0]
    );
}

// A file gone truly bad could flood stderr with thousands of reports at
// startup, so only the first MAX_LINE_REPORTS print and one closing line sums
// the rest, keeping the count instead of losing it to the cap.
#[test]
fn from_text_caps_the_line_reports_and_sums_the_rest() {
    let text: String = (1..=24)
        .map(|number| format!("unknown_{number}=x\n"))
        .collect();
    let (loaded, reports) = Settings::from_text_with_reports(&text);
    assert_eq!(reports.len(), 21, "{reports:?}");
    assert!(
        reports.last().unwrap().contains("and 4 further"),
        "{:?}",
        reports
    );
    assert!(
        reports.last().unwrap().contains("not reported"),
        "{:?}",
        reports
    );
    assert_eq!(loaded, Settings::default());
}

// The cap boundary: MAX_LINE_REPORTS individual reports (20) print with no
// closing summary, while the 21st unusable line is the first hidden one and
// the summary names exactly it. A cap off by one would either print a bogus
// "and 0 further" line at the cap or hide the 21st line without counting it.
#[test]
fn from_text_reports_exactly_the_cap_whole_and_summarizes_the_first_hidden_line() {
    let at_cap: String = (1..=20)
        .map(|number| format!("unknown_{number}=x\n"))
        .collect();
    let (_, reports) = Settings::from_text_with_reports(&at_cap);
    assert_eq!(reports.len(), 20, "{reports:?}");
    assert!(reports[0].contains("line 1"), "{:?}", reports[0]);
    assert!(reports[19].contains("line 20"), "{:?}", reports[19]);
    assert!(
        !reports.iter().any(|report| report.contains("not reported")),
        "a file exactly at the cap hides nothing: {reports:?}"
    );

    let past_cap: String = (1..=21)
        .map(|number| format!("unknown_{number}=x\n"))
        .collect();
    let (_, reports) = Settings::from_text_with_reports(&past_cap);
    assert_eq!(reports.len(), 21, "{reports:?}");
    assert!(reports[19].contains("line 20"), "{:?}", reports[19]);
    assert!(
        reports.last().unwrap().contains("and 1 further"),
        "{:?}",
        reports
    );
    assert!(
        reports.last().unwrap().contains("not reported"),
        "{:?}",
        reports
    );
}

// A report echoes the offending line so a hand-edited stray line can be
// located, but only up to the report's echo limit: a line no longer than
// that is echoed whole, with no truncation marker.
#[test]
fn from_text_echoes_a_line_of_exactly_the_report_limit_whole() {
    let line = "y".repeat(80);
    let (loaded, reports) = Settings::from_text_with_reports(&line);
    assert_eq!(loaded, Settings::default());
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(
        reports[0].contains(&format!("({line})")),
        "{:?}",
        reports[0]
    );
    assert!(!reports[0].contains('…'), "{:?}", reports[0]);
}

// One character past the echo limit is cut to the limit and marked, so a
// bloated line cannot fill the report with its tail. The cut counts
// characters, not bytes, so a multi-byte line stays whole.
#[test]
fn from_text_truncates_a_line_past_the_report_limit_and_marks_it() {
    let line = "é".repeat(81);
    let (loaded, reports) = Settings::from_text_with_reports(&line);
    assert_eq!(loaded, Settings::default());
    assert_eq!(reports.len(), 1, "{reports:?}");
    let echo = format!("({}…)", "é".repeat(80));
    assert!(reports[0].contains(&echo), "{:?}", reports[0]);
    assert!(!reports[0].contains(&line), "{:?}", reports[0]);
    assert!(
        reports[0].contains("not a key=value line"),
        "{:?}",
        reports[0]
    );
}

// A settings line is untrusted text: another account can replace the file
// while a legacy settings directory is group-writable, and the reports print
// to the user's terminal at launch. An escape sequence in a line or in an
// unknown eq_band_ key must therefore be escaped instead of reaching the
// terminal raw. Both report shapes are covered: the non-key line's echo and
// the key named by the unusable-value report.
#[test]
fn from_text_escapes_terminal_control_characters_in_reports() {
    let text = "\u{1b}]52;c;captured\u{7}\neq_band_\u{1b}[31m=1\n";
    let (loaded, reports) = Settings::from_text_with_reports(text);
    assert_eq!(loaded, Settings::default());
    assert_eq!(reports.len(), 2, "{reports:?}");
    assert!(
        !reports.iter().any(|report| report.contains('\u{1b}')),
        "a report must not carry a raw escape: {reports:?}"
    );
    assert!(
        reports.iter().all(|report| report.contains("\\u{1b}")),
        "each report must name the escaped escape: {reports:?}"
    );
}

// The unusable-value report names the offending value as well as the key, so
// a hand-editor can see what was ignored; the value is escaped and cut to the
// report's echo limit like every other settings-file text, because it can
// carry a terminal escape or a bloated paste.
#[test]
fn from_text_echoes_and_bounds_the_unusable_value() {
    let (loaded, reports) = Settings::from_text_with_reports("volume=\u{1b}[31mloud\n");
    assert_eq!(loaded.volume, Settings::default().volume);
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(
        reports[0].contains("'volume' value '\\u{1b}[31mloud' cannot be used"),
        "{:?}",
        reports[0]
    );
    assert!(!reports[0].contains('\u{1b}'), "{:?}", reports[0]);

    let long = "z".repeat(200);
    let (loaded, reports) = Settings::from_text_with_reports(&format!("user_playlist={long}\n"));
    assert!(loaded.saved_playlists.is_empty());
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(!reports[0].contains(&long), "{:?}", reports[0]);
    assert!(reports[0].contains('…'), "{:?}", reports[0]);
}

// The player's own file parses without a report: a report on it would be
// noise on every launch, so every line to_text writes must be accepted.
#[test]
fn from_text_reports_nothing_for_the_text_the_player_wrote() {
    let settings = Settings::from_state(&state_with_every_field_set());
    let (loaded, reports) = Settings::from_text_with_reports(&settings.to_text());
    assert_eq!(loaded, settings);
    assert!(reports.is_empty(), "{reports:?}");
}

// An all-empty `recently_played=` value is a valid empty list, not a defect,
// so it stays silent like the other deliberately-empty values.
#[test]
fn from_text_keeps_an_all_empty_recently_played_value_silent() {
    let (loaded, reports) = Settings::from_text_with_reports("recently_played=,,\n");
    assert!(loaded.recently_played.is_empty());
    assert!(reports.is_empty(), "{reports:?}");
}

// A settings file can carry a huge unrecognized key or a huge malformed
// keysym value; the report echoes neither whole. Both are cut to the report's
// echo limit like a stray line is, so one damaged file cannot flood stderr
// with one line's worth of key text.
#[test]
fn from_text_bounds_the_key_and_value_a_report_echoes() {
    let key = format!("{}_unknown", "k".repeat(200));
    let value = format!("y{}", "z".repeat(200));
    let text = format!("{key}=1\nkey-play={value}\n");
    let (loaded, reports) = Settings::from_text_with_reports(&text);
    assert_eq!(loaded, Settings::default());
    assert_eq!(reports.len(), 2, "{reports:?}");
    assert!(!reports[0].contains(&key), "{:?}", reports[0]);
    assert!(reports[0].contains('…'), "{:?}", reports[0]);
    assert!(!reports[1].contains(&value), "{:?}", reports[1]);
    assert!(reports[1].contains('…'), "{:?}", reports[1]);
}

// `from_text` is the one-report form of `from_text_with_reports`: the two
// must agree on the snapshot they build, whatever the reports are.
#[test]
fn from_text_matches_the_reports_form() {
    let text = "volume=abc\neq_preset=nope\nwindow_position=1,2\n";
    assert_eq!(
        Settings::from_text(text),
        Settings::from_text_with_reports(text).0
    );
}
