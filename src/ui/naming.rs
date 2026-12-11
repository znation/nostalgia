//! The typed-name rules the Save list and Save preset naming panels share.
//!
//! Both panels write a name into a line-based settings file — the Save list's
//! `user_playlist=<name>:<ids>` line and the Save preset's
//! `eq_custom_preset=<name>:<curve>` line — so both trim the box the same way
//! and refuse the same shapes. The shared refusal texts live here too.

/// The note a panel shows for a blank box: it stays open and asks for a name.
pub(crate) const EMPTY_NAME_NOTE: &str = "Type a name";

/// The note a panel shows for a name containing `:`, the settings line's
/// field separator.
pub(crate) const COLON_NAME_NOTE: &str = "Use it without a colon";

/// The note a panel shows for a name carrying a line break, which would split
/// its settings line in two.
pub(crate) const LINE_BREAK_NAME_NOTE: &str = "Use one line";

/// Trims `raw` and, when the settings file cannot carry the result, returns
/// the note the panel shows instead. A name is refused when it is empty, when
/// it contains `:` (the settings line's field separator), or when it carries a
/// `\n` or `\r` (the file is line-based, and a multi-line paste can put one in
/// the box). Otherwise the trimmed name is returned to save.
pub(crate) fn checked_name(raw: &str) -> Result<&str, &'static str> {
    let name = raw.trim();
    if name.is_empty() {
        return Err(EMPTY_NAME_NOTE);
    }
    if name.contains(':') {
        return Err(COLON_NAME_NOTE);
    }
    if name.contains(['\n', '\r']) {
        return Err(LINE_BREAK_NAME_NOTE);
    }
    Ok(name)
}

/// Like [`checked_name`], but when the typed name is refused, records the
/// shared refusal note in `note` and returns `None`, so a naming panel's
/// submit can keep itself open in one step. A name is accepted with `note`
/// left untouched.
pub(crate) fn checked_name_or_note<'a>(
    raw: &'a str,
    note: &mut Option<&'static str>,
) -> Option<&'a str> {
    match checked_name(raw) {
        Ok(name) => Some(name),
        Err(refusal) => {
            *note = Some(refusal);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_name_trims_and_accepts_a_plain_name() {
        assert_eq!(checked_name("  Mix tape  "), Ok("Mix tape"));
    }

    #[test]
    fn checked_name_refuses_each_shape_the_settings_line_cannot_carry() {
        assert_eq!(checked_name("   "), Err(EMPTY_NAME_NOTE));
        assert_eq!(checked_name("mix:tape"), Err(COLON_NAME_NOTE));
        assert_eq!(checked_name("mix\ntape"), Err(LINE_BREAK_NAME_NOTE));
        assert_eq!(checked_name("mix\rtape"), Err(LINE_BREAK_NAME_NOTE));
    }

    #[test]
    fn checked_name_or_note_records_only_a_refusal() {
        let mut note = Some("an earlier note");
        assert_eq!(
            checked_name_or_note("  Mix tape  ", &mut note),
            Some("Mix tape")
        );
        assert_eq!(note, Some("an earlier note"));
        assert_eq!(checked_name_or_note("mix:tape", &mut note), None);
        assert_eq!(note, Some(COLON_NAME_NOTE));
    }
}
