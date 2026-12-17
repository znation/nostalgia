//! The OPTIONS menu's `Play URL...` row and its Play URL panel: playing a
//! URL directly through the merged `AppleMusicService::play_url` entry
//! point, so a user can play what the library does not name.
//!
//! The toggle mirrors the Save panels' open path (see
//! [`super::save_list`]): it closes every other transient panel, seeds the
//! box with the last URL played (empty before any success), and focuses the
//! box; while shaded it first restores the window. A blank submit is refused
//! inline (`Type a URL`) without calling the service, and so is a trimmed URL
//! over [`crate::settings::MAX_PLAY_URL_BYTES`] (`URL is too long`) — a
//! successful play would store the URL verbatim as the settings file's
//! `last_play_url=` line, so the refusal lands before any play machinery runs
//! and no URL is recorded. Any other submit runs
//! `play_url` as a [`Task::perform`] task, and the settled message closes the
//! panel on success or keeps it open with the error's text as the panel's
//! inline note — the browse panel's show-the-report behavior, since `play_url`'s
//! validation already names what it refused.

use std::sync::atomic::Ordering;

use iced::Task;

use crate::apple_music::playable_url_refusal;
use crate::settings::{MAX_BOOKMARK_URL_BYTES, MAX_BOOKMARKS, MAX_PLAY_URL_BYTES};
use crate::ui::loading::{RequestGeneration, play_url_failure_report};
use crate::ui::views::PLAY_URL_INPUT_ID;
use crate::ui::views::{
    BOOKMARK_DUPLICATE_NOTE, BOOKMARK_SAVED_NOTE, BOOKMARK_TOO_LONG_NOTE, BOOKMARKS_FULL_NOTE,
    PLAY_URL_EMPTY_NOTE, PLAY_URL_TOO_LONG_NOTE,
};
use crate::ui::{Message, WinampPlayer};

use super::playback::{
    begin_position_transition, end_position_transition, fade, reset_position_readout,
};
use super::{focus_input, restore_window_before};

/// The OPTIONS menu's `Play URL...` row: flip the Play URL panel. Opening
/// closes every other transient panel, seeds the box with
/// [`WinampPlayer::last_play_url`] (empty before any URL succeeds), and focuses
/// the box; while shaded it first restores the window. Closing only clears
/// the flag. The flag is layout-only and not persisted.
pub(in crate::ui) fn toggle_play_url(player: &mut WinampPlayer) -> Task<Message> {
    if player.play_url_open {
        player.play_url_open = false;
        return Task::none();
    }
    player.close_transient_panels();
    player.play_url_epoch += 1;
    player.play_url_open = true;
    player.play_url_url = player.last_play_url.clone().unwrap_or_default();
    player.play_url_note = None;
    restore_window_before(player, focus_input(PLAY_URL_INPUT_ID))
}

/// A keystroke in the Play URL box: store the typed URL and clear the
/// panel's inline note, so the next submit re-asks from a clean slate.
pub(in crate::ui) fn play_url_changed(player: &mut WinampPlayer, text: String) -> Task<Message> {
    player.play_url_url = text;
    player.play_url_note = None;
    Task::none()
}

/// What the shared bookmark save core did with a URL, so the panel button can
/// turn each outcome into its inline note and the remote route can ignore them
/// all.
enum BookmarkOutcome {
    Saved,
    Blank,
    Refused(String),
    Duplicate,
}

/// The save core shared by the Play URL panel's `Bookmark` button and the
/// remote `bookmark <url>` command: trim `url`, refuse a blank value, one the
/// play seam refuses, one longer than [`MAX_BOOKMARK_URL_BYTES`], and a fresh
/// one once the list already holds [`MAX_BOOKMARKS`], then append it to
/// [`WinampPlayer::bookmarks`] in saved order unless an exact entry is already
/// there. The two list bounds keep the player from adding bookmarks without
/// bound, which could otherwise grow the settings file past the loader's read
/// cap and make every later save refuse. It reads and writes only that list,
/// so it works with any panel open or closed and touches no playback, window,
/// or panel state.
fn save_stream_bookmark(player: &mut WinampPlayer, url: &str) -> BookmarkOutcome {
    let url = url.trim();
    if url.is_empty() {
        return BookmarkOutcome::Blank;
    }
    if let Some(refusal) = playable_url_refusal(url) {
        return BookmarkOutcome::Refused(refusal);
    }
    if player.bookmarks.iter().any(|saved| saved == url) {
        return BookmarkOutcome::Duplicate;
    }
    if url.len() > MAX_BOOKMARK_URL_BYTES {
        return BookmarkOutcome::Refused(BOOKMARK_TOO_LONG_NOTE.to_string());
    }
    if player.bookmarks.len() >= MAX_BOOKMARKS {
        return BookmarkOutcome::Refused(BOOKMARKS_FULL_NOTE.to_string());
    }
    player.bookmarks.push(url.to_string());
    BookmarkOutcome::Saved
}

/// The Play URL panel's `Bookmark` button: save the box's trimmed URL as a
/// stream bookmark without playing it. A no-op while the panel is closed. With
/// a blank box the panel keeps its `Type a URL` note; a URL the play seam
/// refuses shows that seam's own wording (so the button and a play agree); a
/// URL already in [`WinampPlayer::bookmarks`] shows `Already bookmarked` and
/// adds no second entry; a URL longer than the bookmark bound shows `URL is too
/// long`, and a list already holding the most bookmarks shows `Bookmark list is
/// full`; neither bound evicts or writes anything. Otherwise the URL is
/// appended in saved order and the panel shows `Bookmarked`. Every branch keeps
/// the panel open and changes no playback, window, or other panel state; the
/// shared save point writes the new list as `bookmark=<url>` rows.
pub(in crate::ui) fn bookmark_url(player: &mut WinampPlayer) -> Task<Message> {
    if !player.play_url_open {
        return Task::none();
    }
    let box_url = player.play_url_url.clone();
    player.play_url_note = Some(match save_stream_bookmark(player, &box_url) {
        BookmarkOutcome::Saved => BOOKMARK_SAVED_NOTE.to_string(),
        BookmarkOutcome::Blank => PLAY_URL_EMPTY_NOTE.to_string(),
        BookmarkOutcome::Refused(refusal) => refusal,
        BookmarkOutcome::Duplicate => BOOKMARK_DUPLICATE_NOTE.to_string(),
    });
    Task::none()
}

/// A remote-control `bookmark <url>` request: save the URL through the panel
/// button's shared core, so the remote route gets the same trim, play-seam
/// validation, duplicate rule, and length/list bounds. It opens, closes, and
/// edits no panel, plays nothing, records no last-played URL, and schedules no
/// work; a blank, refused, duplicate, over-long, or full-list URL changes
/// nothing.
pub(in crate::ui) fn bookmark_stream_url(player: &mut WinampPlayer, url: &str) -> Task<Message> {
    save_stream_bookmark(player, url);
    Task::none()
}

/// Enter or the panel's `Save` button: with a blank box keep the panel open
/// with the `Type a URL` note and call nothing; with a trimmed URL over
/// [`MAX_PLAY_URL_BYTES`] keep it open with the `URL is too long` note and
/// call nothing — a successful play would store the URL verbatim as the
/// settings file's `last_play_url=` line, and an unbounded URL could carry the
/// file past the loader's read cap and make every later save refuse, so the
/// refusal lands before any play machinery runs. The remote `play-url` route
/// needs no refusal of its own: its wire line must fit the remote-control
/// command cap, so the URL it can carry is below this bound (pinned by
/// `the_play_url_cap_sits_above_the_longest_url_the_wire_can_carry` in
/// `src/ipc/tests.rs`). Otherwise play the trimmed URL through
/// `AppleMusicService::play_url` as a task mapped to
/// [`Message::PlayUrlSettled`]. The clone-then-perform shape the other
/// service calls use — the future moves `service` and the URL, while the
/// mapping closure echoes a failure to stderr in the transport failures'
/// report shape before the settled message carries the same text to the
/// panel.
///
/// The play replaces the loaded preview exactly as a row selection does, so
/// it takes the steps the selection's `begin_play` takes: end a running
/// fade-out and re-send the saved volume (a URL played mid-fade must not be
/// faded down and stopped by the countdown), reset the position readout
/// (bumping its epoch, so in-flight replies the previous source issued cannot
/// land), and hold the one-second poll for the play;
/// [`play_url_settled`] ends the hold either way, so a refusal's readout
/// re-fills from whatever the backend still plays within a tick.
pub(in crate::ui) fn play_url_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.play_url_open {
        return Task::none();
    }
    let url = player.play_url_url.trim().to_string();
    if url.is_empty() {
        player.play_url_note = Some(PLAY_URL_EMPTY_NOTE.to_string());
        return Task::none();
    }
    if url.len() > MAX_PLAY_URL_BYTES {
        player.play_url_note = Some(PLAY_URL_TOO_LONG_NOTE.to_string());
        return Task::none();
    }
    // A URL play is a play like any selection: a fade-out still running must
    // not keep lowering the volume and stop the new audio, so end it and
    // restore the saved volume first.
    fade::cancel_fade_out(player);
    reset_position_readout(player);
    begin_position_transition(player);
    player.play_url_epoch += 1;
    let submission = player.play_url_epoch;
    // A later submit must win even when this task is polled after it: both
    // reach the service's transport lock in either order, so the service gets
    // the same generation guard a row selection's play uses.
    let generation = RequestGeneration::issue(&player.plays_generation);
    let issued = generation.issued();
    let service = player.apple_music_service.clone();
    let log_url = url.clone();
    Task::perform(
        async move {
            service
                .play_url(&url, || generation.is_current())
                .await
                .map_err(|err| err.to_string())
        },
        move |settled| {
            if let Err(report) = &settled {
                eprintln!("{}", play_url_failure_report(&log_url, report));
            }
            Message::PlayUrlSettled {
                submission,
                generation: issued,
                url: log_url,
                result: settled,
            }
        },
    )
}

/// A remote-control play-url request: open the Play URL panel seeded with the
/// URL and submit it through the panel's own path, so the remote route gets the
/// same inline failure report and successful close a typed URL gets.
///
/// Opening mirrors [`toggle_play_url`]: every other transient panel closes
/// first, and while shaded the window is restored through
/// [`restore_window_before`] before the submit. The box is seeded before
/// [`play_url_submitted`] so the task it starts plays exactly this URL, and the
/// epoch is bumped first so a settle left over from an earlier panel session
/// cannot touch this one.
pub(in crate::ui) fn play_url_remote(player: &mut WinampPlayer, url: String) -> Task<Message> {
    player.close_transient_panels();
    player.play_url_open = true;
    player.play_url_url = url;
    player.play_url_note = None;
    player.play_url_epoch += 1;
    let submit = play_url_submitted(player);
    restore_window_before(player, submit)
}

/// One settled `play_url` call. It ends the poll hold the submit began —
/// unconditionally, like the play completion's own transition end, so a
/// settle the user superseded cannot leave the count stuck above zero. A
/// result for a closed panel, or one whose `submission` no longer matches
/// `WinampPlayer::play_url_epoch` (the panel was reopened, or a newer submit
/// replaced it), changes no panel state: it must not close a later session's
/// panel, surface its refusal, or clear its box; it also records no
/// last-played URL. On `Ok` the matching submission's panel closes, the box
/// clears, and `url` becomes [`WinampPlayer::last_play_url`]; on `Err` it
/// stays open with the error's text as its inline note and the prior
/// last-played URL stays. `generation` guards the success: `play_url` answers
/// `Ok(())` without playing when a newer play superseded this task, so an `Ok`
/// whose generation is no longer the latest changes no panel state and
/// records no URL, like the `TrackPlayed` completion a newer selection
/// superseded.
pub(in crate::ui) fn play_url_settled(
    player: &mut WinampPlayer,
    submission: u64,
    generation: u64,
    url: String,
    settled: Result<(), String>,
) -> Task<Message> {
    end_position_transition(player);
    if !player.play_url_open || submission != player.play_url_epoch {
        return Task::none();
    }
    match settled {
        Ok(()) if generation == player.plays_generation.load(Ordering::SeqCst) => {
            player.play_url_open = false;
            player.play_url_url.clear();
            player.play_url_note = None;
            player.last_play_url = Some(url);
        }
        Ok(()) => {}
        Err(report) => {
            player.play_url_note = Some(report);
        }
    }
    Task::none()
}
