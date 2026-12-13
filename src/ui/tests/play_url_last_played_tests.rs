//! The last-played URL a successful submit records and a reopened panel
//! seeds its box with, including the refusal, stale-session, and
//! superseded-play cases that leave it alone.

use std::sync::atomic::Ordering;

use super::play_url_tests::player_with_play_url_open;
use super::*;

// Opening the panel seeds the box with the last URL a successful play
// recorded, so replaying the same stream needs no retyping. On a fresh
// player there is none and the box is empty (covered by
// `toggle_play_url_opens_the_panel_and_closes_the_others` in `play_url_tests`).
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
