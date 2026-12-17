//! Reading guards: an unreadable file, a file over the read cap, a FIFO, and a
//! non-regular path are refused; a missing file is a normal first run.

use super::*;

// A store over a settings file holding `volume=0.25` whose first load failed
// with a permission error, so it must refuse every later save.
fn store_after_failed_read(label: &str) -> (PathBuf, PathBuf, FileStore) {
    let root = scratch_dir(label);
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
    let root = scratch_dir("oversized");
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
    let root = scratch_dir("oversized-save");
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
// rustix provides `mkfifoat` only off Apple platforms (its own gate is
// `not(apple)`), so this case runs wherever the seam exists.
#[cfg(all(unix, not(target_vendor = "apple")))]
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
    let root = scratch_dir("fifo-open");
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("settings.ini");
    // `mkfifo(1)`: rustix's `mkfifoat` is Linux-only and std's `mkfifo` is
    // still unstable, so the FIFO is made through the command both platforms ship.
    let status = std::process::Command::new("mkfifo")
        .arg(&path)
        .status()
        .unwrap();
    assert!(status.success(), "mkfifo should have created the FIFO");
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "settings::file_store::tests::read_guards::a_fifo_settings_path_does_not_wait_for_a_writer",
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
    let root = scratch_dir("missing-first-save");
    let path = root.join("settings.ini");
    let store = FileStore::at(path.clone());

    assert_eq!(store.load(), None);

    let settings = varied_settings();
    store.save(&settings);

    assert_eq!(store.load(), Some(settings));

    std::fs::remove_dir_all(&root).unwrap();
}

// The load's filesystem calls cannot be cancelled, so a wedged mount can hold
// one forever on the startup thread. The bound returns to the caller with the
// defaults while the helper stays inside its read; the failed load is recorded
// like an unreadable file, so the still-unknown file is never overwritten with
// defaults. The reader is injected to block without a real wedged mount.
#[test]
fn a_settings_load_that_stalls_is_bounded_and_leaves_the_file_alone() {
    let root = scratch_dir("stalled-load");
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("settings.ini");
    std::fs::write(&path, "volume=0.25\n").unwrap();
    let store = FileStore::at(path.clone());

    let (release, blocked) = std::sync::mpsc::channel::<()>();
    let (entered, reading) = std::sync::mpsc::channel::<()>();
    let (finished, done) = std::sync::mpsc::channel::<()>();
    let loaded = store.load_within(Duration::from_secs(1), move |_| {
        let _ = entered.send(());
        let _ = blocked.recv();
        let _ = finished.send(());
        Ok(b"volume=0.9\n".to_vec())
    });

    assert_eq!(
        loaded, None,
        "a load still blocked at the bound must give up"
    );
    reading
        .recv_timeout(Duration::from_secs(5))
        .expect("the load helper must reach the read");
    assert!(
        store.read_failed.load(std::sync::atomic::Ordering::Relaxed),
        "a timed-out load must record the file's values as unknown"
    );

    store.save(&varied_settings());
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "volume=0.25\n",
        "the refused save must leave the stalled file's bytes intact"
    );

    release.send(()).unwrap();
    done.recv_timeout(Duration::from_secs(5))
        .expect("the released helper should finish");
    std::fs::remove_dir_all(&root).unwrap();
}

// A settings file another account owns can carry a `music_kit_user_token=` or
// `skin=` this account never chose: a legacy group-writable settings
// directory let that account create the file before the directory was
// tightened, and a file it made owner-only has no group or world bit for the
// mode check to drop. The load compares the opened file's owner with the
// reader's effective user and refuses a mismatch; the same file still reads
// when the reader is its owner. A test cannot chown a scratch file on a
// shared host, so the reader's uid is injected.
#[cfg(unix)]
#[test]
fn a_settings_file_owned_by_another_account_is_refused() {
    use std::os::unix::fs::MetadataExt;

    let root = scratch_dir("foreign-settings-owner");
    let path = root.join("settings.ini");
    std::fs::write(&path, "volume=0.25\n").unwrap();
    let owner = std::fs::metadata(&path).unwrap().uid();

    assert_eq!(
        read_settings_file_with(&path, owner).unwrap(),
        b"volume=0.25\n",
        "the owner's own file must still read"
    );

    let error = read_settings_file_with(&path, owner.wrapping_add(1))
        .expect_err("a file owned by another account must be refused");
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    assert!(
        error.to_string().contains("owned by another account"),
        "the refusal names the foreign owner, got: {error}"
    );

    std::fs::remove_dir_all(&root).unwrap();
}

// A load helper that unwinds inside the filesystem work never sends a result,
// so the caller must not wait out the bound: it records the file's values as
// unknown and returns with the defaults, leaving the file for a later launch
// instead of replacing it with a snapshot it never saw.
#[test]
fn a_load_that_ends_without_a_result_records_a_failed_read_and_leaves_the_file_alone() {
    let root = scratch_dir("load-without-result");
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("settings.ini");
    std::fs::write(&path, "volume=0.25\n").unwrap();
    let store = FileStore::at(path.clone());

    let loaded = store.load_within(Duration::from_secs(5), |_| {
        panic!("the settings load ends without a result")
    });

    assert_eq!(
        loaded, None,
        "a helper that ends without a result must not yield a snapshot"
    );
    assert!(
        store.read_failed.load(std::sync::atomic::Ordering::Relaxed),
        "a load without a result must record the file's values as unknown"
    );

    store.save(&varied_settings());
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "volume=0.25\n",
        "the refused save must leave the unread file's bytes intact"
    );

    std::fs::remove_dir_all(&root).unwrap();
}
