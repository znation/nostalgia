//! The user-facing text of a failed settings read or save.

use super::*;

#[test]
fn read_failure_message_names_the_path_except_for_a_missing_file() {
    let path = Path::new("/cfg/settings.ini");
    let missing = std::io::Error::from(std::io::ErrorKind::NotFound);
    assert_eq!(read_failure_message(path, &missing), None);

    let denied = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    let message = read_failure_message(path, &denied).unwrap();
    assert!(message.contains("/cfg/settings.ini"), "{message}");
    assert!(message.contains("using defaults"), "{message}");
}

#[test]
fn unreadable_settings_save_report_names_the_file_and_the_recovery() {
    let report = unreadable_settings_save_report(Path::new("/cfg/settings.ini"));
    assert!(report.contains("/cfg/settings.ini"), "{report}");
    assert!(report.contains("refusing to overwrite"), "{report}");
    assert!(report.contains("could not be read at startup"), "{report}");
    assert!(report.contains("restart"), "{report}");
}

// A save that cannot create its parent directory: the bare OS error names
// nothing the user can act on, so the report adds the file path they could
// point at instead and what they lose.
#[test]
fn settings_dir_create_report_names_the_directory_and_the_recovery() {
    let error = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "Permission denied");
    let report = settings_dir_create_report(Path::new("/cfg/nostalgia"), &error);
    assert!(report.contains("/cfg/nostalgia"), "{report}");
    assert!(report.contains("Permission denied"), "{report}");
    assert!(report.contains("settings cannot be saved"), "{report}");
    assert!(report.contains("NOSTALGIA_SETTINGS_PATH"), "{report}");
    // The save is retried on every later change, so fixing the directory's
    // permissions is enough; only a changed variable waits for a restart.
    assert!(report.contains("the next save picks up"), "{report}");
    assert!(report.contains("restart"), "{report}");
}

// A directory another account can write is refused rather than used, so the
// report must name it, say why the save stopped, and give the mode fix.
#[test]
fn unsafe_settings_dir_report_names_the_directory_and_the_recovery() {
    let report = unsafe_settings_dir_report(
        Path::new("/cfg/nostalgia"),
        Path::new("/cfg/nostalgia/settings.ini"),
    );
    assert!(report.contains("/cfg/nostalgia"), "{report}");
    assert!(report.contains("writable by group or other"), "{report}");
    assert!(report.contains("chmod 700"), "{report}");
    assert!(report.contains("restart"), "{report}");
}

// A load refused because the settings directory is not private would otherwise
// leave the launch on defaults silently, so the report must name the file and
// directory, say why it stopped, and give the mode fix.
#[test]
fn unsafe_settings_load_report_names_the_directory_and_the_recovery() {
    let report = unsafe_settings_load_report(
        Path::new("/cfg/nostalgia"),
        Path::new("/cfg/nostalgia/settings.ini"),
    );
    assert!(report.contains("/cfg/nostalgia/settings.ini"), "{report}");
    assert!(report.contains("writable by group or other"), "{report}");
    assert!(report.contains("using defaults instead"), "{report}");
    assert!(report.contains("chmod 700 /cfg/nostalgia"), "{report}");
    assert!(report.contains("restart"), "{report}");
}

// A load refused through a symlink another account owns also runs on defaults,
// so the report must name the link, why it stopped, and how to recover.
#[test]
fn foreign_settings_load_report_names_the_link_and_the_recovery() {
    let report = foreign_settings_load_report(Path::new("/cfg/nostalgia/settings.ini"));
    assert!(report.contains("/cfg/nostalgia/settings.ini"), "{report}");
    assert!(
        report.contains("symbolic link created by another account"),
        "{report}"
    );
    assert!(report.contains("using defaults instead"), "{report}");
    assert!(report.contains("remove that link"), "{report}");
    assert!(report.contains("restart"), "{report}");
}

// A save that cannot take the lock still proceeds, so the report must name the
// file and cause and say the concurrent loss it accepted instead of pretending
// the save was serialized.
#[test]
fn settings_lock_failure_report_names_the_file_the_cause_and_the_loss() {
    let error = std::io::Error::new(
        std::io::ErrorKind::TimedOut,
        "another process held the settings lock",
    );
    let report = settings_lock_failure_report(Path::new("/cfg/nostalgia/settings.ini"), &error);
    assert!(report.contains("/cfg/nostalgia/settings.ini"), "{report}");
    assert!(
        report.contains("another process held the settings lock"),
        "{report}"
    );
    assert!(report.contains("proceeds without the lock"), "{report}");
    assert!(
        report.contains("concurrent change in the other player may be lost"),
        "{report}"
    );
}

// A link another account planted outlives a later directory fix, so the
// report must name it, say why the save stopped, and give the recovery.
#[test]
fn foreign_settings_symlink_report_names_the_link_and_the_recovery() {
    let report = foreign_settings_symlink_report(Path::new("/cfg/nostalgia/settings.ini"));
    assert!(report.contains("/cfg/nostalgia/settings.ini"), "{report}");
    assert!(report.contains("created by another account"), "{report}");
    assert!(report.contains("remove"), "{report}");
    assert!(report.contains("restart"), "{report}");
}

// A save that cannot replace the settings file (full disk, read-only file) is
// retried on every later change, so the report must say which run's changes
// are lost rather than print a bare fs error.
#[test]
fn settings_write_report_names_the_file_and_the_recovery() {
    let error = std::io::Error::new(std::io::ErrorKind::StorageFull, "No space left on device");
    let report = settings_write_report(Path::new("/cfg/nostalgia/settings.ini"), &error);
    assert!(report.contains("/cfg/nostalgia/settings.ini"), "{report}");
    assert!(report.contains("No space left on device"), "{report}");
    assert!(report.contains("lost at the next launch"), "{report}");
    assert!(report.contains("writable"), "{report}");
}

// The settings path can come from an environment variable whose value carries
// terminal controls; the report is written to the terminal, so the path must
// read as text instead of driving it.
#[test]
fn settings_write_report_escapes_terminal_controls_in_the_path() {
    let path = Path::new("/cfg/nostalgia\u{1b}[31m\n/settings.ini");
    let error = std::io::Error::other("denied");

    let report = settings_write_report(path, &error);

    assert!(!report.contains('\u{1b}'), "{report}");
    assert!(!report.contains('\n'), "{report}");
    assert!(report.contains("\\u{1b}[31m\\n"), "{report}");
}

// A launch where no settings path resolves saves nothing at all, so the report
// says so and names each variable that would have resolved a path, plus the
// recovery. A message that only said "settings not saved" would leave the user
// with nothing to change.
#[test]
fn disabled_persistence_report_names_the_variables_and_the_recovery() {
    let report =
        disabled_persistence_report(None).expect("no settings path means persistence is disabled");
    assert!(report.contains("settings are not saved"), "{report}");
    for variable in ["NOSTALGIA_SETTINGS_PATH", "XDG_CONFIG_HOME", "HOME"] {
        assert!(report.contains(variable), "{report} missing {variable}");
    }
    assert!(report.contains("restart"), "{report}");
    // The report says what the user loses, not just that something failed.
    assert!(report.contains("default"), "{report}");
}

// The disabled report is only reached when resolution fails, so it must agree
// with resolve_path: the same environment that resolves a path must be the one
// that stays silent.
#[test]
fn the_disabled_persistence_report_matches_an_unresolvable_environment() {
    let unresolvable = FileStore::resolve_path(
        Some(OsString::new()),
        Some(OsString::new()),
        Some(OsString::new()),
    );
    assert_eq!(unresolvable, None);
    assert!(
        disabled_persistence_report(unresolvable.as_deref()).is_some(),
        "an environment with no path must produce the disabled report"
    );

    let resolvable = FileStore::resolve_path(None, None, Some(OsString::from("/home/user")));
    assert_eq!(
        resolvable,
        Some(PathBuf::from("/home/user/.config/nostalgia/settings.ini"))
    );
    assert!(
        disabled_persistence_report(resolvable.as_deref()).is_none(),
        "a resolvable path must not produce the disabled report"
    );
}
