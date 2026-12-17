//! The Preferences panel's `Sign out` and `Sign in again` rows: signing out
//! clears the stored session and the adopted token, a save keeps an adopted
//! token until a sign-out, and the recovery flow restores the session and panel
//! or keeps the recovery row after a failure.

use super::*;

use crate::ui::views::PREFERENCES_SIGNED_OUT_NOTE;

// The Preferences panel's `Sign out` press clears the stored session and the
// token the launch adopted, notes that the sample library is showing, switches
// the browse to Artists, and leaves playback, volume, and the panel alone; the
// next snapshot carries no `music_kit_user_token=` line.
#[test]
fn preferences_sign_out_clears_the_session_and_the_saved_token() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    player.adopt_saved_settings(Settings::from_text("music_kit_user_token=ey1.adopted.ey\n"));
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.1".to_string())]);
    let _ = update(&mut player, Message::TogglePreferences);
    player.current_view = CurrentView::Albums;
    let fade_before = player.fade_out_secs;
    let volume_before = state.blocking_lock().volume();

    let _ = update(&mut player, Message::SignOut);

    assert!(player.apple_music_service.session().is_none());
    assert!(
        player.saved_playlist_remotes.is_empty(),
        "the signed-out account's remote playlist ids must not stay recorded"
    );
    assert!(
        player.signed_out,
        "the save path must latch that this run signed out"
    );
    assert!(
        player.preferences_open,
        "signing out must not close the panel"
    );
    assert_eq!(
        player.preferences_note.as_deref(),
        Some(PREFERENCES_SIGNED_OUT_NOTE)
    );
    assert_eq!(
        player.current_view,
        CurrentView::Artists,
        "signing out must show the sample library's artists"
    );
    assert_eq!(player.fade_out_secs, fade_before);
    assert_eq!(state.blocking_lock().volume(), volume_before);
    let snapshot = store
        .snapshots()
        .last()
        .cloned()
        .expect("the press must save a snapshot");
    assert_eq!(snapshot.music_kit_user_token(), None);
    assert!(
        snapshot.saved_playlist_remotes().is_empty(),
        "the saved file must carry no remote ids after a sign-out"
    );
    assert!(
        !snapshot.to_text().contains("music_kit_user_token"),
        "the saved file must carry no token line after a sign-out"
    );
}

// The writer coalesces a burst of saves for up to 500 ms, so a process killed
// right after a sign-out would leave the old token in the settings file and
// the next launch would sign the user back in. The sign-out's save is flushed
// before the update returns, and only that one save: later changed saves are
// not made to wait on the filesystem.
#[test]
fn sign_out_flushes_its_save_so_a_kill_cannot_keep_the_token() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    player.adopt_saved_settings(Settings::from_text("music_kit_user_token=ey1.adopted.ey\n"));
    let _ = update(&mut player, Message::TogglePreferences);

    let _ = update(&mut player, Message::SignOut);

    assert_eq!(
        store.flush_count(),
        1,
        "the sign-out save must be flushed before the update returns"
    );
    assert!(
        player.sign_out_saved,
        "a confirmed flush must mark the sign-out durable"
    );
    assert_eq!(
        store.snapshots().last().unwrap().music_kit_user_token(),
        None,
        "the flushed snapshot must carry no token"
    );

    let _ = update(&mut player, Message::ToggleTimeDisplay);
    assert_eq!(
        store.flush_count(),
        1,
        "only the sign-out save needs the bounded flush"
    );
}

// A saved token this run adopted is kept on every save until the panel's
// `Sign out` row is pressed.
#[test]
fn an_adopted_token_survives_saves_without_a_sign_out() {
    let (mut player, _state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player.adopt_saved_settings(Settings::from_text("music_kit_user_token=ey1.adopted.ey\n"));

    let _ = update(&mut player, Message::ToggleTimeDisplay);

    assert_eq!(
        store.snapshots().last().unwrap().music_kit_user_token(),
        Some("ey1.adopted.ey")
    );
}

// `SignOut` changes nothing while the panel is closed or a `Sign in again`
// flow is pending.
#[test]
fn sign_out_with_the_panel_closed_or_a_sign_in_pending_is_a_noop() {
    let (mut player, _state) = test_player();
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    player.current_view = CurrentView::Albums;

    let _ = update(&mut player, Message::SignOut);
    assert!(player.apple_music_service.session().is_some());
    assert!(!player.signed_out);
    assert_eq!(player.preferences_note, None);
    assert_eq!(player.current_view, CurrentView::Albums);

    let _ = update(&mut player, Message::TogglePreferences);
    player.sign_in_pending = true;
    let task = update(&mut player, Message::SignOut);
    assert_eq!(task.units(), 0, "a pending sign-in must schedule nothing");
    assert!(player.apple_music_service.session().is_some());
    assert!(!player.signed_out);
    assert_eq!(player.preferences_note, None);
    assert_eq!(player.current_view, CurrentView::Albums);
}

// After a sign-out the panel offers `Sign in again`: the press marks a flow
// pending and schedules one task, and a successful reply clears the latch and
// the signed-out note, keeps the panel open, and lets the next save write the
// fresh token.
#[test]
fn signing_in_again_after_signing_out_restores_the_session_and_the_panel() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();

    let _ = update(&mut player, Message::SignOut);
    assert!(player.apple_music_service.session().is_none());
    assert!(player.signed_out);
    assert_eq!(
        player.preferences_note.as_deref(),
        Some(PREFERENCES_SIGNED_OUT_NOTE)
    );
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.1".to_string())]);

    let task = update(&mut player, Message::SignInAgain);
    assert!(player.sign_in_pending);
    assert!(
        player.saved_playlist_remotes.is_empty(),
        "a browser flow that can reach another account must drop the old account's ids"
    );
    assert_eq!(task.units(), 1, "the press must schedule the browser flow");
    let again = update(&mut player, Message::SignInAgain);
    assert_eq!(
        again.units(),
        0,
        "a second press while pending must schedule nothing"
    );

    // The real flow stores its fresh session before replying `Ok`; seed one so
    // the reply sees the same service state.
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.fresh.ey")
        .unwrap();
    let _refetch = update(&mut player, Message::SignInAgainFinished(Ok(())));

    assert!(!player.sign_in_pending);
    assert!(!player.signed_out, "a successful flow must clear the latch");
    assert_eq!(
        player.preferences_note, None,
        "the signed-out note must not remain under a signed-in panel"
    );
    assert!(player.preferences_open, "the panel must stay open");

    let _ = update(&mut player, Message::ToggleTimeDisplay);
    let snapshot = store
        .snapshots()
        .last()
        .cloned()
        .expect("the save must write a snapshot");
    assert_eq!(snapshot.music_kit_user_token(), Some("ey1.fresh.ey"));
    assert!(
        snapshot
            .to_text()
            .contains("music_kit_user_token=ey1.fresh.ey")
    );
}

// A failed recovery flow leaves the latch, the signed-out note, and the
// recovery row in place once the pending flag clears.
#[test]
fn a_failed_sign_in_again_after_signing_out_keeps_the_recovery_row() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    let _ = update(&mut player, Message::SignOut);
    let _task = update(&mut player, Message::SignInAgain);

    let _ = update(
        &mut player,
        Message::SignInAgainFinished(Err(crate::music_error::AppleMusicError::new("flow failed"))),
    );

    assert!(!player.sign_in_pending);
    assert!(player.signed_out, "a failed flow must keep the latch");
    assert!(player.apple_music_service.session().is_none());
    assert_eq!(
        player.preferences_note.as_deref(),
        Some(PREFERENCES_SIGNED_OUT_NOTE)
    );
    assert!(player.preferences_open);
    assert!(
        player.signed_out && !player.sign_in_pending,
        "the recovery row returns once the pending flag clears"
    );
}

// The remote `sign-out` command performs the row's effect with the panel
// closed — the case the row cannot express: it clears the stored session and
// the adopted token, drops the recorded remote playlist ids, latches the
// sign-out, notes the sample library, and reloads Artists; the persist path's
// bounded flush keeps the token out of the settings file, and playback,
// volume, and every panel stay untouched.
#[test]
fn remote_sign_out_clears_the_session_and_the_saved_token() {
    let (mut player, state) = test_player();
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    player.adopt_saved_settings(Settings::from_text("music_kit_user_token=ey1.adopted.ey\n"));
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.1".to_string())]);
    player.current_view = CurrentView::Albums;
    let fade_before = player.fade_out_secs;
    let volume_before = state.blocking_lock().volume();

    let task = update(&mut player, Message::SignOutRemote);

    assert!(
        task.units() > 0,
        "the effect must refetch the sample library"
    );
    assert!(player.apple_music_service.session().is_none());
    assert!(
        player.saved_playlist_remotes.is_empty(),
        "the signed-out account's remote playlist ids must not stay recorded"
    );
    assert!(
        player.signed_out,
        "the save path must latch that this run signed out"
    );
    assert_eq!(
        player.preferences_note.as_deref(),
        Some(PREFERENCES_SIGNED_OUT_NOTE)
    );
    assert_eq!(
        player.current_view,
        CurrentView::Artists,
        "signing out must show the sample library's artists"
    );
    assert!(
        !player.preferences_open,
        "the command must not open the panel"
    );
    assert_eq!(player.fade_out_secs, fade_before);
    assert_eq!(state.blocking_lock().volume(), volume_before);
    let snapshot = store
        .snapshots()
        .last()
        .cloned()
        .expect("the sign-out must save a snapshot");
    assert_eq!(snapshot.music_kit_user_token(), None);
    assert!(
        !snapshot.to_text().contains("music_kit_user_token"),
        "the saved file must carry no token line after a remote sign-out"
    );
    assert_eq!(
        store.flush_count(),
        1,
        "the remote sign-out's save must be flushed like the row's"
    );
    assert!(
        player.sign_out_saved,
        "a confirmed flush must mark the remote sign-out durable"
    );
}

// With no stored session — never signed in, or already signed out — the
// remote command changes nothing: no latch, no note, no reload, and the
// recorded remote ids and the showing view stay as they are.
#[test]
fn remote_sign_out_without_a_stored_session_changes_nothing() {
    let (mut player, _state) = test_player();
    player.saved_playlist_remotes =
        std::collections::BTreeMap::from([("Mix".to_string(), "p.1".to_string())]);
    player.current_view = CurrentView::Albums;

    let task = update(&mut player, Message::SignOutRemote);

    assert_eq!(task.units(), 0, "no session must schedule nothing");
    assert!(!player.signed_out);
    assert_eq!(player.preferences_note, None);
    assert_eq!(player.current_view, CurrentView::Albums);
    assert_eq!(
        player.saved_playlist_remotes.len(),
        1,
        "a no-op must keep the recorded remote ids"
    );
}

// With a sign-in flow pending, the remote command changes neither the
// session nor the latch; the pending flow still completes and stores its
// fresh session as today.
#[test]
fn remote_sign_out_during_a_pending_sign_in_changes_nothing() {
    let (mut player, _state) = test_player();
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();
    player.sign_in_pending = true;

    let task = update(&mut player, Message::SignOutRemote);

    assert_eq!(task.units(), 0, "a pending sign-in must schedule nothing");
    assert!(player.apple_music_service.session().is_some());
    assert!(!player.signed_out);
    assert_eq!(player.preferences_note, None);

    // The pending flow completes and stores its fresh session regardless.
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.fresh.ey")
        .unwrap();
    let _ = update(&mut player, Message::SignInAgainFinished(Ok(())));

    assert!(!player.sign_in_pending);
    let session = player
        .apple_music_service
        .session()
        .expect("the flow's fresh session must survive the no-op");
    assert_eq!(session.user_token, "ey1.fresh.ey");
}

// A Preferences panel left open stays open: the remote command never reads
// or writes the panel flag, and the row's effect runs with the panel showing.
#[test]
fn remote_sign_out_leaves_an_open_preferences_panel_open() {
    let (_recording, mut player, _state) = player_with_preferences_open();
    player
        .apple_music_service
        .seed_session("ey1.dev.ey", "ey1.user.ey")
        .unwrap();

    let _ = update(&mut player, Message::SignOutRemote);

    assert!(
        player.preferences_open,
        "the remote sign-out must not close the panel"
    );
    assert!(player.apple_music_service.session().is_none());
    assert!(player.signed_out);
}
