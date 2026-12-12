//! Tests for [`FileStore`]: where the settings file lives, how its bytes are read
//! safely, and when a save is refused or leaves the file alone.

use super::*;
use crate::settings::VisualizerMode;
use std::time::{Duration, SystemTime};

#[test]
fn settings_parent_checks_a_bare_file_name_in_the_current_directory() {
    assert_eq!(
        settings_parent(Path::new("settings.ini")),
        Some(Path::new("."))
    );
    assert_eq!(
        settings_parent(Path::new("/settings.ini")),
        Some(Path::new("/"))
    );
    assert_eq!(settings_parent(Path::new("")), None);
}

#[test]
fn settings_path_resolves_override_then_xdg_then_home_then_none() {
    let override_path = Some(OsString::from("/custom/settings.ini"));
    // `/xdg` is rooted but not absolute on Windows, so use a drive path there.
    let xdg_dir = if cfg!(windows) { r"C:\xdg" } else { "/xdg" };
    let xdg = Some(OsString::from(xdg_dir));
    let home = Some(OsString::from("/home/user"));

    assert_eq!(
        FileStore::resolve_path(override_path, xdg.clone(), home.clone()),
        Some(PathBuf::from("/custom/settings.ini"))
    );
    assert_eq!(
        FileStore::resolve_path(Some(OsString::new()), xdg, home.clone()),
        Some(
            PathBuf::from(xdg_dir)
                .join("nostalgia")
                .join("settings.ini")
        )
    );
    assert_eq!(
        FileStore::resolve_path(
            None,
            Some(OsString::new()),
            Some(OsString::from("/home/user")),
        ),
        Some(PathBuf::from("/home/user/.config/nostalgia/settings.ini"))
    );
    assert_eq!(
        FileStore::resolve_path(None, None, Some(OsString::new())),
        None
    );
}

// The XDG Base Directory spec requires XDG_CONFIG_HOME to be absolute. A
// relative value must be ignored rather than resolving under the current
// directory, so resolution continues to `$HOME` (or to no path at all)
// instead of moving the settings file with the launch directory.
#[test]
fn settings_path_ignores_a_relative_xdg_config_home() {
    assert!(starts_relative(Path::new("relative/config")));
    assert!(starts_relative(Path::new(".")));
    assert!(starts_relative(Path::new("..")));
    #[cfg(unix)]
    assert!(!starts_relative(Path::new("/xdg")));
    #[cfg(windows)]
    {
        for relative in ["C:config", "C:", "/xdg"] {
            assert!(starts_relative(Path::new(relative)));
            assert_eq!(
                FileStore::resolve_path(
                    None,
                    Some(OsString::from(relative)),
                    Some(OsString::from("/home/user")),
                ),
                Some(PathBuf::from("/home/user/.config/nostalgia/settings.ini"))
            );
            assert_eq!(
                FileStore::resolve_path(None, Some(OsString::from(relative)), None),
                None
            );
        }
        assert!(!starts_relative(Path::new(r"C:\config")));
        assert!(!starts_relative(Path::new(r"\\server\share\config")));
    }
    let home = Some(OsString::from("/home/user"));
    assert_eq!(
        FileStore::resolve_path(None, Some(OsString::from("relative/config")), home.clone()),
        Some(PathBuf::from("/home/user/.config/nostalgia/settings.ini"))
    );
    assert_eq!(
        FileStore::resolve_path(None, Some(OsString::from("relative/config")), None),
        None
    );
    assert_eq!(
        FileStore::resolve_path(
            None,
            Some(OsString::from("relative/config")),
            Some(OsString::from("relative/home")),
        ),
        Some(PathBuf::from(
            "relative/home/.config/nostalgia/settings.ini"
        ))
    );
}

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

// A store over a settings file holding `volume=0.25` whose first load failed
// with a permission error, so it must refuse every later save.
fn store_after_failed_read(label: &str) -> (PathBuf, PathBuf, FileStore) {
    let root = temporary_root(label);
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("settings.ini");
    std::fs::write(&path, "volume=0.25\n").unwrap();
    let store = FileStore::at(path.clone());

    let denied = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    assert_eq!(store.load_with(|_| Err(denied)), None);
    (root, path, store)
}

// A settings file that exists but cannot be read holds values the app never
// saw; the snapshot it would save is built from defaults, so writing it
// would destroy the user's settings. The store records the failed load and
// the later save leaves the file (and stages nothing) alone.
#[test]
fn a_settings_file_that_could_not_be_read_is_not_overwritten() {
    let (root, path, store) = store_after_failed_read("unreadable");

    store.save(&varied_settings());

    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "volume=0.25\n",
        "the refused save must leave the unreadable file's bytes intact"
    );
    assert_eq!(
        std::fs::read_dir(&root).unwrap().count(),
        1,
        "the refused save must not stage a temp file beside it"
    );

    std::fs::remove_dir_all(&root).unwrap();
}

// Production loads through `main`'s store and hands the writer a clone. The
// failed read is recorded in storage shared by every clone, so the clone
// the background writer owns must refuse too; a per-value flag would let
// the writer replace the still-intact file with the defaults snapshot.
#[test]
fn a_writer_clone_shares_the_failed_read_and_refuses_to_overwrite() {
    use crate::settings::writer::BackgroundWriter;

    let (root, path, store) = store_after_failed_read("unreadable-clone");

    let writer = BackgroundWriter::new(store.clone());
    writer.save(&varied_settings());
    drop(writer);

    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "volume=0.25\n",
        "a writer clone must leave the file its original could not read intact"
    );
    assert_eq!(
        std::fs::read_dir(&root).unwrap().count(),
        1,
        "the refused save must not stage a temp file beside the file"
    );

    std::fs::remove_dir_all(&root).unwrap();
}

// A settings path can be overridden to something that is not this app's
// settings. Reading it with no bound can block forever (a FIFO or device)
// or exhaust memory (a huge file) on the startup thread, so an oversized
// file is refused like an unreadable one: the load falls back to defaults
// and a later save leaves the file untouched.
#[test]
fn an_oversized_settings_file_is_refused_without_being_read_or_overwritten() {
    let root = temporary_root("oversized");
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("settings.ini");
    std::fs::File::create(&path)
        .unwrap()
        .set_len(MAX_SETTINGS_BYTES + 1)
        .unwrap();
    let store = FileStore::at(path.clone());

    assert_eq!(store.load(), None);

    store.save(&varied_settings());

    assert_eq!(
        std::fs::metadata(&path).unwrap().len(),
        MAX_SETTINGS_BYTES + 1,
        "the refused save must leave the oversized file unchanged"
    );

    std::fs::remove_dir_all(&root).unwrap();
}

// The loader refuses a settings file larger than its read cap, so a save must
// never write one: a large note, title format, or saved playlist would
// otherwise leave a file the next launch cannot read, resetting every setting
// and refusing later saves for the whole run.
#[test]
fn a_save_over_the_read_cap_is_refused_and_leaves_the_file_alone() {
    let root = temporary_root("oversized-save");
    let path = root.join("settings.ini");
    let store = FileStore::at(path.clone());
    let settings = varied_settings();
    store.save(&settings);
    let good = std::fs::read_to_string(&path).unwrap();

    let mut oversized = varied_settings();
    let mut notes = oversized.notes().clone();
    notes.insert("song".to_string(), "x".repeat(MAX_SETTINGS_BYTES as usize));
    oversized.set_notes(notes);
    assert!(
        oversized.to_text().len() as u64 > MAX_SETTINGS_BYTES,
        "the fixture must be larger than the loader's cap"
    );

    store.save(&oversized);

    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        good,
        "a snapshot the loader would refuse must not replace the saved file"
    );
    assert_eq!(store.load(), Some(settings));

    std::fs::remove_dir_all(&root).unwrap();
}

// The loader rejects a file over the cap, so the save reports the refusal
// with the file, the attempted size and the limit rather than a bare error.
#[test]
fn oversized_settings_save_report_names_the_file_the_size_and_the_cap() {
    let report =
        oversized_settings_save_report(Path::new("/cfg/settings.ini"), MAX_SETTINGS_BYTES + 1);

    assert!(report.contains("/cfg/settings.ini"), "{report}");
    assert!(
        report.contains(&(MAX_SETTINGS_BYTES + 1).to_string()),
        "{report}"
    );
    assert!(report.contains(&MAX_SETTINGS_BYTES.to_string()), "{report}");
    assert!(report.contains("refusing to save"), "{report}");
}

#[test]
fn understated_settings_lengths_still_enforce_the_read_cap() {
    for length in [MAX_SETTINGS_BYTES - 1, MAX_SETTINGS_BYTES] {
        let mut reader = io::Cursor::new(vec![b'x'; length as usize]);
        assert_eq!(
            read_bounded(&mut reader, 0, MAX_SETTINGS_BYTES, oversized_settings_error)
                .unwrap()
                .len(),
            length as usize
        );
        assert_eq!(reader.position(), length);
    }

    let mut reader = io::Cursor::new(vec![b'x'; (MAX_SETTINGS_BYTES + 100) as usize]);
    let error = read_bounded(&mut reader, 0, MAX_SETTINGS_BYTES, oversized_settings_error)
        .expect_err("a file over the cap must be refused");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(
        error.to_string().contains("larger than the 1024 KiB cap"),
        "the bounded-read refusal still names the cap: {error}"
    );
    assert_eq!(reader.position(), MAX_SETTINGS_BYTES + 1);
}

// The read refusal names the offending file's length when the opened handle
// reported one, so an oversized settings file reads as a concrete size, and
// falls back to the cap alone when the read found the overflow instead.
#[test]
fn oversized_settings_error_names_the_reported_size_and_the_cap() {
    assert_eq!(
        oversized_settings_error(Some(MAX_SETTINGS_BYTES + 3)).to_string(),
        format!(
            "the settings file is {} bytes, larger than the 1024 KiB cap",
            MAX_SETTINGS_BYTES + 3
        )
    );
    assert_eq!(
        oversized_settings_error(None).to_string(),
        "the settings file is larger than the 1024 KiB cap"
    );
}

// Exercise the open itself with no FIFO writer. A blocking open would
// hang, so run this case in a child with a deadline enforced by the parent.
#[cfg(unix)]
#[test]
fn a_fifo_settings_path_does_not_wait_for_a_writer() {
    const CHILD: &str = "NOSTALGIA_FIFO_TEST_CHILD";
    if let Some(path) = std::env::var_os(CHILD) {
        assert_eq!(
            read_settings_file(Path::new(&path)).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        return;
    }
    let root = temporary_root("fifo-open");
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("settings.ini");
    rustix::fs::mkfifoat(
        rustix::fs::CWD,
        &path,
        rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR,
    )
    .unwrap();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "settings::file_store::tests::a_fifo_settings_path_does_not_wait_for_a_writer",
        ])
        .env(CHILD, &path)
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break Some(status);
        }
        if std::time::Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            break None;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    std::fs::remove_dir_all(&root).unwrap();
    assert!(
        status.is_some_and(|status| status.success()),
        "FIFO open blocked or failed"
    );
}

// Non-regular handles are refused before reading, even when the device
// would return an empty file.
#[cfg(unix)]
#[test]
fn a_non_regular_settings_path_is_treated_as_unreadable() {
    let store = FileStore::at(PathBuf::from("/dev/null"));

    assert_eq!(store.load(), None);

    store.save(&varied_settings());

    assert_eq!(store.load(), None);
}

// A missing file is the normal first run, not a failure: the first save must
// still create the file rather than being refused for the whole run.
#[test]
fn a_missing_settings_file_still_allows_the_first_save() {
    let root = temporary_root("missing-first-save");
    let path = root.join("settings.ini");
    let store = FileStore::at(path.clone());

    assert_eq!(store.load(), None);

    let settings = varied_settings();
    store.save(&settings);

    assert_eq!(store.load(), Some(settings));

    std::fs::remove_dir_all(&root).unwrap();
}

fn varied_settings() -> Settings {
    let mut settings = Settings {
        volume: 0.8,
        balance: -0.35,
        repeat: true,
        shuffle: true,
        eq_enabled: true,
        eq_preamp: 3.5,
        time_display_remaining: true,
        visualizer_mode: VisualizerMode::Off,
        always_on_top: true,
        ..Settings::default()
    };
    settings.eq_bands[0] = -4.0;
    settings.eq_bands[9] = 7.5;
    settings
}

#[test]
fn file_store_save_then_load_returns_the_same_settings() {
    let root = temporary_root("round-trip");
    let path = root.join("nested").join("settings.ini");
    let store = FileStore::at(path);

    let settings = varied_settings();

    store.save(&settings);
    assert_eq!(store.load(), Some(settings));

    std::fs::remove_dir_all(&root).unwrap();
}

// Two players can run at once against one settings file. Each saves a whole
// snapshot built from its own state, so without a merge the later save writes
// its stale copy of every setting the other player changed. With the load-time
// base, a field this process changed keeps its value and a field it left alone
// takes the file's newer value.
#[test]
fn a_save_keeps_a_setting_another_store_changed_since_this_store_loaded() {
    let root = temporary_root("two-players");
    std::fs::create_dir_all(&root).unwrap();
    // A permissive umask leaves the test's own directory group-writable,
    // which the save refuses before it reads or writes anything.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&root).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(&root, permissions).unwrap();
    }
    let path = root.join("settings.ini");

    FileStore::at(path.clone()).save(&Settings::from_text("volume=0.25\nbalance=0.0\n"));

    let first = FileStore::at(path.clone());
    let second = FileStore::at(path.clone());
    let first_base = first.load().expect("the seeded file is readable");
    let second_base = second.load().expect("the seeded file is readable");
    assert_eq!(first_base, second_base);

    // The first player changes the volume and saves.
    let mut from_first = first_base.clone();
    from_first.volume = 0.9;
    first.save(&from_first);

    // The second player, still holding its load-time snapshot, changes only the
    // balance and saves. Its save must keep the first player's volume.
    let mut from_second = second_base.clone();
    from_second.balance = 0.6;
    second.save(&from_second);

    let saved = FileStore::at(path)
        .load()
        .expect("the merged file is readable");
    assert_eq!(saved.volume, 0.9);
    assert_eq!(saved.balance, 0.6);

    std::fs::remove_dir_all(&root).unwrap();
}

// Two players can save at the same instant. Each computes its merge from the
// file as it reads it, so without a lock both can read the old file and then
// publish their own snapshot: the later rename drops the earlier player's
// change even though both merges were correct for the file they saw. The save
// holds a cross-process lock from the read through the rename, so the second
// save waits and then merges the first player's published value.
#[cfg(unix)]
#[test]
fn a_save_racing_another_save_keeps_both_values() {
    let root = temporary_root("save-race");
    std::fs::create_dir_all(&root).unwrap();
    // A permissive umask leaves the test's own directory group-writable,
    // which the save refuses before it reads or writes anything.
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&root).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(&root, permissions).unwrap();
    }
    let path = root.join("settings.ini");

    FileStore::at(path.clone()).save(&Settings::from_text("volume=0.25\nbalance=0.0\n"));

    let first = FileStore::at(path.clone());
    let second = FileStore::at(path.clone());
    let first_base = first.load().expect("the seeded file is readable");
    let second_base = second.load().expect("the seeded file is readable");

    let (first_merged, first_merged_rx) = std::sync::mpsc::channel();
    let (second_merged, second_merged_rx) = std::sync::mpsc::channel();
    let mut from_first = first_base;
    from_first.volume = 0.9;
    let first_save = std::thread::spawn(move || {
        first.save_with_hooks(
            &from_first,
            crate::settings::atomic_write::write_atomically_reported,
            move || {
                first_merged
                    .send(())
                    .expect("the test should observe the first merge");
                // A locked second save cannot reach its own hook, so this
                // times out rather than signalling. An unlocked one reaches
                // it at once, and only then does the first save write.
                let _ = second_merged_rx.recv_timeout(Duration::from_millis(200));
            },
        );
    });
    first_merged_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("the first save should reach its merge hook");

    let mut from_second = second_base;
    from_second.balance = 0.6;
    let second_save = std::thread::spawn(move || {
        second.save_with_hooks(
            &from_second,
            crate::settings::atomic_write::write_atomically_reported,
            move || {
                let _ = second_merged.send(());
            },
        );
    });
    first_save.join().expect("the first save should finish");
    second_save.join().expect("the second save should finish");

    let saved = FileStore::at(path)
        .load()
        .expect("the merged file is readable");
    assert_eq!(saved.volume, 0.9);
    assert_eq!(saved.balance, 0.6);

    std::fs::remove_dir_all(&root).unwrap();
}

// If the existing file cannot be read at merge time, its values are unknown:
// writing this process's whole snapshot would silently replace whatever the
// other player wrote. The save is refused and the file is left byte for byte.
#[test]
fn a_save_refuses_to_overwrite_a_file_it_cannot_read_for_the_merge() {
    let root = temporary_root("unreadable-merge");
    std::fs::create_dir_all(&root).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&root).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(&root, permissions).unwrap();
    }
    let path = root.join("settings.ini");

    FileStore::at(path.clone()).save(&Settings::from_text("volume=0.25\nbalance=0.0\n"));
    let store = FileStore::at(path.clone());
    let loaded = store.load().expect("the seeded file is readable");

    // Another player wrote newer values, and this process cannot read them.
    std::fs::write(&path, "volume=0.9\nbalance=0.7\n").unwrap();
    let mut mine = loaded;
    mine.volume = 0.5;

    let mut writes = 0;
    store.save_with_hooks_and_read(
        &mine,
        |_path, _text| {
            writes += 1;
            crate::settings::atomic_write::WriteOutcome {
                published: true,
                result: Ok(()),
            }
        },
        |_path| Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied)),
        || {},
    );

    assert_eq!(writes, 0, "an unreadable merge must not publish a write");
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "volume=0.9\nbalance=0.7\n",
        "the unreadable file's bytes must be left intact"
    );

    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn settings_merge_read_report_names_the_file_cause_and_loss() {
    let error = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "Permission denied");
    let report = settings_merge_read_report(Path::new("/cfg/settings.ini"), &error);
    assert!(report.contains("/cfg/settings.ini"), "{report}");
    assert!(report.contains("Permission denied"), "{report}");
    assert!(report.contains("file is left as it was"), "{report}");
    assert!(report.contains("not saved"), "{report}");
}

// A newer player writes a setting this build does not know beside the fields it
// does. That unknown key must not make the whole merge fall back to this
// process's stale snapshot, or the newer player's recognized settings revert to
// the values this process loaded.
#[test]
fn a_save_keeps_a_known_setting_when_the_file_has_an_unknown_key() {
    let root = temporary_root("unknown-key-merge");
    std::fs::create_dir_all(&root).unwrap();
    // The save refuses a group-writable directory, so keep the test root
    // private under this host's permissive umask.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&root).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(&root, permissions).unwrap();
    }
    let path = root.join("settings.ini");

    FileStore::at(path.clone()).save(&Settings::from_text("volume=0.25\nbalance=0.0\n"));

    let store = FileStore::at(path.clone());
    let loaded = store.load().expect("the seeded file is readable");

    // A newer player writes its whole recognized snapshot plus its own key.
    std::fs::write(&path, "volume=0.9\nbalance=0.0\nnew_player_setting=on\n").unwrap();

    let mut mine = loaded;
    mine.balance = 0.6;
    store.save(&mine);

    let saved = FileStore::at(path)
        .load()
        .expect("the merged file is readable");
    assert_eq!(saved.volume, 0.9);
    assert_eq!(saved.balance, 0.6);

    std::fs::remove_dir_all(&root).unwrap();
}

// A recognized line this build cannot apply leaves the file's value for that
// field unknown. Merging would read the field's default there and overwrite the
// value this process loaded, so this save keeps its whole snapshot instead.
#[test]
fn a_save_with_a_damaged_known_line_does_not_merge_the_files_other_values() {
    let root = temporary_root("damaged-line-merge");
    std::fs::create_dir_all(&root).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&root).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(&root, permissions).unwrap();
    }
    let path = root.join("settings.ini");

    FileStore::at(path.clone()).save(&Settings::from_text("volume=0.25\nbalance=0.0\n"));

    let store = FileStore::at(path.clone());
    let loaded = store.load().expect("the seeded file is readable");

    std::fs::write(&path, "volume=not-a-number\nbalance=0.7\n").unwrap();
    store.save(&loaded);

    let saved = FileStore::at(path)
        .load()
        .expect("the saved file is readable");
    assert_eq!(saved.volume, 0.25);
    assert_eq!(saved.balance, 0.0);

    std::fs::remove_dir_all(&root).unwrap();
}

// The visualization window's remembered size is one of the fields a save
// merges with the file, like volume and balance. Without a merge arm for it,
// the second player's stale copy would revert the first player's resize.
#[test]
fn a_save_keeps_a_visualization_window_size_another_store_changed_since_this_store_loaded() {
    let root = temporary_root("two-players-visualization-size");
    std::fs::create_dir_all(&root).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&root).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(&root, permissions).unwrap();
    }
    let path = root.join("settings.ini");

    FileStore::at(path.clone()).save(&Settings::from_text(
        "volume=0.25\nvisualization_window_size=480,270\n",
    ));

    let first = FileStore::at(path.clone());
    let second = FileStore::at(path.clone());
    let first_base = first.load().expect("the seeded file is readable");
    let second_base = second.load().expect("the seeded file is readable");
    assert_eq!(first_base, second_base);

    // The first player resizes the visualization window and saves.
    let mut from_first = first_base.clone();
    from_first.set_visualization_window_size(Some((700.0, 420.0)));
    first.save(&from_first);

    // The second player, still holding its load-time snapshot, changes only the
    // volume and saves. Its save must keep the first player's size.
    let mut from_second = second_base.clone();
    from_second.volume = 0.9;
    second.save(&from_second);

    let saved = FileStore::at(path)
        .load()
        .expect("the merged file is readable");
    assert_eq!(saved.visualization_window_size(), Some((700.0, 420.0)));
    assert_eq!(saved.volume, 0.9);

    std::fs::remove_dir_all(&root).unwrap();
}

// The merge base advances with each successful save, so a value changed back
// to the value the store loaded is this process's edit again. With the base
// still at the load-time snapshot, the reverted value would equal it, the
// merge would read the field as untouched, and the file's value — this
// process's own earlier save — would be written back over the revert, so the
// setting (the playlist window reopened by its saved flag, say) came back at
// the next launch even though the user turned it off.
#[test]
fn a_value_changed_back_to_its_loaded_value_after_a_save_is_saved() {
    let root = temporary_root("revert-to-loaded");
    std::fs::create_dir_all(&root).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&root).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(&root, permissions).unwrap();
    }
    let path = root.join("settings.ini");

    FileStore::at(path.clone()).save(&Settings::from_text("volume=0.25\n"));

    let store = FileStore::at(path.clone());
    let loaded = store.load().expect("the seeded file is readable");
    assert_eq!(loaded.volume, 0.25);

    // The user raises the volume: the save writes the changed value.
    let mut raised = loaded.clone();
    raised.volume = 0.9;
    store.save(&raised);
    assert_eq!(
        FileStore::at(path.clone())
            .load()
            .expect("the changed file is readable")
            .volume,
        0.9
    );

    // Then the user puts it back to the value the store loaded.
    let mut restored = loaded.clone();
    restored.volume = 0.25;
    store.save(&restored);

    let saved = FileStore::at(path)
        .load()
        .expect("the reverted file is readable");
    assert_eq!(
        saved.volume, 0.25,
        "a value changed back to its loaded value must be saved, not the file's earlier one"
    );

    std::fs::remove_dir_all(&root).unwrap();
}

// A save whose rename publishes the new file and whose directory sync then
// fails reports an error, but the new file is already in place. The merge base
// must still advance to that snapshot: leaving it at the loaded value makes a
// later revert of the field look untouched, and the merge writes the file's
// earlier value — this process's own published save — over the revert.
#[test]
fn the_merge_base_advances_when_a_published_write_fails_its_directory_sync() {
    let root = temporary_root("published-before-sync-failed");
    std::fs::create_dir_all(&root).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&root).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(&root, permissions).unwrap();
    }
    let path = root.join("settings.ini");

    FileStore::at(path.clone()).save(&Settings::from_text("volume=0.25\n"));

    let store = FileStore::at(path.clone());
    let loaded = store.load().expect("the seeded file is readable");
    assert_eq!(loaded.volume, 0.25);

    // The user raises the volume. The injected write models a rename that
    // published the file followed by a failed directory sync: the new bytes
    // are in place, and the save still reports an error.
    let mut raised = loaded.clone();
    raised.volume = 0.9;
    store.save_with(&raised, |path, text| {
        std::fs::write(path, text).expect("the published write should land");
        crate::settings::atomic_write::WriteOutcome {
            published: true,
            result: Err(std::io::Error::other("the directory sync failed")),
        }
    });
    assert_eq!(
        FileStore::at(path.clone())
            .load()
            .expect("the published file is readable")
            .volume,
        0.9
    );

    // Then the user puts it back to the value the store loaded. A stale base
    // would make the revert match the base and take the file's 0.9 instead.
    let mut restored = loaded.clone();
    restored.volume = 0.25;
    store.save(&restored);

    assert_eq!(
        FileStore::at(path)
            .load()
            .expect("the reverted file is readable")
            .volume,
        0.25,
        "a published save must advance the merge base even when its directory sync failed"
    );

    std::fs::remove_dir_all(&root).unwrap();
}

// A save path with no directory component (`settings.ini`, say) belongs to
// the process's current directory, whose `Path::parent` is the empty path.
// The store treats that as `.` and checks it like any other parent; it must
// still stage, rename, and sync beside the bare name rather than fail before
// writing. The sweep's bare-name path is pinned separately; this covers the
// save side.
#[test]
fn file_store_saves_and_loads_a_bare_file_name_in_the_current_directory() {
    let root = temporary_root("bare-save-cwd");
    with_current_directory(&root, || {
        let name = format!("{}.ini", temporary_name("bare-save"));
        let store = FileStore::at(PathBuf::from(&name));

        let settings = varied_settings();
        store.save(&settings);

        assert_eq!(store.load(), Some(settings));
        assert!(
            Path::new(&name).is_file(),
            "the bare save must land in the current directory"
        );
        let temp_prefix = format!(".{name}.tmp-");
        assert!(
            !std::fs::read_dir(".").unwrap().flatten().any(|entry| entry
                .file_name()
                .to_string_lossy()
                .starts_with(&temp_prefix)),
            "the bare save must not leave its staged temp file behind"
        );

        std::fs::remove_file(&name).unwrap();
        // The save's cross-process lock is a sibling of the bare name and is
        // intentionally left in place, so the test removes it too.
        std::fs::remove_file(format!("{name}.lock")).unwrap();
    });
    std::fs::remove_dir_all(&root).unwrap();
}

// A bare relative settings name resolves to the current directory, but its
// `Path::parent` is the empty path. Treating that as "no parent" skipped the
// directory privacy check, so an override run from a group-writable working
// directory read or published the token-bearing file there. The current
// directory must be checked exactly like an explicit parent: a save stages
// nothing and a load returns no settings.
#[cfg(unix)]
#[test]
fn file_store_refuses_a_bare_file_name_in_a_group_writable_current_directory() {
    use std::os::unix::fs::PermissionsExt;

    let root = temporary_root("bare-unsafe-cwd");
    let mut permissions = std::fs::metadata(&root).unwrap().permissions();
    permissions.set_mode(0o777);
    std::fs::set_permissions(&root, permissions).unwrap();
    with_current_directory(&root, || {
        let name = format!("{}.ini", temporary_name("bare-unsafe"));
        let store = FileStore::at(PathBuf::from(&name));
        let mut settings = varied_settings();
        settings.set_music_kit_user_token(Some("x.y.z".to_string()));

        store.save(&settings);
        assert!(
            !Path::new(&name).exists(),
            "a bare save into a group-writable current directory must write nothing"
        );
        assert_eq!(
            std::fs::read_dir(&root).unwrap().count(),
            0,
            "the refused save must stage nothing in the working directory"
        );
        assert_eq!(store.load(), None, "a bare load must refuse that directory");
    });
    std::fs::remove_dir_all(&root).unwrap();
}

// `settings_parent` checks a bare name against `.`. Tests that need a bare
// file must change the process's working directory, which is global, so they
// hold this lock to keep their working directory stable while they run.
fn with_current_directory<T>(directory: &Path, body: impl FnOnce() -> T) -> T {
    use std::sync::Mutex;

    static CURRENT_DIRECTORY: Mutex<()> = Mutex::new(());
    let _guard = CURRENT_DIRECTORY
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let previous = std::env::current_dir().unwrap();
    std::env::set_current_dir(directory).unwrap();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
    let restored = std::env::set_current_dir(&previous);
    match outcome {
        Ok(value) => {
            restored.unwrap();
            value
        }
        Err(payload) => {
            restored.ok();
            std::panic::resume_unwind(payload);
        }
    }
}

fn temporary_root(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(temporary_name(label));
    // A settings directory on this host's permissive umask can be
    // group-writable, which the load refuses; scratch roots model the normal
    // owner-only configuration directory.
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;

        let mut builder = std::fs::DirBuilder::new();
        builder.mode(0o700);
        builder.create(&root).unwrap();
    }
    #[cfg(not(unix))]
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// Build a scratch name from the test label, process ID, and current timestamp.
fn temporary_name(label: &str) -> String {
    format!(
        "nostalgia-settings-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    )
}

// A settings file restored from a backup (or written by another tool) with a
// permissive mode must not leave the stored MusicKit token readable by other
// local accounts until a save happens to replace the file. A 0755 directory
// passes the loader's privacy check (it refuses only group/other write), so a
// 0644 file inside it is readable by every local account; loading tightens the
// opened file to owner read/write before its bytes (and token) are read.
#[cfg(unix)]
#[test]
fn file_store_tightens_a_group_or_world_readable_settings_file_on_load() {
    use std::os::unix::fs::PermissionsExt;

    let root = temporary_root("load-mode");
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = root.join("settings.ini");
    std::fs::write(&path, "volume=0.25\nmusic_kit_user_token=a.b.c\n").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();

    let loaded = FileStore::at(path.clone())
        .load()
        .expect("the readable file loads");

    assert_eq!(loaded.music_kit_user_token(), Some("a.b.c"));
    let mode = std::fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    std::fs::remove_dir_all(&root).unwrap();
}

// The store keeps the exact text it last published so a save can tell the
// file still holds its own write. That text is the whole settings file,
// including `music_kit_user_token=`, so printing the store must not render it:
// a debug print or panic payload would otherwise carry the bearer token the
// owner-only file mode protects. The path and the redaction marker stay
// visible, so the print still says which store it is and that text is held.
#[test]
fn printing_a_file_store_never_carries_the_saved_user_token() {
    let root = temporary_root("debug-redaction");
    let path = root.join("settings.ini");
    let store = FileStore::at(path.clone());
    let mut settings = varied_settings();
    settings.set_music_kit_user_token(Some("sensitive.signin.token".to_string()));

    store.save(&settings);

    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("sensitive.signin.token"),
        "the fixture must actually put the token in the file"
    );
    let printed = format!("{store:?}");
    assert!(
        !printed.contains("sensitive.signin.token"),
        "a printed store must not carry the token: {printed}"
    );
    assert!(printed.contains("<redacted>"), "{printed}");
    assert!(printed.contains("settings.ini"), "{printed}");
    std::fs::remove_dir_all(&root).unwrap();
}

// A byte that is not UTF-8 spoils only its own line; the other settings
// still load instead of the whole file falling back to defaults.
#[test]
fn file_store_load_keeps_valid_lines_around_invalid_utf8() {
    let root = temporary_root("invalid-utf8");
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("settings.ini");
    let mut bytes = b"volume=0.25\nbalance=\xff\xfe\nrepeat=true\n".to_vec();
    bytes.extend_from_slice(b"shuffle=true\n");
    std::fs::write(&path, bytes).unwrap();

    let loaded = FileStore::at(path).load().expect("file is readable");

    assert!((loaded.volume - 0.25).abs() < f32::EPSILON);
    assert!(loaded.repeat && loaded.shuffle);
    assert!(loaded.balance.abs() < f32::EPSILON);

    std::fs::remove_dir_all(&root).unwrap();
}

// With no resolvable location, persistence is disabled: loading yields
// nothing and saving is a no-op rather than an error or a panic.
#[test]
fn file_store_without_a_path_disables_load_and_save() {
    let store = FileStore {
        path: None,
        read_failed: Arc::new(AtomicBool::new(false)),
        baseline: Arc::new(Mutex::new(None)),
        last_write: Arc::new(Mutex::new(None)),
    };

    assert_eq!(store.load(), None);
    store.save(&varied_settings());
    assert_eq!(store.load(), None);
}

// A failed write is logged rather than panicking, so the UI's update loop
// (which saves on every settings change) survives an unwritable location.
// The path is a directory, which `fs::write` cannot replace.
#[test]
fn file_store_recovers_from_a_failed_save() {
    let root = temporary_root("failed-save");
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("settings.ini");
    std::fs::create_dir(&path).unwrap();
    let store = FileStore::at(path.clone());

    store.save(&varied_settings());

    assert!(path.is_dir());
    assert_eq!(store.load(), None);
    std::fs::remove_dir_all(&root).unwrap();
}

// The settings directory the save creates (and the parent above it) must
// be owner-only, whatever the umask: a directory created with the default
// mode gains group and world bits under permissive umasks (`002` alone
// makes it group-writable), letting another account with those rights
// reach the token-bearing settings file and its staged temp files — the
// same exposure the file's own `0600` staging closes.
#[cfg(unix)]
#[test]
fn file_store_creates_a_missing_settings_directory_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    let root = temporary_root("owner-only-dir");
    let path = root.join("nostalgia").join("settings.ini");
    let store = FileStore::at(path.clone());

    store.save(&varied_settings());

    for directory in [path.parent().unwrap(), root.as_path()] {
        let mode = std::fs::metadata(directory).unwrap().permissions().mode();
        assert_eq!(
            mode & 0o777,
            0o700,
            "a created settings directory must be owner-only: {directory:?}"
        );
    }
    std::fs::remove_dir_all(&root).unwrap();
}

// A directory that already exists must be left exactly where its owner put
// it: the save only needs to create the tree, never to tighten the modes
// of directories it did not create.
#[cfg(unix)]
#[test]
fn file_store_leaves_an_existing_settings_directory_mode_alone() {
    use std::os::unix::fs::PermissionsExt;

    let root = temporary_root("existing-dir-mode");
    let directory = root.join("nostalgia");
    std::fs::create_dir_all(&directory).unwrap();
    // A mode the save would never pick itself, so an unconditional
    // `0700` on the directory the save creates around is visible.
    std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o750)).unwrap();
    let path = directory.join("settings.ini");
    let store = FileStore::at(path.clone());

    store.save(&varied_settings());

    assert!(
        path.is_file(),
        "the save must write through the pre-existing settings directory"
    );
    assert_eq!(
        std::fs::metadata(&directory).unwrap().permissions().mode() & 0o777,
        0o750,
        "an existing settings directory must keep its mode"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A legacy group-writable settings directory is not safe for the
// token-bearing file: another account with those rights can plant a
// `settings.ini` symlink to a file it can read, and a save that followed the
// link would publish the token there. The save must refuse the directory,
// leave the link's target alone, and stage no temp file in it.
#[cfg(unix)]
#[test]
fn file_store_refuses_a_group_writable_settings_directory() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let root = temporary_root("unsafe-dir");
    let config = root.join("config");
    std::fs::create_dir_all(&config).unwrap();
    let mut permissions = std::fs::metadata(&config).unwrap().permissions();
    permissions.set_mode(0o775);
    std::fs::set_permissions(&config, permissions).unwrap();
    let target = root.join("readable.txt");
    std::fs::write(&target, "user bytes\n").unwrap();
    let mut target_permissions = std::fs::metadata(&target).unwrap().permissions();
    target_permissions.set_mode(0o644);
    std::fs::set_permissions(&target, target_permissions).unwrap();
    let path = config.join("settings.ini");
    symlink(&target, &path).unwrap();
    let store = FileStore::at(path);

    let mut settings = varied_settings();
    settings.set_music_kit_user_token(Some("x.y.z".to_string()));
    store.save(&settings);

    assert_eq!(std::fs::read_to_string(&target).unwrap(), "user bytes\n");
    let mut entries: Vec<_> = std::fs::read_dir(&config)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name())
        .collect();
    entries.sort();
    assert_eq!(
        entries,
        vec![std::ffi::OsString::from("settings.ini")],
        "the refused save must leave only the planted link"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// The load must not follow the same planted link the save refuses: reading it
// would apply another account's settings, and the stale-temp sweep would
// follow the link into a directory of its choosing and delete matching files
// there. A refused load also leaves the values unknown, so a later save in a
// now-private directory must not replace its target with defaults.
#[cfg(unix)]
#[test]
fn file_store_refuses_to_load_a_settings_file_in_a_group_writable_directory() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let root = temporary_root("unsafe-load-dir");
    let config = root.join("config");
    let target_dir = root.join("target");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::create_dir_all(&target_dir).unwrap();
    let mut permissions = std::fs::metadata(&config).unwrap().permissions();
    permissions.set_mode(0o775);
    std::fs::set_permissions(&config, permissions).unwrap();
    let target = target_dir.join("settings.ini");
    std::fs::write(&target, "volume=0.9\n").unwrap();
    let stale = target_dir.join(".settings.ini.tmp-999-0");
    std::fs::write(&stale, "volume=0.1\n").unwrap();
    age_file(&stale, 1200);
    let path = config.join("settings.ini");
    symlink(&target, &path).unwrap();
    let store = FileStore::at(path);

    assert_eq!(store.load(), None);
    assert!(
        stale.exists(),
        "a load must not sweep through a link in an unsafe directory"
    );
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "volume=0.9\n");

    let mut permissions = std::fs::metadata(&config).unwrap().permissions();
    permissions.set_mode(0o700);
    std::fs::set_permissions(&config, permissions).unwrap();
    store.save(&varied_settings());
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "volume=0.9\n");

    std::fs::remove_dir_all(&root).unwrap();
}

// The directory guard must not wait for the file to exist: another account
// with write access to the directory can create `settings.ini` (or a symlink
// at it) after a missing-file check and before the read. A refused load must
// never call the reader, so a file that appears in that window is not applied.
#[cfg(unix)]
#[test]
fn a_missing_settings_file_in_a_group_writable_directory_is_not_read() {
    use std::os::unix::fs::PermissionsExt;

    let root = temporary_root("unsafe-missing-load");
    let config = root.join("config");
    std::fs::create_dir_all(&config).unwrap();
    let mut permissions = std::fs::metadata(&config).unwrap().permissions();
    permissions.set_mode(0o775);
    std::fs::set_permissions(&config, permissions).unwrap();
    let store = FileStore::at(config.join("settings.ini"));

    let mut read_called = false;
    let loaded = store.load_with(|_| {
        read_called = true;
        Ok(b"volume=0.9\n".to_vec())
    });

    assert_eq!(loaded, None);
    assert!(!read_called, "an unsafe directory must not reach the read");
    std::fs::remove_dir_all(&root).unwrap();
}

// A link its owner created on purpose is still followed; only one another
// account owns is refused. The `/proc/self/exe` pair models the planted link
// on Linux: the link is root-owned while `/proc/self` resolves to this
// process's directory.
#[cfg(unix)]
#[test]
fn a_settings_symlink_is_foreign_only_when_another_account_owns_it() {
    use std::os::unix::fs::symlink;

    let root = temporary_root("symlink-owner");
    let private = root.join("config");
    std::fs::create_dir_all(&private).unwrap();
    let target = root.join("target.ini");
    std::fs::write(&target, "volume=0.25\n").unwrap();
    let link = private.join("settings.ini");
    symlink(&target, &link).unwrap();
    assert!(!settings_symlink_is_foreign(&link).unwrap());

    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::MetadataExt;

        let system_link = Path::new("/proc/self/exe");
        let system_dir = Path::new("/proc/self");
        if let (Ok(link_metadata), Ok(directory_metadata)) = (
            std::fs::symlink_metadata(system_link),
            std::fs::metadata(system_dir),
        ) && link_metadata.is_symlink()
            && link_metadata.uid() != directory_metadata.uid()
        {
            assert!(settings_symlink_is_foreign(system_link).unwrap());
        }
    }
    std::fs::remove_dir_all(&root).unwrap();
}

// The guard must compare a link's owner with this process's effective user,
// not with the settings directory's owner: a directory owned by another
// account is writable by that account even when its mode is 0755, so a link
// it planted is not owner-intended. The `/proc/1` pair models that shape on
// Linux, where the link and its directory are both root-owned while this test
// runs as an ordinary user. Skipped when `/proc/1` is not readable or when the
// test itself runs as root.
#[cfg(target_os = "linux")]
#[test]
fn a_settings_symlink_owned_by_a_foreign_directory_owner_is_still_foreign() {
    use std::os::unix::fs::MetadataExt;

    let link = Path::new("/proc/1/exe");
    let directory = Path::new("/proc/1");
    let (Ok(link_metadata), Ok(directory_metadata)) = (
        std::fs::symlink_metadata(link),
        std::fs::metadata(directory),
    ) else {
        return;
    };
    if !link_metadata.is_symlink()
        || link_metadata.uid() == rustix::process::geteuid().as_raw()
        || link_metadata.uid() != directory_metadata.uid()
    {
        return;
    }

    assert!(settings_symlink_is_foreign(link).unwrap());
}

// The production directory guard applies the owner rule to real metadata:
// `/proc/1` is the kernel's root-owned process directory, foreign to an
// ordinary test user and carrying no group or other write bit, so the old
// mode-only rule called it private. Skipped where `/proc/1` is unavailable or
// this test runs as root.
#[cfg(unix)]
#[test]
fn settings_directory_is_private_refuses_a_directory_owned_by_another_account() {
    use std::os::unix::fs::MetadataExt;

    let directory = Path::new("/proc/1");
    let Ok(metadata) = std::fs::metadata(directory) else {
        return;
    };
    if metadata.uid() == rustix::process::geteuid().as_raw()
        || metadata.mode() & 0o022 != 0
        || !metadata.is_dir()
    {
        return;
    }

    assert!(!settings_directory_is_private(directory).unwrap());
}

// The final directory can be private and owned by this account while the
// path to it runs through an ancestor another account can write. Such an
// account can replace the next component with a link to a directory of its
// choosing, so the save must refuse the path even though the link's target
// itself looks private.
#[cfg(unix)]
#[test]
fn file_store_refuses_a_settings_path_through_a_group_writable_ancestor() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let root = temporary_root("ancestor-link");
    let private = root.join("private");
    let shared = root.join("shared");
    std::fs::create_dir_all(&private).unwrap();
    std::fs::create_dir_all(&shared).unwrap();
    for (directory, mode) in [(&private, 0o700), (&shared, 0o775)] {
        let mut permissions = std::fs::metadata(directory).unwrap().permissions();
        permissions.set_mode(mode);
        std::fs::set_permissions(directory, permissions).unwrap();
    }
    std::fs::write(private.join("settings.ini"), "volume=0.9\n").unwrap();
    let link = shared.join("config");
    symlink(&private, &link).unwrap();
    let path = link.join("settings.ini");

    FileStore::at(path.clone()).save(&varied_settings());

    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "volume=0.9\n",
        "a save through a writable ancestor must leave the target alone"
    );
    assert_eq!(FileStore::at(path).load(), None);
    std::fs::remove_dir_all(&root).unwrap();
}

// A link this account owns can still point into a directory another account
// can write. That account can plant the target, or a link to the private file
// it wants overwritten, so the save must refuse to follow the link out of the
// private tree; the load must refuse it too. Before the target-directory
// check, the save canonicalized through the planted link and replaced the
// private target with the settings text.
#[cfg(unix)]
#[test]
fn file_store_refuses_a_settings_link_into_a_group_writable_target_directory() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let root = temporary_root("unsafe-target-dir");
    let private = root.join("config");
    let shared = root.join("shared");
    let victim = root.join("victim");
    for directory in [&private, &victim] {
        std::fs::create_dir_all(directory).unwrap();
        let mut permissions = std::fs::metadata(directory).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(directory, permissions).unwrap();
    }
    std::fs::create_dir_all(&shared).unwrap();
    let mut permissions = std::fs::metadata(&shared).unwrap().permissions();
    permissions.set_mode(0o775);
    std::fs::set_permissions(&shared, permissions).unwrap();

    let target = victim.join("settings.ini");
    std::fs::write(&target, "volume=0.9\n").unwrap();
    let planted = shared.join("settings.ini");
    symlink(&target, &planted).unwrap();
    let path = private.join("settings.ini");
    symlink(&planted, &path).unwrap();

    let store = FileStore::at(path.clone());
    let mut settings = varied_settings();
    settings.set_music_kit_user_token(Some("x.y.z".to_string()));
    store.save(&settings);

    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "volume=0.9\n",
        "a save through a writable target directory must leave the target alone"
    );
    assert!(
        std::fs::symlink_metadata(&path).unwrap().is_symlink(),
        "the refused save must leave the owner's link in place"
    );
    assert_eq!(FileStore::at(path).load(), None);
    std::fs::remove_dir_all(&root).unwrap();
}

// A symlink may name its target relative to its own directory rather than to
// the process's current directory. The target-directory guard must resolve
// every relative hop against the link that names it: a chain that leaves the
// private tree through a group-writable directory is refused at that hop, not
// resolved against the cwd and followed past it.
#[cfg(unix)]
#[test]
fn settings_link_target_directory_if_unsafe_resolves_relative_link_targets() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let root = temporary_root("relative-link-chain");
    let private = root.join("config");
    let middle = root.join("middle");
    let shared = root.join("shared");
    for directory in [&private, &middle] {
        std::fs::create_dir_all(directory).unwrap();
        let mut permissions = std::fs::metadata(directory).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(directory, permissions).unwrap();
    }
    std::fs::create_dir_all(&shared).unwrap();
    let mut permissions = std::fs::metadata(&shared).unwrap().permissions();
    permissions.set_mode(0o775);
    std::fs::set_permissions(&shared, permissions).unwrap();
    std::fs::write(shared.join("settings.ini"), "volume=0.9\n").unwrap();

    // The outer link is relative to `config`, the inner one to `middle`.
    symlink("../shared/settings.ini", middle.join("settings.ini")).unwrap();
    let path = private.join("settings.ini");
    symlink("../middle/settings.ini", &path).unwrap();

    let unsafe_directory = settings_link_target_directory_if_unsafe(&path)
        .expect("the relative chain resolves")
        .expect("the chain leaves the private tree through the shared directory");
    assert_eq!(
        std::fs::canonicalize(unsafe_directory).unwrap(),
        std::fs::canonicalize(&shared).unwrap(),
        "a relative target must be resolved against its own link's directory"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A chain longer than the guard's hop cap must be refused instead of walked
// forever. Every link here is owned by this account and resolves inside the
// private directory, and the chain ends at a regular file, so the only reason
// to reject it is the cap itself: without the cap the walk would reach the
// file and answer `None`.
#[cfg(unix)]
#[test]
fn settings_link_target_directory_if_unsafe_refuses_a_chain_past_the_hop_cap() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    const LINKS: usize = 100;

    let root = temporary_root("too-many-link-hops");
    let config = root.join("config");
    std::fs::create_dir_all(&config).unwrap();
    let mut permissions = std::fs::metadata(&config).unwrap().permissions();
    permissions.set_mode(0o700);
    std::fs::set_permissions(&config, permissions).unwrap();
    std::fs::write(config.join("settings.ini"), "volume=0.9\n").unwrap();
    for index in 0..LINKS {
        let target = if index + 1 == LINKS {
            "settings.ini".to_string()
        } else {
            format!("link{}", index + 1)
        };
        symlink(target, config.join(format!("link{index}"))).unwrap();
    }

    let error = settings_link_target_directory_if_unsafe(&config.join("link0"))
        .expect_err("a chain past the hop cap must be refused");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    assert!(
        error.to_string().contains("too many symbolic links"),
        "the refusal must name the hop cap, got {error}"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A link its owner created on purpose is followed when every component is
// safe, including a directory link, which the ancestor walk must not reject.
#[cfg(unix)]
#[test]
fn an_owner_created_directory_link_in_a_private_tree_is_still_private() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let root = temporary_root("owner-dir-link");
    let config = root.join("config");
    let dotfiles = root.join("dotfiles");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::create_dir_all(&dotfiles).unwrap();
    let mut permissions = std::fs::metadata(&config).unwrap().permissions();
    permissions.set_mode(0o700);
    std::fs::set_permissions(&config, permissions).unwrap();
    let mut permissions = std::fs::metadata(&dotfiles).unwrap().permissions();
    permissions.set_mode(0o700);
    std::fs::set_permissions(&dotfiles, permissions).unwrap();
    let link = config.join("nostalgia");
    symlink(&dotfiles, &link).unwrap();

    assert!(settings_directory_is_private(&link).unwrap());
    std::fs::remove_dir_all(&root).unwrap();
}

// The directory privacy rule needs both properties: no group or other write
// bit, and an owner that is this process's effective user. A foreign-owned
// 0755 directory has no write bit for group or other, yet its owner can plant
// or replace the token-bearing settings file inside it, so it must not be
// treated as private.
#[cfg(unix)]
#[test]
fn directory_privacy_requires_the_effective_owner_and_no_group_or_other_write() {
    assert!(directory_is_private(true, 0o700, 1000, 1000));
    assert!(directory_is_private(true, 0o755, 1000, 1000));
    assert!(!directory_is_private(true, 0o700, 1001, 1000));
    assert!(!directory_is_private(true, 0o770, 1000, 1000));
    assert!(!directory_is_private(true, 0o702, 1000, 1000));
    assert!(!directory_is_private(false, 0o700, 1000, 1000));
}

// The foreign-link guard must not reject the supported case: a settings file
// symlinked by its owner in a private directory still saves through to the
// target it names.
#[cfg(unix)]
#[test]
fn file_store_still_saves_through_a_symlink_its_owner_created() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let root = temporary_root("owned-symlink");
    let private = root.join("config");
    std::fs::create_dir_all(&private).unwrap();
    let mut permissions = std::fs::metadata(&private).unwrap().permissions();
    permissions.set_mode(0o700);
    std::fs::set_permissions(&private, permissions).unwrap();
    let target = root.join("real.ini");
    std::fs::write(&target, "volume=0.25\n").unwrap();
    let path = private.join("settings.ini");
    symlink(&target, &path).unwrap();
    let store = FileStore::at(path.clone());

    let mut settings = varied_settings();
    settings.set_music_kit_user_token(Some("x.y.z".to_string()));
    store.save(&settings);

    assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
    assert_eq!(store.load(), Some(settings));
    std::fs::remove_dir_all(&root).unwrap();
}

// Through the store: when the temp file cannot be staged (here because the
// directory is read-only), an existing settings file must stay untouched
// rather than being rewritten in place.
#[cfg(unix)]
#[test]
fn file_store_keeps_the_previous_file_when_the_replacement_cannot_be_staged() {
    use std::os::unix::fs::PermissionsExt;

    let root = temporary_root("read-only-dir");
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("settings.ini");
    std::fs::write(&path, "volume=0.25\n").unwrap();
    let set_mode = |mode: u32| {
        let mut permissions = std::fs::metadata(&root).unwrap().permissions();
        permissions.set_mode(mode);
        std::fs::set_permissions(&root, permissions).unwrap();
    };
    set_mode(0o555);
    if std::fs::write(root.join("probe"), b"").is_ok() {
        // Elevated privileges ignore the directory mode; nothing to test.
        std::fs::remove_file(root.join("probe")).ok();
        set_mode(0o755);
        std::fs::remove_dir_all(&root).unwrap();
        return;
    }

    let store = FileStore::at(path.clone());
    store.save(&varied_settings());

    set_mode(0o755);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "volume=0.25\n");
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
    std::fs::remove_dir_all(&root).unwrap();
}

fn age_file(path: &Path, seconds: u64) {
    let file = std::fs::File::options().write(true).open(path).unwrap();
    file.set_modified(SystemTime::now() - Duration::from_secs(seconds))
        .unwrap();
}

// A save killed between staging and rename leaves its hidden sibling
// behind. The next load sweeps that debris once it is old enough, while
// leaving a fresh temp alone because it may belong to a save in progress.
#[test]
fn file_store_sweeps_a_stale_temp_file_left_by_a_killed_save() {
    let root = temporary_root("stale-temp");
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("settings.ini");
    std::fs::write(&path, "volume=0.25\n").unwrap();
    let stale = root.join(".settings.ini.tmp-999-0");
    std::fs::write(&stale, "volume=0.9\nre").unwrap();
    age_file(&stale, 1200);
    let fresh = root.join(".settings.ini.tmp-999-1");
    std::fs::write(&fresh, "volume=0.9\n").unwrap();

    let store = FileStore::at(path);
    assert_eq!(store.load(), Some(Settings::from_text("volume=0.25\n")));

    assert!(!stale.exists());
    assert!(fresh.exists());
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 2);
    std::fs::remove_dir_all(&root).unwrap();
}

// A killed save through a symlink leaves its temp beside the link's
// target, so a load through the link must sweep there.
#[cfg(unix)]
#[test]
fn the_sweep_follows_a_symlink_to_the_targets_directory() {
    use std::os::unix::fs::PermissionsExt;

    let root = temporary_root("symlink-sweep");
    let target_dir = root.join("dotfiles");
    let link_dir = root.join("config");
    std::fs::create_dir_all(&target_dir).unwrap();
    std::fs::create_dir_all(&link_dir).unwrap();
    // The target directory is part of the private tree the save follows, so
    // it must be owner-only like the link's own directory.
    let mut permissions = std::fs::metadata(&target_dir).unwrap().permissions();
    permissions.set_mode(0o700);
    std::fs::set_permissions(&target_dir, permissions).unwrap();
    let mut permissions = std::fs::metadata(&link_dir).unwrap().permissions();
    permissions.set_mode(0o700);
    std::fs::set_permissions(&link_dir, permissions).unwrap();
    let target = target_dir.join("nostalgia.ini");
    std::fs::write(&target, "volume=0.25\n").unwrap();
    let link = link_dir.join("settings.ini");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let stale = target_dir.join(".nostalgia.ini.tmp-999-0");
    std::fs::write(&stale, "volume=0.9\nre").unwrap();
    age_file(&stale, 1200);
    let fresh = target_dir.join(".nostalgia.ini.tmp-999-1");
    std::fs::write(&fresh, "x").unwrap();

    let store = FileStore::at(link);
    assert_eq!(store.load(), Some(Settings::from_text("volume=0.25\n")));

    assert!(!stale.exists());
    assert!(fresh.exists());
    std::fs::remove_dir_all(&root).unwrap();
}

// `NOSTALGIA_SETTINGS_PATH=settings.ini` has an empty parent: the sibling
// temp lives in the current directory, so the sweep must look there too.
#[test]
fn the_sweep_covers_a_bare_file_name_in_the_current_directory() {
    let root = temporary_root("bare-sweep-cwd");
    with_current_directory(&root, || {
        let name = format!("nostalgia-bare-{}.ini", std::process::id());
        let stale = PathBuf::from(format!(".{name}.tmp-999-0"));
        let fresh = PathBuf::from(format!(".{name}.tmp-999-1"));
        std::fs::write(&stale, "x").unwrap();
        age_file(&stale, 1200);
        std::fs::write(&fresh, "x").unwrap();

        sweep_stale_temporaries(Path::new(&name));

        let stale_gone = !stale.exists();
        let fresh_kept = fresh.exists();
        std::fs::remove_file(&stale).ok();
        std::fs::remove_file(&fresh).ok();
        assert!(stale_gone);
        assert!(fresh_kept);
    });
    std::fs::remove_dir_all(&root).unwrap();
}

// A parent that is an existing regular file cannot be turned into a
// directory, so the creation attempt is reported and the file it blocked
// is left untouched.
#[test]
fn file_store_recovers_when_the_settings_directory_cannot_be_created() {
    let root = temporary_root("failed-parent");
    std::fs::create_dir_all(&root).unwrap();
    let parent = root.join("blocked");
    std::fs::write(&parent, "not a directory").unwrap();
    let path = parent.join("settings.ini");
    let store = FileStore::at(path.clone());

    store.save(&varied_settings());

    assert!(!path.exists());
    assert_eq!(std::fs::read_to_string(&parent).unwrap(), "not a directory");
    assert_eq!(store.load(), None);
    std::fs::remove_dir_all(&root).unwrap();
}

// The last-played URL is one of the fields a save merges with the file, like
// volume and balance: one store records a URL while the other leaves it alone,
// and the other's later save must keep it.
#[test]
fn a_save_keeps_a_last_play_url_another_store_changed_since_this_store_loaded() {
    let root = temporary_root("two-players-last-play-url");
    std::fs::create_dir_all(&root).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&root).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(&root, permissions).unwrap();
    }
    let path = root.join("settings.ini");

    FileStore::at(path.clone()).save(&Settings::from_text("volume=0.25\nbalance=0.0\n"));

    let first = FileStore::at(path.clone());
    let second = FileStore::at(path.clone());
    let first_base = first.load().expect("the seeded file is readable");
    let second_base = second.load().expect("the seeded file is readable");
    assert_eq!(first_base, second_base);

    let url = "https://example.test/radio";
    let mut from_first = first_base.clone();
    from_first.set_last_play_url(Some(url.to_string()));
    first.save(&from_first);

    let mut from_second = second_base.clone();
    from_second.balance = 0.6;
    second.save(&from_second);

    let saved = FileStore::at(path)
        .load()
        .expect("the merged file is readable");
    assert_eq!(saved.last_play_url(), Some(url));
    assert_eq!(saved.balance, 0.6);

    std::fs::remove_dir_all(&root).unwrap();
}

// A save renders its snapshot once for the size check and, when nothing
// merges, a second time for the merged text it writes. The steady state — the
// file still holds this process's own last save — has nothing to merge, so the
// second render would repeat the first exactly; the save reuses it instead.
// Counting the renders proves the large-snapshot save stopped encoding twice.
#[test]
fn a_save_with_nothing_to_merge_renders_the_snapshot_once() {
    let root = temporary_root("one-render");
    let path = root.join("settings.ini");
    let store = FileStore::at(path.clone());
    let settings = Settings::from_text("volume=0.25\nbalance=0.0\n");

    store.save(&settings);
    let before = crate::settings::text::render_count();
    store.save(&settings);
    let rendered = crate::settings::text::render_count() - before;
    assert_eq!(rendered, 1);

    // The reused text is the same snapshot the first save wrote.
    assert_eq!(FileStore::at(path).load(), Some(settings));

    std::fs::remove_dir_all(&root).unwrap();
}

// A save whose file still holds this store's own last published text has
// nothing another player changed to merge, so it skips the parse-and-merge
// work entirely. Counting the merges proves the second save took that path.
#[test]
fn a_save_whose_file_still_holds_this_stores_write_skips_the_merge() {
    let root = temporary_root("skip-merge");
    let path = root.join("settings.ini");
    let store = FileStore::at(path.clone());
    let mut settings = Settings::from_text("volume=0.25\nbalance=0.0\n");

    store.save(&settings);
    let before = super::merge_count();
    settings.volume = 0.5;
    store.save(&settings);

    assert_eq!(
        super::merge_count(),
        before,
        "an unchanged file must skip the merge"
    );
    assert_eq!(
        FileStore::at(path)
            .load()
            .expect("the saved file is readable")
            .volume,
        0.5
    );

    std::fs::remove_dir_all(&root).unwrap();
}

// The skip is only for a file this store itself last wrote: after another
// store rewrites it, the next save parses and merges again, keeping both
// players' changes.
#[test]
fn a_save_after_another_store_rewrote_the_file_merges_again() {
    let root = temporary_root("merge-after-other-write");
    let path = root.join("settings.ini");
    let first = FileStore::at(path.clone());
    let second = FileStore::at(path.clone());
    let mut one = Settings::from_text("volume=0.25\nbalance=0.0\n");
    first.save(&one);

    let mut two = second.load().expect("the first save is readable");
    two.balance = 0.6;
    second.save(&two);

    let before = super::merge_count();
    one.volume = 0.9;
    first.save(&one);

    assert_eq!(
        super::merge_count(),
        before + 1,
        "a rewritten file must be merged"
    );
    let saved = FileStore::at(path)
        .load()
        .expect("the merged file is readable");
    assert_eq!(saved.volume, 0.9);
    assert_eq!(saved.balance, 0.6);

    std::fs::remove_dir_all(&root).unwrap();
}

// The reuse must not swallow a real merge: when the file holds another store's
// newer value, the merged snapshot differs from this one and is rendered for
// writing, so both the first and the merged render happen.
#[test]
fn a_save_that_merges_another_store_renders_the_merged_snapshot() {
    let root = temporary_root("merge-renders");
    let path = root.join("settings.ini");
    FileStore::at(path.clone()).save(&Settings::from_text("volume=0.25\nbalance=0.0\n"));

    let first = FileStore::at(path.clone());
    let second = FileStore::at(path.clone());
    let first_base = first.load().expect("the seeded file is readable");
    let second_base = second.load().expect("the seeded file is readable");

    let mut from_first = first_base.clone();
    from_first.volume = 0.9;
    first.save(&from_first);

    // The second store still holds its load-time snapshot, so its save merges
    // the first store's volume and renders the merged snapshot in full.
    let mut from_second = second_base;
    from_second.balance = 0.6;
    let before = crate::settings::text::render_count();
    second.save(&from_second);
    assert_eq!(crate::settings::text::render_count() - before, 2);

    let saved = FileStore::at(path)
        .load()
        .expect("the merged file is readable");
    assert_eq!(saved.volume, 0.9);
    assert_eq!(saved.balance, 0.6);

    std::fs::remove_dir_all(&root).unwrap();
}
