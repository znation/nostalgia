//! The Preferences panel's output-device list: the enumeration on open, the
//! `Refresh` button's re-list, the failure and pending notes, and the
//! reply-epoch rule that keeps a superseded enumeration from replacing a newer
//! list.

use super::*;

use crate::ui::views::{
    PREFERENCES_DEVICE_FAILURE_NOTE, PREFERENCES_DEVICE_LIST_PENDING_NOTE,
    PREFERENCES_DEVICE_PENDING_NOTE,
};

/// Presses the Preferences panel's `Refresh` button and drives its device
/// enumeration the way iced's runtime would: the press returns a task, its one
/// reply is fed back through `update`, and the row then carries the backend's
/// list or failure.
fn refresh_devices(player: &mut WinampPlayer) {
    let task = update(player, Message::RefreshPreferencesDevices);
    for reply in task_outputs(task, "device refresh") {
        let _ = update(player, reply);
    }
}

/// Drives a Preferences device pick the way iced's runtime would: the arm
/// returns a task that calls the backend on the executor, and the one reply it
/// produces is fed back through `update`, so the saved device and row note are
/// applied exactly as in the app.
pub(super) fn pick_device(player: &mut WinampPlayer, name: &str) {
    let task = update(player, Message::PreferencesDevicePicked(name.to_string()));
    let reply = futures::executor::block_on(task_output(task, "device pick"));
    let _ = update(player, reply);
}

// Opening the panel fills the device row from the backend's list; a named
// pick forwards to the backend and becomes the saved value, a Default pick
// clears it, and picking the current device changes nothing.
#[test]
fn preferences_lists_devices_and_a_pick_is_forwarded_and_saved() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string(), "Headphones".to_string()]);
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    open_preferences(&mut player);
    assert_eq!(
        player.preferences_devices,
        vec!["Speakers".to_string(), "Headphones".to_string()]
    );
    assert!(player.preferences_device_note.is_none());

    pick_device(&mut player, "Headphones");
    assert_eq!(player.audio_device.as_deref(), Some("Headphones"));
    assert!(player.preferences_device_note.is_none());
    assert_eq!(
        recording.calls(),
        vec![AudioCall::SetDevice("Headphones".to_string())]
    );
    assert!(
        store
            .snapshots()
            .iter()
            .any(|saved| saved.audio_device() == Some("Headphones")),
        "the pick must reach the settings snapshot"
    );

    assert_message_schedules_no_work(
        &mut player,
        Message::PreferencesDevicePicked("Headphones".to_string()),
    );
    assert_eq!(
        recording.calls().len(),
        1,
        "picking the current device must not forward again"
    );

    pick_device(&mut player, "");
    assert_eq!(player.audio_device, None);
    assert_eq!(
        recording.calls(),
        vec![
            AudioCall::SetDevice("Headphones".to_string()),
            AudioCall::SetDevice(String::new()),
        ],
        "the Default pick must clear the saved device"
    );
}

// A backend whose device enumeration fails opens the panel with an empty row
// and a note naming the failure, rather than keeping a stale list or showing
// an unexplained empty row.
#[test]
fn toggle_preferences_reports_a_failed_device_enumeration() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices_error("the host refused enumeration");
    player.preferences_devices = vec!["Stale".to_string()];

    open_preferences(&mut player);

    assert!(player.preferences_open);
    assert!(
        player.preferences_devices.is_empty(),
        "a failed enumeration must clear the previous list"
    );
    let expected = format!("{PREFERENCES_DEVICE_FAILURE_NOTE}: the host refused enumeration");
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(expected.as_str())
    );
}

// A refresh re-lists the backend's devices in place: it replaces the row,
// picks up a device added since the panel opened, and leaves the saved device,
// the panel's other rows, and the settings snapshot alone. It requests no
// device switch.
#[test]
fn refresh_preferences_devices_replaces_the_row_without_touching_the_saved_pick() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string()]);
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.audio_device = Some("Speakers".to_string());
    open_preferences(&mut player);
    let saved_before = store.snapshots().len();
    let fade_before = player.preferences_fade_text.clone();

    refresh_devices(&mut player);
    assert_eq!(player.preferences_devices, vec!["Speakers".to_string()]);
    assert!(player.preferences_device_note.is_none());

    recording.set_output_devices(vec!["Speakers".to_string(), "Headphones".to_string()]);
    refresh_devices(&mut player);

    assert_eq!(
        player.preferences_devices,
        vec!["Speakers".to_string(), "Headphones".to_string()],
        "a refresh must pick up a device connected since the panel opened"
    );
    assert_eq!(player.audio_device.as_deref(), Some("Speakers"));
    assert_eq!(player.preferences_fade_text, fade_before);
    assert!(player.preferences_device_note.is_none());
    assert!(
        recording
            .calls()
            .iter()
            .all(|call| !matches!(call, AudioCall::SetDevice(_))),
        "a refresh must not request a device switch: {:?}",
        recording.calls()
    );
    assert_eq!(
        store.snapshots().len(),
        saved_before,
        "a refresh must not write a settings snapshot"
    );
}

// A failed enumeration's note is cleared by a later successful refresh: the
// row fills with the recovered names and the failure note disappears.
#[test]
fn refresh_preferences_devices_recovers_from_a_failed_enumeration() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices_error("the host refused enumeration");
    open_preferences(&mut player);
    assert!(player.preferences_devices.is_empty());
    assert!(player.preferences_device_note.is_some());

    recording.set_output_devices(vec!["Speakers".to_string(), "Headphones".to_string()]);
    refresh_devices(&mut player);

    assert_eq!(
        player.preferences_devices,
        vec!["Speakers".to_string(), "Headphones".to_string()]
    );
    assert!(
        player.preferences_device_note.is_none(),
        "a recovered enumeration must clear the failure note"
    );
}

// A refresh whose enumeration fails clears the row and draws the same
// failure note the open path draws, naming the backend's error.
#[test]
fn refresh_preferences_devices_reports_a_failed_enumeration() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string()]);
    open_preferences(&mut player);
    assert_eq!(player.preferences_devices, vec!["Speakers".to_string()]);

    recording.set_output_devices_error("the host refused enumeration");
    refresh_devices(&mut player);

    assert!(player.preferences_devices.is_empty());
    let expected = format!("{PREFERENCES_DEVICE_FAILURE_NOTE}: the host refused enumeration");
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(expected.as_str())
    );
}

// A refresh replaces only the row's names and an enumeration-failure note: a
// pending switch and a refused pick keep their notes, because neither is an
// enumeration failure and the refresh says nothing about the device.
#[test]
fn refresh_preferences_devices_keeps_pending_and_refused_notes() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Headphones".to_string()]);
    open_preferences(&mut player);
    recording.set_device_timeout(true);
    pick_device(&mut player, "Headphones");
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE)
    );

    refresh_devices(&mut player);
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE),
        "a refresh must keep a pending switch's note"
    );

    let (_audio, mut player, _state) = player_with_failing_audio(FailingAudio::failing_device());
    open_preferences(&mut player);
    pick_device(&mut player, "Broken");
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some("the audio device is gone")
    );

    refresh_devices(&mut player);
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some("the audio device is gone"),
        "a refresh must keep a refused pick's note"
    );
}

// A refresh while the panel is closed changes neither the device row nor its
// note, so it cannot fetch a list no one can see.
#[test]
fn refresh_preferences_devices_is_a_noop_while_closed() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string()]);
    player.preferences_devices = vec!["Stale".to_string()];
    player.preferences_device_note = Some("keep me".to_string());

    assert_message_schedules_no_work(&mut player, Message::RefreshPreferencesDevices);

    assert_eq!(player.preferences_devices, vec!["Stale".to_string()]);
    assert_eq!(player.preferences_device_note.as_deref(), Some("keep me"));
}

// Opening the panel's device enumeration runs as a task, not on iced's update
// thread: the open returns with the row pending and the backend not yet
// queried, and only the reply fills the list. An enumeration that waited for
// the backend inside `update` would freeze the window for up to
// `DEVICE_QUERY_TIMEOUT` while the worker is busy with a preview download.
#[test]
fn opening_preferences_does_not_block_the_update_thread() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string()]);

    let task = update(&mut player, Message::TogglePreferences);

    assert!(player.preferences_open);
    assert!(
        player.preferences_devices.is_empty(),
        "the list must arrive only when the enumeration task runs"
    );
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_LIST_PENDING_NOTE),
        "the row must say the list is still being looked up"
    );

    let reply = futures::executor::block_on(task_output(task, "device enumeration"));
    let _ = update(&mut player, reply);
    assert_eq!(player.preferences_devices, vec!["Speakers".to_string()]);
    assert!(player.preferences_device_note.is_none());
}

// A Refresh press must not call the backend on iced's update thread: the
// press returns with the row still showing the old list and the enumeration
// running as a task, and only its reply replaces the row. A synchronous
// refresh would freeze the window for up to `DEVICE_QUERY_TIMEOUT` while the
// worker is busy with a preview download.
#[test]
fn refreshing_preferences_devices_does_not_block_the_update_thread() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string()]);
    open_preferences(&mut player);
    recording.set_output_devices(vec!["Speakers".to_string(), "Headphones".to_string()]);

    let task = update(&mut player, Message::RefreshPreferencesDevices);

    assert_eq!(
        player.preferences_devices,
        vec!["Speakers".to_string()],
        "the list must arrive only when the refresh task runs"
    );

    let reply = futures::executor::block_on(task_output(task, "device refresh"));
    let _ = update(&mut player, reply);
    assert_eq!(
        player.preferences_devices,
        vec!["Speakers".to_string(), "Headphones".to_string()]
    );
}

// An enumeration requested by an earlier open, or for a panel that has since
// closed, must not replace a newer open's list or clear its pending note.
#[test]
fn a_superseded_device_enumeration_cannot_replace_a_newer_list() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string()]);

    let older = update(&mut player, Message::TogglePreferences);
    let older_reply = futures::executor::block_on(task_output(older, "older device enumeration"));

    let _ = update(&mut player, Message::TogglePreferences);
    recording.set_output_devices(vec!["Headphones".to_string()]);
    let newer = update(&mut player, Message::TogglePreferences);
    let newer_reply = futures::executor::block_on(task_output(newer, "newer device enumeration"));

    let _ = update(&mut player, newer_reply);
    assert_eq!(player.preferences_devices, vec!["Headphones".to_string()]);

    let _ = update(&mut player, older_reply);
    assert_eq!(
        player.preferences_devices,
        vec!["Headphones".to_string()],
        "an older open's list must not replace the newest list"
    );
}
