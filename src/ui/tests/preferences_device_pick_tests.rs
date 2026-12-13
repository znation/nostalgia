//! The Preferences panel's output-device row: its backend forward and the
//! pending note a pick past the backend's bound keeps, the remote set and
//! clear with the panel closed, the pick made during the device-list query,
//! the refusal note, and the reply-epoch rule that keeps a superseded reply
//! from overwriting a newer pick or the saved device.

use super::preferences_device_list_tests::pick_device;
use super::*;
use crate::ui::views::{PREFERENCES_DEVICE_LIST_PENDING_NOTE, PREFERENCES_DEVICE_PENDING_NOTE};

// A pick the backend could not answer within its bound is queued behind a
// preview download, not refused: it is saved and the row notes the switch is
// pending rather than denying a device the worker will move to.
#[test]
fn a_timed_out_pick_is_saved_as_pending_instead_of_refused() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string(), "Headphones".to_string()]);
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));

    open_preferences(&mut player);
    recording.set_device_timeout(true);
    pick_device(&mut player, "Headphones");

    assert_eq!(
        player.audio_device.as_deref(),
        Some("Headphones"),
        "a timed-out pick must not leave the old device saved"
    );
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE),
        "a timeout must read as a pending switch, not as the backend's refusal"
    );
    assert_eq!(
        recording.calls(),
        vec![AudioCall::SetDevice("Headphones".to_string())],
        "the timed-out pick must still reach the backend"
    );
    assert!(
        store
            .snapshots()
            .iter()
            .any(|saved| saved.audio_device() == Some("Headphones")),
        "the pending pick must reach the settings snapshot"
    );
}

// A remote set or clear writes the same saved device the Preferences row does
// with the panel closed: its reply applies only while its epoch is current, a
// same-device pick is a no-op, and a timed-out switch still saves with the
// pending note. Opening the panel afterwards starts from a fresh list query,
// so the timed-out switch's note cannot linger as stale device text.
#[test]
fn remote_output_device_set_and_clear_work_with_the_panel_closed() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Headphones".to_string(), "Speakers".to_string()]);
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    assert!(!player.preferences_open);

    let task = update(
        &mut player,
        Message::SetOutputDeviceRemote("  Headphones  ".to_string()),
    );
    assert!(!player.preferences_open);
    assert_eq!(
        player.audio_device, None,
        "the saved device changes only when the reply lands"
    );
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE)
    );
    let reply = futures::executor::block_on(task_output(task, "remote device set"));
    let _ = update(&mut player, reply);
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
        "the remote pick must reach the settings snapshot"
    );
    assert!(!player.preferences_open);

    assert_message_schedules_no_work(
        &mut player,
        Message::SetOutputDeviceRemote(" Headphones ".to_string()),
    );
    assert_eq!(
        recording.calls().len(),
        1,
        "a remote pick naming the current device must not forward again"
    );

    let task = update(&mut player, Message::SetOutputDeviceRemote(String::new()));
    let reply = futures::executor::block_on(task_output(task, "remote device clear"));
    let _ = update(&mut player, reply);
    assert_eq!(player.audio_device, None);
    assert!(player.preferences_device_note.is_none());
    assert_eq!(
        recording.calls(),
        vec![
            AudioCall::SetDevice("Headphones".to_string()),
            AudioCall::SetDevice(String::new()),
        ],
        "a remote clear must select the host default"
    );
    assert_eq!(
        store.snapshots().last().unwrap().audio_device(),
        None,
        "the next snapshot must carry no audio_device line"
    );
    assert!(!player.preferences_open);
    assert_message_schedules_no_work(&mut player, Message::SetOutputDeviceRemote(String::new()));
    assert_eq!(recording.calls().len(), 2);

    recording.set_device_timeout(true);
    let task = update(
        &mut player,
        Message::SetOutputDeviceRemote("Speakers".to_string()),
    );
    let reply = futures::executor::block_on(task_output(task, "timed-out remote device set"));
    let _ = update(&mut player, reply);
    assert_eq!(player.audio_device.as_deref(), Some("Speakers"));
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE),
        "a remote timeout must read as a pending switch, not a refusal"
    );
    assert!(!player.preferences_open);

    let open = update(&mut player, Message::TogglePreferences);
    assert!(player.preferences_open);
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_LIST_PENDING_NOTE),
        "opening the panel must start from a fresh list note"
    );
    for reply in task_outputs(open, "device enumeration") {
        let _ = update(&mut player, reply);
    }
    assert_eq!(
        player.preferences_devices,
        vec!["Headphones".to_string(), "Speakers".to_string()]
    );
    assert!(player.preferences_device_note.is_none());
}

// The pick's backend call runs as a task, not on iced's update thread: the
// arm returns while the backend has not been called, and only the reply
// applies the saved device. A pick that waited for the backend inside `update`
// would freeze the window for the switch's whole bound whenever the worker is
// still busy with a slow preview download.
#[test]
fn a_device_pick_does_not_block_the_update_thread() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Headphones".to_string()]);
    open_preferences(&mut player);

    let task = update(
        &mut player,
        Message::PreferencesDevicePicked("Headphones".to_string()),
    );

    assert!(
        recording.calls().is_empty(),
        "the pick must not call the backend before its task runs"
    );
    assert_eq!(
        player.audio_device, None,
        "the saved device changes only when the reply lands"
    );
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE),
        "the row must say the switch is in flight"
    );

    let reply = futures::executor::block_on(task_output(task, "device pick"));
    let _ = update(&mut player, reply);
    assert_eq!(
        recording.calls(),
        vec![AudioCall::SetDevice("Headphones".to_string())]
    );
    assert_eq!(player.audio_device.as_deref(), Some("Headphones"));
}

// A pick can start while the open's device list is still being looked up (the
// row draws a Default button meanwhile). The pick's own note is newer than the
// list-pending note, so the arriving list fills the row without replacing the
// pick's note.
#[test]
fn a_pick_during_the_device_list_query_keeps_its_note() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Speakers".to_string()]);

    let open = update(&mut player, Message::TogglePreferences);
    recording.set_device_timeout(true);
    pick_device(&mut player, "Headphones");
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE)
    );

    let list_reply = futures::executor::block_on(task_output(open, "device enumeration"));
    let _ = update(&mut player, list_reply);
    assert_eq!(player.preferences_devices, vec!["Speakers".to_string()]);
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE),
        "the arriving list must not replace the pick's newer note"
    );
}

// Two picks can be in flight at once; the worker applies them in order, so the
// newest pick's reply names the final device. An older reply that lands later
// must not save its device over the newer pick or clear its pending note.
#[test]
fn a_superseded_device_pick_reply_cannot_overwrite_a_newer_pick() {
    let (recording, mut player, _state) = player_with_recording();
    recording.set_output_devices(vec!["Headphones".to_string(), "Speakers".to_string()]);
    open_preferences(&mut player);

    let older = update(
        &mut player,
        Message::PreferencesDevicePicked("Headphones".to_string()),
    );
    let newer = update(
        &mut player,
        Message::PreferencesDevicePicked("Speakers".to_string()),
    );

    let older_reply = futures::executor::block_on(task_output(older, "older device pick"));
    let _ = update(&mut player, older_reply);
    assert_eq!(
        player.audio_device, None,
        "a superseded reply must not save its device"
    );
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some(PREFERENCES_DEVICE_PENDING_NOTE),
        "a superseded reply must not clear the newer pick's pending note"
    );

    let newer_reply = futures::executor::block_on(task_output(newer, "newer device pick"));
    let _ = update(&mut player, newer_reply);
    assert_eq!(player.audio_device.as_deref(), Some("Speakers"));
    assert!(player.preferences_device_note.is_none());
}

// A refused pick keeps the old device and draws the backend's error; a saved
// device is sent once at boot, and a refused saved name leaves the line in
// place.
#[test]
fn a_refused_pick_or_saved_device_keeps_the_current_device() {
    let (audio, mut player, _state) = player_with_failing_audio(FailingAudio::failing_device());
    let _ = update(&mut player, Message::TogglePreferences);
    pick_device(&mut player, "Broken");
    assert_eq!(player.audio_device, None);
    assert_eq!(
        player.preferences_device_note.as_deref(),
        Some("the audio device is gone")
    );
    assert_eq!(audio.attempts(FailingCommand::Device), 1);

    let (recording, mut player, _state) = player_with_recording();
    player.adopt_saved_settings(Settings::from_text("audio_device=Headphones\n"));
    assert_eq!(player.audio_device.as_deref(), Some("Headphones"));
    assert_eq!(
        recording.calls(),
        vec![AudioCall::SetDevice("Headphones".to_string())],
        "adopting a saved device must send it once"
    );
}
