//! The Preferences panel's skin pack box: its seeded text, the checked
//! submit, the pending, failure, and restart notes, and the reply-epoch rule.

use super::*;

use super::preferences_panel_tests::write_fixture_pack;
use crate::test_support::unique_temp_path;
use crate::ui::views::{
    PREFERENCES_SKIN_FAILURE_NOTE, PREFERENCES_SKIN_LINE_BREAK_NOTE, PREFERENCES_SKIN_PENDING_NOTE,
    PREFERENCES_SKIN_RESTART_NOTE,
};

/// Drives a non-empty Preferences skin submit the way iced's runtime would:
/// the arm returns a task that checks the pack on the executor, and the one
/// reply it produces is fed back through `update`. An empty box returns no
/// task and is not driven through here.
fn submit_skin(player: &mut WinampPlayer) {
    let task = update(player, Message::PreferencesSkinSubmitted);
    let reply = futures::executor::block_on(task_output(task, "skin check"));
    let _ = update(player, reply);
}

// Opening the panel seeds the skin box from the saved path, and adopting a
// saved snapshot records the `skin=` line the box later edits.
#[test]
fn preferences_open_seeds_the_skin_box_from_the_saved_path() {
    let (mut player, _state) = test_player();
    player.adopt_saved_settings(Settings::from_text("skin=/packs/classic.wsz\n"));
    assert_eq!(player.skin_path.as_deref(), Some("/packs/classic.wsz"));

    let _ = update(&mut player, Message::TogglePreferences);
    assert_eq!(player.preferences_skin_text, "/packs/classic.wsz");
    assert!(player.preferences_skin_note.is_none());
}

// A readable pack path is accepted, stored in the next snapshot as the
// canonical absolute path the check read, and leaves the panel open with the
// restart note; a keystroke clears a stale note.
#[test]
fn preferences_skin_submit_accepts_a_readable_pack_and_saves_the_path() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    let path = write_fixture_pack("accepted");
    let text = path.to_string_lossy().into_owned();
    let canonical = path.canonicalize().unwrap().to_string_lossy().into_owned();

    let _ = update(&mut player, Message::TogglePreferences);
    let saves_before = store.snapshots().len();
    player.preferences_skin_note = Some("stale".to_string());
    let _ = update(&mut player, Message::PreferencesSkinChanged(text));
    assert!(player.preferences_skin_note.is_none());
    submit_skin(&mut player);

    assert!(player.preferences_open);
    assert_eq!(player.skin_path.as_deref(), Some(canonical.as_str()));
    assert_eq!(
        player.preferences_skin_note.as_deref(),
        Some(PREFERENCES_SKIN_RESTART_NOTE)
    );
    let snapshots = store.snapshots();
    assert_eq!(snapshots.len(), saves_before + 1);
    assert_eq!(snapshots.last().unwrap().skin(), Some(canonical.as_str()));
    std::fs::remove_file(&path).unwrap();
}

// A symlinked pick is saved under the canonical target, not the typed link:
// the saved path must still name the same pack when the next launch runs from
// another directory. The link's directory component makes the two strings
// differ even when the temp directory itself resolves through a symlink.
#[cfg(unix)]
#[test]
fn preferences_skin_submit_saves_the_canonical_path_not_the_typed_link() {
    let (mut player, _state) = test_player();
    let target = write_fixture_pack("canonical-target");
    let link = unique_temp_path("canonical-link").with_extension("wsz");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let typed = link.to_string_lossy().into_owned();
    let canonical = target
        .canonicalize()
        .unwrap()
        .to_string_lossy()
        .into_owned();

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(&mut player, Message::PreferencesSkinChanged(typed.clone()));
    submit_skin(&mut player);

    assert_ne!(typed, canonical);
    assert_eq!(player.skin_path.as_deref(), Some(canonical.as_str()));
    std::fs::remove_file(&link).unwrap();
    std::fs::remove_file(&target).unwrap();
}

// A path carrying a line break is refused before any check starts: the
// settings file stores the path on one `skin=` row, so saving a value the
// writer would flatten to a space would make the next launch read back a
// different path. The refusal keeps the previous pick and saves nothing.
#[test]
fn preferences_skin_submit_refuses_a_line_break_without_checking_the_pack() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.skin_path = Some("/packs/previous.wsz".to_string());

    let _ = update(&mut player, Message::TogglePreferences);
    for typed in ["  /packs/a\nb.wsz  ", "  /packs/a\rb.wsz  "] {
        let _ = update(
            &mut player,
            Message::PreferencesSkinChanged(typed.to_string()),
        );
        let saves_before = store.snapshots().len();
        let task = update(&mut player, Message::PreferencesSkinSubmitted);
        assert_no_task(task);
        assert!(
            player.preferences_open,
            "{typed:?} must keep the panel open"
        );
        assert_eq!(
            player.skin_path.as_deref(),
            Some("/packs/previous.wsz"),
            "{typed:?} must keep the previous pick"
        );
        assert_eq!(
            player.preferences_skin_note.as_deref(),
            Some(PREFERENCES_SKIN_LINE_BREAK_NOTE),
            "{typed:?}"
        );
        assert_eq!(
            store.snapshots().len(),
            saves_before,
            "{typed:?} must not reach the saved snapshot"
        );
        assert_eq!(player.preferences_skin_text, typed);
    }
}

// The refusal bumps the check epoch like any other submit, so a check an
// earlier submit started cannot land afterward and overwrite the `Use one
// line` note with its restart note (or save its own path).
#[test]
fn a_line_break_refusal_supersedes_a_pending_skin_check() {
    let (mut player, _state) = test_player();
    let path = write_fixture_pack("line-break-supersede");
    let text = path.to_string_lossy().into_owned();
    player.skin_path = Some("/packs/previous.wsz".to_string());

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(&mut player, Message::PreferencesSkinChanged(text));
    let stale = update(&mut player, Message::PreferencesSkinSubmitted);
    let _ = update(
        &mut player,
        Message::PreferencesSkinChanged("/packs/a\nb.wsz".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesSkinSubmitted);

    let stale_reply = futures::executor::block_on(task_output(stale, "stale skin check"));
    let _ = update(&mut player, stale_reply);

    assert_eq!(player.skin_path.as_deref(), Some("/packs/previous.wsz"));
    assert_eq!(
        player.preferences_skin_note.as_deref(),
        Some(PREFERENCES_SKIN_LINE_BREAK_NOTE)
    );
    std::fs::remove_file(&path).unwrap();
}

// The pack is read by the submitted task, not inside `update`: a pack deleted
// after the submit but before the task runs is reported as a failure and the
// previous pick is kept. A synchronous check would already have saved the path
// before the deletion.
#[test]
fn a_skin_check_does_not_block_the_update_thread() {
    let (mut player, _state) = test_player();
    player.skin_path = Some("/packs/previous.wsz".to_string());
    let path = write_fixture_pack("deferred");
    let text = path.to_string_lossy().into_owned();

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(&mut player, Message::PreferencesSkinChanged(text));
    let task = update(&mut player, Message::PreferencesSkinSubmitted);

    assert_eq!(player.skin_path.as_deref(), Some("/packs/previous.wsz"));
    assert_eq!(
        player.preferences_skin_note.as_deref(),
        Some(PREFERENCES_SKIN_PENDING_NOTE)
    );

    std::fs::remove_file(&path).unwrap();
    let reply = futures::executor::block_on(task_output(task, "skin check"));
    let _ = update(&mut player, reply);

    assert_eq!(player.skin_path.as_deref(), Some("/packs/previous.wsz"));
    let note = player.preferences_skin_note.as_deref().unwrap();
    assert!(note.contains(PREFERENCES_SKIN_FAILURE_NOTE), "{note}");
    assert!(note.contains("could not read"), "{note}");
}

// A pack read on a wedged filesystem never returns. The check must report
// that at the bound and keep the previous pick, instead of leaving the row on
// `Checking the skin pack` and holding an executor worker forever.
#[test]
fn a_skin_check_that_does_not_finish_is_reported_and_keeps_the_previous_pick() {
    let (mut player, _state) = test_player();
    player.skin_path = Some("/packs/previous.wsz".to_string());
    let path = write_fixture_pack("slow");
    let typed = path.to_string_lossy().into_owned();

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(&mut player, Message::PreferencesSkinChanged(typed.clone()));
    let (release, held) = std::sync::mpsc::channel::<()>();
    let task = crate::ui::handlers::preferences::preferences_skin_submitted_with(
        &mut player,
        std::time::Duration::from_millis(50),
        move |_canonical| {
            let _ = held.recv();
            crate::skin::load_file(std::path::Path::new("/nonexistent/released.wsz")).map(|_| ())
        },
    );
    assert_eq!(
        player.preferences_skin_note.as_deref(),
        Some(PREFERENCES_SKIN_PENDING_NOTE)
    );

    let reply = futures::executor::block_on(task_output(task, "hung skin check"));
    drop(release);
    let _ = update(&mut player, reply);

    assert_eq!(player.skin_path.as_deref(), Some("/packs/previous.wsz"));
    let note = player.preferences_skin_note.as_deref().unwrap();
    assert!(note.contains(PREFERENCES_SKIN_FAILURE_NOTE), "{note}");
    assert!(note.contains("did not finish within"), "{note}");
    assert!(note.contains(&typed), "{note}");
    std::fs::remove_file(&path).unwrap();
}

// A late reply from a check a newer submit superseded changes neither the
// saved path nor the note, even though its own pack was readable.
#[test]
fn a_superseded_skin_check_cannot_overwrite_a_newer_pick() {
    let (mut player, _state) = test_player();
    let first = write_fixture_pack("first");
    let second = write_fixture_pack("second");
    let first_text = first.to_string_lossy().into_owned();
    let second_text = second.to_string_lossy().into_owned();
    let second_canonical = second
        .canonicalize()
        .unwrap()
        .to_string_lossy()
        .into_owned();

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesSkinChanged(first_text.clone()),
    );
    let stale = update(&mut player, Message::PreferencesSkinSubmitted);
    let _ = update(
        &mut player,
        Message::PreferencesSkinChanged(second_text.clone()),
    );
    submit_skin(&mut player);
    assert_eq!(player.skin_path.as_deref(), Some(second_canonical.as_str()));

    let stale_reply = futures::executor::block_on(task_output(stale, "stale skin check"));
    let _ = update(&mut player, stale_reply);

    assert_eq!(player.skin_path.as_deref(), Some(second_canonical.as_str()));
    assert_eq!(
        player.preferences_skin_note.as_deref(),
        Some(PREFERENCES_SKIN_RESTART_NOTE)
    );
    std::fs::remove_file(&first).unwrap();
    std::fs::remove_file(&second).unwrap();
}

// A missing pack keeps the previous pick and the panel open, with a note
// naming the path and the read failure; nothing new is saved.
#[test]
fn preferences_skin_submit_rejects_a_missing_pack_and_keeps_the_previous_path() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.skin_path = Some("/packs/previous.wsz".to_string());
    let missing = unique_temp_path("missing").with_extension("wsz");
    let _ = std::fs::remove_file(&missing);

    let _ = update(&mut player, Message::TogglePreferences);
    let saves_before = store.snapshots().len();
    let _ = update(
        &mut player,
        Message::PreferencesSkinChanged(missing.to_string_lossy().into_owned()),
    );
    submit_skin(&mut player);

    assert!(player.preferences_open);
    assert_eq!(player.skin_path.as_deref(), Some("/packs/previous.wsz"));
    let note = player.preferences_skin_note.as_deref().unwrap();
    assert!(note.contains(PREFERENCES_SKIN_FAILURE_NOTE), "{note}");
    assert!(note.contains(&missing.display().to_string()), "{note}");
    assert!(note.contains("could not read"), "{note}");
    assert_eq!(store.snapshots().len(), saves_before);
}

// An empty box clears the saved pack, which drops the `skin=` line from the
// next snapshot, and shows the restart note.
#[test]
fn preferences_skin_submit_clears_the_saved_path_from_an_empty_box() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.skin_path = Some("/packs/classic.wsz".to_string());

    let _ = update(&mut player, Message::TogglePreferences);
    let _ = update(
        &mut player,
        Message::PreferencesSkinChanged("   ".to_string()),
    );
    let _ = update(&mut player, Message::PreferencesSkinSubmitted);

    assert!(player.preferences_open);
    assert_eq!(player.skin_path, None);
    assert_eq!(
        player.preferences_skin_note.as_deref(),
        Some(PREFERENCES_SKIN_RESTART_NOTE)
    );
    assert_eq!(store.snapshots().last().unwrap().skin(), None);
}
