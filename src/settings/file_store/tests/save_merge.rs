//! Save-time merging: two stores changing one file, a racing save, an unreadable
//! file, unknown and damaged lines, the visualization-window-size field, the
//! last-played URL field, reusing an unchanged render, skipping the merge for
//! this store's own write, reverting after a save, a merge that outgrows the
//! read cap, and the merge base through a failed directory sync.

use super::*;

// Two players can run at once against one settings file. Each saves a whole
// snapshot built from its own state, so without a merge the later save writes
// its stale copy of every setting the other player changed. With the load-time
// base, a field this process changed keeps its value and a field it left alone
// takes the file's newer value.
#[test]
fn a_save_keeps_a_setting_another_store_changed_since_this_store_loaded() {
    let root = scratch_dir("two-players");
    std::fs::create_dir_all(&root).unwrap();
    // A permissive umask leaves the test's own directory group-writable,
    // which the save refuses before it reads or writes anything.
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
    let root = scratch_dir("save-race");
    std::fs::create_dir_all(&root).unwrap();
    // A permissive umask leaves the test's own directory group-writable,
    // which the save refuses before it reads or writes anything.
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
    let root = scratch_dir("unreadable-merge");
    std::fs::create_dir_all(&root).unwrap();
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
    let root = scratch_dir("unknown-key-merge");
    std::fs::create_dir_all(&root).unwrap();
    // The save refuses a group-writable directory, so keep the test root
    // private under this host's permissive umask.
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
    let root = scratch_dir("damaged-line-merge");
    std::fs::create_dir_all(&root).unwrap();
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
    let root = scratch_dir("two-players-visualization-size");
    std::fs::create_dir_all(&root).unwrap();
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
    let root = scratch_dir("revert-to-loaded");
    std::fs::create_dir_all(&root).unwrap();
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
    let root = scratch_dir("published-before-sync-failed");
    std::fs::create_dir_all(&root).unwrap();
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

// A save merges this process's values with the file another player wrote. Both
// files can sit under MAX_SETTINGS_BYTES on their own — this process's saved
// list and the other player's bookmark list are each below it — while the merged
// snapshot carries both and no longer fits. Writing it would leave a file the
// next launch treats as unreadable, starts from defaults, and refuses to
// overwrite, so the save must refuse the merged snapshot and leave the other
// player's file byte for byte.
#[test]
fn a_merged_snapshot_over_the_cap_is_refused_and_leaves_the_file_alone() {
    let root = scratch_dir("merged-over-cap");
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("settings.ini");

    // A saved list just under the cap. The id text is arbitrary seam text; the
    // list stays inside the parser's per-line id limit.
    let long_id = "x".repeat(200);
    let huge_list = crate::settings::SavedPlaylist {
        name: "Huge".to_string(),
        song_ids: vec![long_id; 4_000],
    };
    let mut seed = Settings::default();
    seed.set_saved_playlists(vec![huge_list.clone()]);
    let seed_text = seed.to_text();
    assert!(
        seed_text.len() as u64 <= MAX_SETTINGS_BYTES,
        "the seeded snapshot must fit the cap"
    );
    FileStore::at(path.clone()).save(&seed);

    let store = FileStore::at(path.clone());
    let loaded = store.load().expect("the seeded file is readable");

    // This process renames its saved list, so the merge keeps this snapshot's
    // copy of the list rather than the file's.
    let mut mine = loaded.clone();
    mine.set_saved_playlists(vec![crate::settings::SavedPlaylist {
        name: "Mine".to_string(),
        song_ids: huge_list.song_ids.clone(),
    }]);
    let mine_text = mine.to_text();
    assert!(
        mine_text.len() as u64 <= MAX_SETTINGS_BYTES,
        "this process's snapshot must fit the cap before the merge"
    );

    // The other player's file carries a large bookmark list and no saved
    // lists; on its own it is well under the cap.
    let mut theirs = Settings::default();
    theirs.set_bookmarks(
        (0..3_000)
            .map(|index| format!("https://example.test/bookmark/{index}/{}", "y".repeat(96)))
            .collect(),
    );
    let theirs_text = theirs.to_text();
    assert!(
        theirs_text.len() as u64 <= MAX_SETTINGS_BYTES,
        "the other player's snapshot must fit the cap"
    );
    std::fs::write(&path, &theirs_text).unwrap();

    let mut writes = 0;
    store.save_with(&mine, |_path, _text| {
        writes += 1;
        crate::settings::atomic_write::WriteOutcome {
            published: true,
            result: Ok(()),
        }
    });

    assert_eq!(
        writes, 0,
        "a merged snapshot over the cap must not be published"
    );
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        theirs_text,
        "the refused save must leave the other player's file byte for byte"
    );

    std::fs::remove_dir_all(&root).unwrap();
}

// The last-played URL is one of the fields a save merges with the file, like
// volume and balance: one store records a URL while the other leaves it alone,
// and the other's later save must keep it.
#[test]
fn a_save_keeps_a_last_play_url_another_store_changed_since_this_store_loaded() {
    let root = scratch_dir("two-players-last-play-url");
    std::fs::create_dir_all(&root).unwrap();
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
    let root = scratch_dir("one-render");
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
    let root = scratch_dir("skip-merge");
    let path = root.join("settings.ini");
    let store = FileStore::at(path.clone());
    let mut settings = Settings::from_text("volume=0.25\nbalance=0.0\n");

    store.save(&settings);
    let before = super::super::merge_count();
    settings.volume = 0.5;
    store.save(&settings);

    assert_eq!(
        super::super::merge_count(),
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
    let root = scratch_dir("merge-after-other-write");
    let path = root.join("settings.ini");
    let first = FileStore::at(path.clone());
    let second = FileStore::at(path.clone());
    let mut one = Settings::from_text("volume=0.25\nbalance=0.0\n");
    first.save(&one);

    let mut two = second.load().expect("the first save is readable");
    two.balance = 0.6;
    second.save(&two);

    let before = super::super::merge_count();
    one.volume = 0.9;
    first.save(&one);

    assert_eq!(
        super::super::merge_count(),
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
    let root = scratch_dir("merge-renders");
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
