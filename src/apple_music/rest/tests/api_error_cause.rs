//! The `wire::api_error_cause` unit tests: the parser that turns Apple's
//! error envelope into the cause appended to a non-success status message,
//! without a network.

use super::*;

// The `api_error_cause` unit tests pin the parsing `UreqTransport::get`
// relies on, without a network: the documented envelope's `detail`, the
// `title` fallback, and the bodies that must not be mistaken for a cause.

#[test]
fn api_error_cause_prefers_the_detail() {
    let body = r#"{"errors":[{"title":"Unauthorized","detail":"Invalid developer token"}]}"#;
    assert_eq!(
        api_error_cause(body),
        Some("Invalid developer token".to_string())
    );
}

#[test]
fn api_error_cause_falls_back_to_the_title() {
    let body = r#"{"errors":[{"title":"Unauthorized"}]}"#;
    assert_eq!(api_error_cause(body), Some("Unauthorized".to_string()));
}

// A field the API supplies but leaves blank names no cause, so it must not
// win over a present `title` — otherwise the status message would end in a
// dangling ": " instead of naming the cause the title carries.
#[test]
fn api_error_cause_skips_a_blank_detail_for_the_title() {
    let body = r#"{"errors":[{"title":"Unauthorized","detail":""}]}"#;
    assert_eq!(api_error_cause(body), Some("Unauthorized".to_string()));
}

// Apple may return several `errors` entries, and the first may name no cause
// (an entry carrying only a `status`, say). The search must continue to a later
// entry rather than returning `None` and dropping a cause the body carries, so
// the status message names it instead of reporting the bare status.
#[test]
fn api_error_cause_falls_through_a_causeless_entry_to_a_later_cause() {
    let body = r#"{"errors":[{"status":"401"},{"title":"Unauthorized","detail":"Invalid developer token"}]}"#;
    assert_eq!(
        api_error_cause(body),
        Some("Invalid developer token".to_string())
    );
}

// Entries are searched in order, and the `detail`-before-`title` preference
// holds only *within* an entry: an earlier entry's non-blank `title` is the
// cause even when a later entry carries a non-blank `detail`. Apple lists its
// errors most-significant-first, so a refactor that pooled every entry's
// `detail` ahead of every `title` (a two-pass search) would report a secondary
// error's detail instead of the primary error's title. The causeless-entry
// test above never reaches this case, because its first entry has no cause at
// all; pin the cross-entry ordering.
#[test]
fn api_error_cause_prefers_an_earlier_entrys_title_to_a_later_detail() {
    let body = r#"{"errors":[{"title":"Unauthorized"},{"detail":"Invalid developer token"}]}"#;
    assert_eq!(api_error_cause(body), Some("Unauthorized".to_string()));
}

// With every field present but blank there is no cause to add, so the
// transport reports the status alone rather than "HTTP 401: ".
#[test]
fn api_error_cause_is_none_when_every_field_is_blank() {
    let body = r#"{"errors":[{"title":"  ","detail":"\t"}]}"#;
    assert_eq!(api_error_cause(body), None);
}

#[test]
fn api_error_cause_is_none_without_an_envelope_or_cause() {
    assert_eq!(api_error_cause("not json"), None);
    assert_eq!(api_error_cause(r#"{"errors":[]}"#), None);
    assert_eq!(api_error_cause(r#"{"errors":[{"status":"401"}]}"#), None);
    assert_eq!(api_error_cause(r#"{"data":[]}"#), None);
}

// The cause is a third-party reply, not this program's text: it reaches the
// terminal through the browse failure report, so a raw escape sequence in the
// detail must be rendered as a visible escape rather than driving the
// terminal. Covers both a control character (`\u{1b}`) and a Unicode format
// character (`\u{202e}`), which `char::is_control` does not classify as one.
#[test]
fn api_error_cause_escapes_terminal_control_characters() {
    let body = r#"{"errors":[{"detail":"bad \u001b[31mtoken\u202e"}]}"#;
    let cause = api_error_cause(body).unwrap();
    assert!(!cause.contains('\u{1b}'), "{cause:?}");
    assert!(!cause.contains('\u{202e}'), "{cause:?}");
    assert!(cause.contains("\\u{1b}"), "{cause:?}");
    assert!(cause.contains("\\u{202e}"), "{cause:?}");
}
