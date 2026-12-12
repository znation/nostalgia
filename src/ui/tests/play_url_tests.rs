//! The OPTIONS menu's `Play URL...` row and its Play URL panel: opening and
//! closing the panel, the blank-box refusal, and the submit path through
//! `AppleMusicService::play_url`.

use std::sync::atomic::Ordering;

use super::*;

/// A player with the Play URL panel open, over a recording backend the test
/// keeps to read the calls the submit forwarded.
fn player_with_play_url_open() -> (Arc<RecordingAudio>, WinampPlayer, Arc<Mutex<AppState>>) {
    let (recording, mut player, state) = player_with_recording();
    let _ = update(&mut player, Message::TogglePlayUrl);
    (recording, player, state)
}

// The OPTIONS row's message opens the panel with an empty box and closes
// every other transient panel; pressing it again closes the panel.
#[test]
fn toggle_play_url_opens_the_panel_and_closes_the_others() {
    let (mut player, _state) = test_player();

    player.about_visible = true;
    let _ = update(&mut player, Message::TogglePlayUrl);
    assert!(player.play_url_open);
    assert!(!player.about_visible);
    assert!(player.play_url_url.is_empty());
    assert!(player.play_url_note.is_none());
    assert!(player.transient_panel_open());

    let _ = update(&mut player, Message::TogglePlayUrl);
    assert!(!player.play_url_open);
    assert!(!player.transient_panel_open());
}

// Opening over the options menu itself closes the menu: the row both closes
// it and opens the panel.
#[test]
fn toggle_play_url_closes_the_options_menu() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ToggleOptions);
    assert!(player.options_visible);

    let _ = update(&mut player, Message::TogglePlayUrl);
    assert!(player.play_url_open);
    assert!(!player.options_visible);
}

// Enter on the highlighted Play URL row opens the panel: the menu's keyboard
// activation routes the row's own message like every other row.
#[test]
fn options_activate_on_the_play_url_row_opens_the_panel() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::ToggleOptions);
    player.options_selected = OptionsRow::ALL
        .iter()
        .position(|row| matches!(row, OptionsRow::PlayUrl))
        .unwrap();
    let _ = update(&mut player, Message::OptionsActivate);
    assert!(player.play_url_open);
    assert!(!player.options_visible);
}

// The OPTIONS row's message is the row's own toggle, wired through
// OptionsRow::PlayUrl after Jump file and before Bookmarks, which precedes
// Preferences and File info.
#[test]
fn play_url_row_publishes_toggle_between_jump_file_and_file_info() {
    let rows = OptionsRow::ALL;
    let index = rows
        .iter()
        .position(|row| matches!(row, OptionsRow::PlayUrl));
    assert!(
        matches!(rows[index.unwrap() - 1], OptionsRow::JumpFile),
        "the row must sit right after Jump file"
    );
    assert!(
        matches!(rows[index.unwrap() + 1], OptionsRow::Bookmarks),
        "the row must sit right before Bookmarks"
    );
    assert!(
        matches!(rows[index.unwrap() + 2], OptionsRow::Preferences),
        "Bookmarks must sit right before Preferences"
    );
    assert!(
        matches!(rows[index.unwrap() + 3], OptionsRow::FileInfo),
        "Preferences must sit right before File info"
    );
    assert!(matches!(
        rows[index.unwrap()].message(),
        Message::TogglePlayUrl
    ));
}

// A keystroke stores the typed URL and clears the panel's inline note.
#[test]
fn play_url_changed_stores_the_text_and_clears_the_note() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::TogglePlayUrl);
    player.play_url_note = Some("stale".to_string());

    let _ = update(
        &mut player,
        Message::PlayUrlChanged("https://example.com/live".to_string()),
    );
    assert_eq!(player.play_url_url, "https://example.com/live");
    assert!(player.play_url_note.is_none());
}

// A blank submit keeps the panel open with the `Type a URL` note, calls the
// audio backend nothing, and schedules no work.
#[test]
fn blank_submit_keeps_the_panel_open_and_plays_nothing() {
    let (recording, mut player, _state) = player_with_play_url_open();

    assert_message_schedules_no_work(&mut player, Message::PlayUrlSubmitted);
    assert!(player.play_url_open);
    assert_eq!(player.play_url_note, Some("Type a URL".to_string()));
    assert!(
        recording.calls().is_empty(),
        "a blank submit must record no backend calls: {:?}",
        recording.calls()
    );

    // Whitespace-only is blank too; the box is not trimmed into a call.
    let _ = update(&mut player, Message::PlayUrlChanged("   ".to_string()));
    assert_message_schedules_no_work(&mut player, Message::PlayUrlSubmitted);
    assert!(player.play_url_open);
    assert_eq!(player.play_url_note, Some("Type a URL".to_string()));
    assert!(recording.calls().is_empty());
}

// Submit with the panel closed acts on nothing.
#[test]
fn submitted_with_the_panel_closed_is_a_noop() {
    let (recording, mut player, _state) = player_with_recording();

    let _ = update(
        &mut player,
        Message::PlayUrlChanged("https://example.com/live".to_string()),
    );
    assert_message_schedules_no_work(&mut player, Message::PlayUrlSubmitted);
    assert!(!player.play_url_open);
    assert!(recording.calls().is_empty());
}

// An `https://` submit reaches `play_url` — the backend records the URL —
// and the settled success closes the panel with an empty box. The shared
// state names the synthetic track `url:<url>` and reports playing.
#[test]
fn https_submit_plays_and_the_settled_success_closes_the_panel() {
    let (recording, mut player, state) = player_with_play_url_open();
    let url = "https://example.com/song.mp3".to_string();
    let _ = update(&mut player, Message::PlayUrlChanged(url.clone()));

    let task = update(&mut player, Message::PlayUrlSubmitted);
    let settled = futures::executor::block_on(task_output(task, "play url"));
    assert!(
        matches!(settled, Message::PlayUrlSettled { result: Ok(()), .. }),
        "the stub backend accepts the URL: {settled:?}"
    );

    let _ = update(&mut player, settled);
    assert!(!player.play_url_open);
    assert!(player.play_url_url.is_empty());
    assert!(player.play_url_note.is_none());
    assert!(
        recording
            .calls()
            .iter()
            .any(|call| call == &AudioCall::Play(url.clone())),
        "the backend must be asked to play the submitted URL: {:?}",
        recording.calls()
    );
    {
        let state = state.blocking_lock();
        assert_eq!(
            state.current_track.as_deref(),
            Some("url:https://example.com/song.mp3")
        );
        assert!(state.is_playing);
    }
}

// Two submits' tasks can reach the service in either order. When the newer
// submit's task lands first and an older one is polled afterwards, the older
// URL must not commit over the newer one: the service's generation guard sees
// the later request and drops the stale play, so the backend's last play and
// the current track both name the newer URL.
#[test]
fn a_late_earlier_submit_does_not_override_the_newer_url() {
    let (recording, mut player, state) = player_with_play_url_open();

    let old_url = "https://example.com/old".to_string();
    let _ = update(&mut player, Message::PlayUrlChanged(old_url.clone()));
    let old_task = update(&mut player, Message::PlayUrlSubmitted);

    let new_url = "https://example.com/new".to_string();
    let _ = update(&mut player, Message::PlayUrlChanged(new_url.clone()));
    let new_task = update(&mut player, Message::PlayUrlSubmitted);

    // The newer submit lands first; the older task completes after it, as a
    // task the executor polled late would.
    let settled = futures::executor::block_on(task_output(new_task, "new play url"));
    let _ = update(&mut player, settled);
    let settled = futures::executor::block_on(task_output(old_task, "old play url"));
    let _ = update(&mut player, settled);

    let plays: Vec<String> = recording
        .calls()
        .into_iter()
        .filter_map(|call| match call {
            AudioCall::Play(url) => Some(url),
            _ => None,
        })
        .collect();
    assert_eq!(
        plays,
        vec![new_url.clone()],
        "only the newer submit may reach the backend: {plays:?}"
    );
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some(format!("url:{new_url}").as_str()),
        "the newer submit must stay the current track"
    );
}

// An `http://` submit leaves the panel open with the same wording `play_url`
// reports for an invalid preview URL — the error's `Display` text as the
// note — and the backend records no call. The submit still holds the poll
// for the play it attempted, and the refusal's settle ends that hold: the
// transition count must come back to zero either way.
#[test]
fn http_submit_keeps_the_panel_open_with_play_url_s_wording() {
    let (recording, mut player, _state) = player_with_play_url_open();
    let url = "http://example.com/song.mp3".to_string();
    let _ = update(&mut player, Message::PlayUrlChanged(url.clone()));

    let task = update(&mut player, Message::PlayUrlSubmitted);
    assert_eq!(
        player.pending_position_transitions, 1,
        "the submit holds the position poll while the play is in flight"
    );

    let settled = futures::executor::block_on(task_output(task, "play url"));
    let Message::PlayUrlSettled {
        result: Err(ref report),
        ..
    } = settled
    else {
        panic!("an http:// URL must be refused: {settled:?}")
    };
    assert_eq!(
        report,
        &format!("preview URL must use the https scheme (got {url:?})"),
        "the note must be the error's Display text"
    );

    let _ = update(&mut player, settled.clone());
    assert!(
        player.play_url_open,
        "a refused submit keeps the panel open"
    );
    assert_eq!(player.play_url_note, Some(report.clone()));
    assert!(
        recording.calls().is_empty(),
        "a refused URL must reach no backend: {:?}",
        recording.calls()
    );
    assert_eq!(
        player.pending_position_transitions, 0,
        "the refusal's settle must end the hold the submit began"
    );
}

// A played URL replaces the loaded preview exactly as a row selection does:
// the submit bumps the readout's epoch — so in-flight replies the previous
// source issued cannot land — clears the position, format, and duration its
// poll filled, and holds the one-second poll while the play is in flight;
// the settle ends the hold. Without the reset the URL's elapsed time would
// read against the previous song's total, and its status row would show the
// previous preview's sample rate and bitrate until they were queried again —
// which, with both values already filled, the poll never does.
#[test]
fn a_played_url_resets_the_position_readout_the_previous_song_filled() {
    let (recording, mut player, state) = player_with_play_url_open();
    player.playback_position = Some(Duration::from_secs(94));
    player.playback_duration = Some(Duration::from_secs(213));
    player.playback_format = Some(PlaybackFormat {
        sample_rate_hz: 44_100,
        channels: 2,
        bitrate_kbps: Some(128),
    });
    player.position_epoch = 3;
    let url = "https://example.com/live".to_string();
    let _ = update(&mut player, Message::PlayUrlChanged(url.clone()));

    let task = update(&mut player, Message::PlayUrlSubmitted);
    assert_eq!(
        player.position_epoch, 4,
        "the submit must bump the readout's epoch like a selection does"
    );
    assert_eq!(player.playback_position, None);
    assert_eq!(player.playback_duration, None);
    assert_eq!(player.playback_format, None);
    assert_eq!(
        player.pending_position_transitions, 1,
        "the submit holds the position poll while the play is in flight"
    );

    let settled = futures::executor::block_on(task_output(task, "play url"));
    assert!(matches!(
        settled,
        Message::PlayUrlSettled { result: Ok(()), .. }
    ));
    let _ = update(&mut player, settled);
    assert_eq!(
        player.pending_position_transitions, 0,
        "the settle must end the hold the submit began"
    );
    assert!(
        recording
            .calls()
            .iter()
            .any(|call| call == &AudioCall::Play(url.clone())),
        "the backend must be asked to play the submitted URL: {:?}",
        recording.calls()
    );
    let state = state.blocking_lock();
    assert_eq!(
        state.current_track.as_deref(),
        Some("url:https://example.com/live")
    );
}

// A blank submit acts on nothing: no hold on the poll, no readout reset, and
// no backend call — the previous playback's readout stays exactly as it was.
#[test]
fn a_blank_submit_leaves_the_position_readout_alone() {
    let (_recording, mut player, _state) = player_with_play_url_open();
    player.playback_position = Some(Duration::from_secs(94));
    player.playback_duration = Some(Duration::from_secs(213));
    player.position_epoch = 3;

    assert_message_schedules_no_work(&mut player, Message::PlayUrlSubmitted);
    assert_eq!(player.position_epoch, 3);
    assert_eq!(player.playback_position, Some(Duration::from_secs(94)));
    assert_eq!(player.playback_duration, Some(Duration::from_secs(213)));
    assert_eq!(player.pending_position_transitions, 0);
}

// The submit's hold must end even when the user closed the panel while the
// play was in flight: the settle is the only completion that will ever end
// it, and the closed-panel branch must not skip that step.
#[test]
fn a_settle_after_the_panel_closed_still_ends_the_position_hold() {
    let (_recording, mut player, _state) = player_with_play_url_open();
    let _ = update(
        &mut player,
        Message::PlayUrlChanged("https://example.com/live".to_string()),
    );

    let task = update(&mut player, Message::PlayUrlSubmitted);
    assert_eq!(player.pending_position_transitions, 1);
    let _ = update(&mut player, Message::TogglePlayUrl);
    assert!(!player.play_url_open);

    let settled = futures::executor::block_on(task_output(task, "play url"));
    let _ = update(&mut player, settled);
    assert_eq!(
        player.pending_position_transitions, 0,
        "the closed panel's settle must still end the hold the submit began"
    );
    assert!(!player.play_url_open);
}

// A settled result for a panel the user closed while the task ran changes
// nothing: it must not reopen the panel or clear a later session's state.
#[test]
fn settled_after_the_panel_closed_is_a_noop() {
    let (_recording, mut player, _state) = player_with_play_url_open();

    let _ = update(&mut player, Message::TogglePlayUrl);
    let epoch = player.play_url_epoch;
    let generation = player.plays_generation.load(Ordering::SeqCst);
    assert_message_schedules_no_work(
        &mut player,
        Message::PlayUrlSettled {
            submission: epoch,
            generation,
            url: "https://example.com/live".to_string(),
            result: Ok(()),
        },
    );
    assert!(!player.play_url_open);

    let _ = update(&mut player, Message::TogglePlayUrl);
    let _ = update(
        &mut player,
        Message::PlayUrlChanged("https://example.com/live".to_string()),
    );
    let _ = update(&mut player, Message::TogglePlayUrl);
    let epoch = player.play_url_epoch;
    let generation = player.plays_generation.load(Ordering::SeqCst);
    assert_message_schedules_no_work(
        &mut player,
        Message::PlayUrlSettled {
            submission: epoch,
            generation,
            url: "https://example.com/live".to_string(),
            result: Err("late failure".to_string()),
        },
    );
    assert!(!player.play_url_open);
    assert_eq!(
        player.play_url_note, None,
        "a settled failure for a closed panel must not surface as a note"
    );
}

// A settle from a submit made before the panel was closed and reopened must
// not touch the new session: its refusal is not this panel's note, and its
// success must not close the reopened panel.
#[test]
fn a_settle_from_before_a_reopen_changes_nothing_in_the_new_session() {
    let (_recording, mut player, _state) = player_with_play_url_open();
    let _ = update(
        &mut player,
        Message::PlayUrlChanged("https://example.com/old".to_string()),
    );
    let _ = update(&mut player, Message::PlayUrlSubmitted);
    let stale = player.play_url_epoch;

    let _ = update(&mut player, Message::TogglePlayUrl);
    let _ = update(&mut player, Message::TogglePlayUrl);
    let _ = update(
        &mut player,
        Message::PlayUrlChanged("https://example.com/new".to_string()),
    );
    let generation = player.plays_generation.load(Ordering::SeqCst);

    let _ = update(
        &mut player,
        Message::PlayUrlSettled {
            submission: stale,
            generation,
            url: "https://example.com/old".to_string(),
            result: Err("stale failure".to_string()),
        },
    );
    assert!(player.play_url_open, "the reopened panel must stay open");
    assert_eq!(player.play_url_url, "https://example.com/new");
    assert_eq!(player.play_url_note, None);

    let _ = update(
        &mut player,
        Message::PlayUrlSettled {
            submission: stale,
            generation,
            url: "https://example.com/old".to_string(),
            result: Ok(()),
        },
    );
    assert!(
        player.play_url_open,
        "an old success must not close the reopened panel"
    );
}

// A settled result for a panel session that replaced the one that submitted
// is dropped: closing and reopening the panel bumps its epoch, so the earlier
// task's outcome cannot close the new session or land as its note, and a
// superseded submit inside one session is dropped the same way.
#[test]
fn settled_from_a_superseded_panel_session_or_submit_is_a_noop() {
    let (_recording, mut player, _state) = player_with_play_url_open();
    let _ = update(
        &mut player,
        Message::PlayUrlChanged("https://example.com/first".to_string()),
    );
    let first = futures::executor::block_on(task_output(
        update(&mut player, Message::PlayUrlSubmitted),
        "play url",
    ));

    // Close and reopen: a fresh session with an empty box and a newer epoch.
    // The first task's success arrives late.
    let _ = update(&mut player, Message::TogglePlayUrl);
    let _ = update(&mut player, Message::TogglePlayUrl);
    let _ = update(
        &mut player,
        Message::PlayUrlChanged("https://example.com/second".to_string()),
    );
    let _ = update(&mut player, first);
    assert!(
        player.play_url_open,
        "a result from the previous session must not close the new one"
    );
    assert_eq!(player.play_url_url, "https://example.com/second");
    assert!(player.play_url_note.is_none());

    // A second submit in this session supersedes the first: the older
    // submit's report must not overwrite the newer attempt's state.
    let superseded = player.play_url_epoch;
    let _ = update(&mut player, Message::PlayUrlSubmitted);
    let generation = player.plays_generation.load(Ordering::SeqCst);
    let _ = update(
        &mut player,
        Message::PlayUrlSettled {
            submission: superseded,
            generation,
            url: "https://example.com/second".to_string(),
            result: Err("the earlier submit failed".to_string()),
        },
    );
    assert!(player.play_url_open);
    assert_eq!(player.play_url_note, None);
    assert_eq!(player.play_url_url, "https://example.com/second");
}

// A settled failure keeps the panel open with the error text as the note,
// and typing clears it.
#[test]
fn settled_failure_keeps_the_panel_open_with_the_report() {
    let (_recording, mut player, _state) = player_with_play_url_open();
    let _ = update(
        &mut player,
        Message::PlayUrlChanged("https://example.com/live".to_string()),
    );

    let epoch = player.play_url_epoch;
    let generation = player.plays_generation.load(Ordering::SeqCst);
    let _ = update(
        &mut player,
        Message::PlayUrlSettled {
            submission: epoch,
            generation,
            url: "https://example.com/live".to_string(),
            result: Err("the backend could not start".to_string()),
        },
    );
    assert!(player.play_url_open);
    assert_eq!(
        player.play_url_note,
        Some("the backend could not start".to_string())
    );

    let _ = update(&mut player, Message::PlayUrlChanged("https://".to_string()));
    assert!(player.play_url_note.is_none());
}

// A remote `play-url` opens the panel seeded with the URL, restoring a shaded
// window and closing another transient panel first, then plays it through the
// panel's own submit: the backend records the URL, the synthetic track names
// it, and the settled success closes the panel with an empty box.
#[test]
fn remote_play_url_opens_the_panel_and_plays_it() {
    let (recording, mut player, state) = player_with_recording();
    player.shaded = true;
    player.about_visible = true;
    player.play_url_note = Some("stale".to_string());
    let url = "https://example.com/live.mp3".to_string();

    let task = update(&mut player, Message::PlayUrlRemote(url.clone()));
    assert!(
        !player.shaded,
        "the remote command must restore a shaded window"
    );
    assert!(player.play_url_open);
    assert!(!player.about_visible, "opening must close the other panels");
    assert_eq!(player.play_url_url, url);
    assert!(player.play_url_note.is_none());

    let settled = futures::executor::block_on(task_output(task, "remote play url"));
    assert!(
        matches!(settled, Message::PlayUrlSettled { result: Ok(()), .. }),
        "the stub backend accepts the URL: {settled:?}"
    );
    let _ = update(&mut player, settled);
    assert!(!player.play_url_open);
    assert!(player.play_url_url.is_empty());
    assert!(player.play_url_note.is_none());
    assert_eq!(player.last_play_url.as_deref(), Some(url.as_str()));
    assert!(
        recording
            .calls()
            .iter()
            .any(|call| call == &AudioCall::Play(url.clone())),
        "the backend must be asked to play the remote URL: {:?}",
        recording.calls()
    );
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some("url:https://example.com/live.mp3")
    );
}

// A remote URL the service refuses leaves the panel open with the same inline
// report a typed URL gets, and the backend is never called.
#[test]
fn remote_play_url_with_an_invalid_scheme_keeps_the_panel_open_with_the_report() {
    let (recording, mut player, _state) = player_with_recording();
    let url = "http://example.com/song.mp3".to_string();

    let task = update(&mut player, Message::PlayUrlRemote(url.clone()));
    let settled = futures::executor::block_on(task_output(task, "remote play url"));
    let Message::PlayUrlSettled {
        result: Err(ref report),
        ..
    } = settled
    else {
        panic!("an http:// URL must be refused: {settled:?}")
    };
    assert_eq!(
        report,
        &format!("preview URL must use the https scheme (got {url:?})")
    );

    let _ = update(&mut player, settled.clone());
    assert!(
        player.play_url_open,
        "a refused remote URL keeps the panel open"
    );
    assert_eq!(player.play_url_note, Some(report.clone()));
    assert_eq!(player.play_url_url, url);
    assert!(
        recording.calls().is_empty(),
        "a refused URL must reach no backend: {:?}",
        recording.calls()
    );
    assert_eq!(player.pending_position_transitions, 0);
}

// A URL is a plain play, not a row: it has no place in the showing list, so
// its natural end must stop rather than adopt that list's first song. Without
// the stop, a finite URL's end silently starts the library's first song.
#[test]
fn a_finished_url_stops_instead_of_playing_the_showing_lists_first_song() {
    let (_recording, mut player, state) = player_with_play_url_open();
    player.songs.items = stepping_songs();
    let url = "https://example.com/episode.mp3".to_string();
    let _ = update(&mut player, Message::PlayUrlChanged(url.clone()));
    let task = update(&mut player, Message::PlayUrlSubmitted);
    let settled = futures::executor::block_on(task_output(task, "play url"));
    let _ = update(&mut player, settled);
    let synthetic = format!("url:{url}");
    assert_eq!(
        state.blocking_lock().current_track.as_deref(),
        Some(synthetic.as_str())
    );

    let finished = drive_playback_finished(&mut player);
    assert!(
        matches!(finished, Message::TransportSettled),
        "a URL end must stop, not select a row: {finished:?}"
    );
    let state = state.blocking_lock();
    assert!(!state.is_playing);
    assert_eq!(state.current_track.as_deref(), Some(synthetic.as_str()));
}

// Opening the panel seeds the box with the last URL a successful play
// recorded, so replaying the same stream needs no retyping. On a fresh
// player there is none and the box is empty (covered above).
#[test]
fn opening_the_play_url_panel_seeds_the_last_played_url() {
    let (mut player, _state) = test_player();
    let url = "https://example.test/radio";
    player.last_play_url = Some(url.to_string());

    let _ = update(&mut player, Message::TogglePlayUrl);

    assert!(player.play_url_open);
    assert_eq!(player.play_url_url, url);
    assert_eq!(player.last_play_url.as_deref(), Some(url));
}

// A successful submit records the URL it played as the last-played URL, so
// closing and reopening the panel shows exactly that URL.
#[test]
fn a_successful_submit_records_the_last_played_url() {
    let (_recording, mut player, _state) = player_with_play_url_open();
    let url = "https://example.test/radio".to_string();
    let _ = update(&mut player, Message::PlayUrlChanged(url.clone()));

    let task = update(&mut player, Message::PlayUrlSubmitted);
    let settled = futures::executor::block_on(task_output(task, "play url"));
    let _ = update(&mut player, settled);

    assert_eq!(player.last_play_url.as_deref(), Some(url.as_str()));
    assert!(!player.play_url_open);

    let _ = update(&mut player, Message::TogglePlayUrl);
    assert_eq!(player.play_url_url, url);
}

// A refused submit leaves the previous last-played URL alone, both as the
// recorded value and as the next open's seed.
#[test]
fn a_failed_submit_keeps_the_previous_last_played_url() {
    let (_recording, mut player, _state) = player_with_play_url_open();
    let previous = "https://example.test/previous";
    player.last_play_url = Some(previous.to_string());
    let refused = "http://example.test/radio".to_string();
    let _ = update(&mut player, Message::PlayUrlChanged(refused.clone()));

    let task = update(&mut player, Message::PlayUrlSubmitted);
    let settled = futures::executor::block_on(task_output(task, "play url"));
    assert!(
        matches!(settled, Message::PlayUrlSettled { result: Err(_), .. }),
        "an http:// URL must be refused: {settled:?}"
    );
    let _ = update(&mut player, settled);

    assert!(player.play_url_open, "a refusal keeps the panel open");
    assert_eq!(player.last_play_url.as_deref(), Some(previous));

    let _ = update(&mut player, Message::TogglePlayUrl);
    let _ = update(&mut player, Message::TogglePlayUrl);
    assert_eq!(player.play_url_url, previous);
}

// A success from an earlier panel session changes neither the recorded
// last-played URL nor the reopened panel.
#[test]
fn a_stale_success_does_not_record_the_last_played_url() {
    let (_recording, mut player, _state) = player_with_play_url_open();
    let previous = "https://example.test/previous";
    player.last_play_url = Some(previous.to_string());
    let stale = player.play_url_epoch;

    let _ = update(&mut player, Message::TogglePlayUrl);
    let _ = update(&mut player, Message::TogglePlayUrl);
    let generation = player.plays_generation.load(Ordering::SeqCst);

    let _ = update(
        &mut player,
        Message::PlayUrlSettled {
            submission: stale,
            generation,
            url: "https://example.test/stale".to_string(),
            result: Ok(()),
        },
    );

    assert!(player.play_url_open, "the reopened panel must stay open");
    assert_eq!(player.last_play_url.as_deref(), Some(previous));
    assert_eq!(player.play_url_url, previous);
}

// A play that a newer play superseded must not be recorded as a success. The
// service's generation guard makes the URL task return `Ok(())` without
// playing anything when another play has already claimed the transport; the
// panel must stay open and the previous last-played URL must stand, exactly
// as for a stale panel session.
#[test]
fn a_url_superseded_by_a_newer_play_records_nothing() {
    let (recording, mut player, _state) = player_with_play_url_open();
    let previous = "https://example.test/previous";
    player.last_play_url = Some(previous.to_string());
    let url = "https://example.test/superseded".to_string();
    let _ = update(&mut player, Message::PlayUrlChanged(url.clone()));

    let task = update(&mut player, Message::PlayUrlSubmitted);
    // A newer play issues its own generation before this URL task runs, so the
    // task's guard is no longer current and the service skips the URL.
    let _newer = RequestGeneration::issue(&player.plays_generation);
    let settled = futures::executor::block_on(task_output(task, "play url"));
    assert!(
        matches!(settled, Message::PlayUrlSettled { result: Ok(()), .. }),
        "a superseded play reports Ok without running: {settled:?}"
    );
    assert!(
        recording.calls().is_empty(),
        "the newer play must keep the URL from reaching the backend: {:?}",
        recording.calls()
    );

    let _ = update(&mut player, settled);
    assert!(
        player.play_url_open,
        "a superseded URL must leave the panel open"
    );
    assert_eq!(player.last_play_url.as_deref(), Some(previous));
}
