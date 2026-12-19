//! The File info panel's backing handlers: the note flow behind its `Edit note`
//! button — the naming panel, its typed text, and the note write the submit
//! publishes — the cover-art fetch that fills the panel's image, and the
//! `Artist:`/`Album:` navigation buttons that jump the library to the row a
//! resolved name carries. The
//! panel's own toggle lives in `window` ([`super::window::toggle_file_info`]).

use std::collections::{BTreeMap, BTreeSet};

use iced::Task;

use super::browse::selection::{album_selected, artist_selected};
use super::browse::showing_album_list;
use super::focus_input;
use super::window::close_file_info;
use crate::settings::MAX_NOTE_BYTES;
use crate::ui::views;
use crate::ui::{Message, WinampPlayer};

/// The File info panel's `Edit note` button: flip the transient Edit note
/// naming panel over the File info panel. Opening needs the track
/// [`WinampPlayer::file_info_track_id`] resolves (the File info panel only
/// opens with one, so this can only fail after the panel's track vanished);
/// without one the flag stays as it was. Opening records that id as
/// [`WinampPlayer::note_edit_track_id`], so the submit saves to the song the
/// box named, and prefills the box with the track's saved note — an empty box
/// when none is saved — then focuses and selects it. Closing only clears the
/// flag: the File info flag stays up, so the panel lands back on File info.
/// The flag is layout-only and not persisted.
pub(in crate::ui) fn toggle_note_edit(player: &mut WinampPlayer) -> Task<Message> {
    player.note_edit_note = None;
    if player.note_edit_open {
        player.note_edit_open = false;
        player.note_edit_track_id = None;
        return Task::none();
    }
    let Some(id) = player.file_info_track_id() else {
        return Task::none();
    };
    player.note_edit_text = {
        let state = player.state.blocking_lock();
        state.notes.get(&id).cloned().unwrap_or_default()
    };
    player.note_edit_track_id = Some(id);
    player.note_edit_open = true;
    focus_input(views::NOTE_EDIT_INPUT_ID)
}

/// A keystroke in the Edit note box: store the typed text and clear the box's
/// refusal note, so the next submit re-asks from a clean slate.
pub(in crate::ui) fn note_edit_changed(player: &mut WinampPlayer, text: String) -> Task<Message> {
    player.note_edit_text = text;
    player.note_edit_note = None;
    Task::none()
}

/// Enter or `Save` in the Edit note box: with the panel open, take the id the
/// box was opened for ([`WinampPlayer::note_edit_track_id`], resolved then, so
/// a track advance or a list refetch that drops the selection while the box
/// holds cannot move the note to another song), close the box (landing back
/// on File info), and dispatch [`Message::SaveNote`] with the typed text. A
/// trimmed note carrying a `\n` or `\r` keeps the box open with
/// [`views::NOTE_EDIT_LINE_BREAK_NOTE`] instead: the settings file stores each
/// note on one `note-<id>=` row, and letting the writer flatten the break
/// would make the saved note differ from the one this box accepted. A trimmed
/// note over [`MAX_NOTE_BYTES`] keeps the box open with
/// [`views::NOTE_EDIT_TOO_LONG_NOTE`] instead: the settings store refuses a
/// save that would carry the file over the loader's read cap, so a note that
/// long would make every later save refuse. No
/// recorded id closes the box without writing; the user reopens it for
/// whatever File info names next.
pub(in crate::ui) fn note_edit_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.note_edit_open {
        return Task::none();
    }
    let trimmed = player.note_edit_text.trim();
    if trimmed.contains(['\n', '\r']) {
        player.note_edit_note = Some(views::NOTE_EDIT_LINE_BREAK_NOTE);
        return Task::none();
    }
    if trimmed.len() > MAX_NOTE_BYTES {
        player.note_edit_note = Some(views::NOTE_EDIT_TOO_LONG_NOTE);
        return Task::none();
    }
    player.note_edit_open = false;
    player.note_edit_note = None;
    let Some(id) = player.note_edit_track_id.take() else {
        return Task::none();
    };
    let text = std::mem::take(&mut player.note_edit_text);
    crate::ui::update(player, Message::SaveNote { id, text })
}

/// The note write itself: store `text` as song `id`'s note, or remove the
/// song's note when the text is empty or blank (a cleared box submitted is
/// the deletion). The shared state lock is the only writer, and the persist
/// after `update` turns the map change into the file's `note-<id>=` row —
/// a note equal to the saved one writes nothing, like every other unchanged
/// message. Both branches bump [`WinampPlayer::note_revision`], so the song
/// lists' row cache rebuilds and the rows' trailing ` N` marker follows the
/// save on the next view. The Edit note box's submit and the remote `set-note`
/// command's handler both call this.
pub(in crate::ui) fn save_note(
    player: &mut WinampPlayer,
    id: String,
    text: String,
) -> Task<Message> {
    let note = text.trim().to_string();
    // Bump the row cache's note revision before taking the shared lock: the
    // guard below borrows the player, and every write — insert or remove —
    // revises the revision the song rows' cache keys carry.
    player.note_revision += 1;
    let mut state = player.state.blocking_lock();
    if note.is_empty() {
        state.notes.remove(&id);
    } else {
        state.notes.insert(id, note);
    }
    Task::none()
}

/// The song ids carrying a saved non-blank note — the rows the song lists'
/// trailing ` N` marker draws on. The browse views take the result as an
/// owned snapshot: the shared state lock only hands out short-lived guards,
/// and the built row list outlives the arm that took it, so the view tree
/// owns the ids instead of borrowing the map. A blank entry — only a
/// hand-edited settings file can hold one; [`save_note`] trims and deletes
/// blanks — draws no marker.
pub(in crate::ui) fn noted_song_ids(notes: &BTreeMap<String, String>) -> BTreeSet<String> {
    notes
        .iter()
        .filter(|(_, note)| !note.trim().is_empty())
        .map(|(id, _)| id.clone())
        .collect()
}

/// The remote `set-note` command: store the trimmed text as the note of the
/// song `WinampPlayer::file_info_track_id` resolves — the showing song list's
/// selected row, otherwise the current track — through [`save_note`], so the
/// trim, replacement, and persistence rules are the Edit note box's. It never
/// opens, closes, or edits either note panel, moves the selection or view, or
/// changes playback; with no target it writes nothing.
pub(in crate::ui) fn set_note_remote(player: &mut WinampPlayer, text: &str) -> Task<Message> {
    let Some(id) = player.file_info_track_id() else {
        return Task::none();
    };
    save_note(player, id, text.to_string())
}

/// The remote `clear-note` command: remove the note of the song
/// `WinampPlayer::file_info_track_id` resolves through [`save_note`]'s blank
/// write, so the deletion and persistence rules are the Edit note box's. It
/// never opens, closes, or edits either note panel, moves the selection or
/// view, or changes playback; with no target, or a target that has no note, it
/// writes nothing.
pub(in crate::ui) fn clear_note_remote(player: &mut WinampPlayer) -> Task<Message> {
    let Some(id) = player.file_info_track_id() else {
        return Task::none();
    };
    save_note(player, id, String::new())
}

/// The File info panel's `Artist:` navigation button: jump the library to the
/// artist the line names. The message carries the artists-list row
/// `WinampPlayer::file_info_artist_target` resolved — its epoch and index —
/// and this handler re-checks the target against the list before acting: a
/// stale epoch or an out-of-range index changes nothing at all — the panel
/// stays open, no fetch is issued, the view stays. A live target closes the
/// panel through [`close_file_info`] (exactly as Alt+3's close does, Edit note
/// state included) and delegates to the artists list's row-press handler
/// [`artist_selected`], so the Albums/Songs transition, the fetch, and its
/// staleness checks behave exactly as pressing the same row from the Artists
/// list does.
pub(in crate::ui) fn file_info_artist(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    if player.artists.select(epoch, index).is_none() {
        return Task::none();
    }
    close_file_info(player);
    artist_selected(player, epoch, index)
}

/// The File info panel's `Album:` navigation button: the album twin of
/// [`file_info_artist`] against the album list the current view resolves —
/// the same `showing_album_list`-or-`albums` choice `album_at` applies, so
/// the target's epoch names the list the delegated press reads. A stale epoch
/// or out-of-range index changes nothing; a live target closes the panel and
/// delegates to [`album_selected`], fetching the album's songs under its
/// existing staleness and epoch checks.
pub(in crate::ui) fn file_info_album(
    player: &mut WinampPlayer,
    epoch: u64,
    index: usize,
) -> Task<Message> {
    let albums = showing_album_list(player).unwrap_or(&player.albums);
    if albums.select(epoch, index).is_none() {
        return Task::none();
    }
    close_file_info(player);
    album_selected(player, epoch, index)
}

/// Starts the File info panel's cover-art fetch when the panel's track names
/// an artwork URL the cache has not looked up yet, and returns `None` when
/// there is nothing to schedule. An absent URL or an already-cached one —
/// including a remembered permanent failure — starts no fetch, so reopening
/// the panel is cheap and a dead URL is not retried. A transient failure
/// releases the claim instead of recording a miss, so the next open retries
/// it. `None` rather than `Task::none()` is what lets a caller batch the fetch
/// beside work it already has without turning "nothing to do" into a
/// non-empty task.
pub(in crate::ui) fn request_artwork(player: &mut WinampPlayer) -> Option<Task<Message>> {
    let url = player.file_info_artwork_url()?;
    if !player.artwork.begin(&url) {
        return None;
    }
    let fetch_url = url.clone();
    Some(Task::perform(
        crate::artwork::load(fetch_url),
        move |result| Message::ArtworkLoaded { url, result },
    ))
}

/// One settled cover-art fetch: record the handle, or a permanent failure as a
/// cache miss, so the open panel draws again with the image when it arrived and
/// stays text-only when it did not. A transient failure only releases the
/// claim, so a network blip does not suppress the cover for the rest of the
/// session; the panel's next open fetches it again. Either failure prints one
/// [`artwork_failure_report`] line, because the panel itself only goes
/// text-only and the user otherwise has no clue why the cover is missing.
pub(in crate::ui) fn artwork_loaded(
    player: &mut WinampPlayer,
    url: String,
    result: Result<iced::widget::image::Handle, crate::artwork::ArtworkFailure>,
) -> Task<Message> {
    match result {
        Ok(handle) => player.artwork.record(url, Some(handle)),
        Err(failure) => {
            eprintln!("{}", artwork_failure_report(&url, &failure));
            if failure.is_retryable() {
                player.artwork.release(&url);
            } else {
                player.artwork.record(url, None);
            }
        }
    }
    Task::none()
}

/// Formats the one-line stderr report for a failed cover-art fetch: the URL is
/// escaped with `Debug` because it is untrusted API input, and the trailing
/// clause says whether another open will retry it, since a permanent failure
/// hides that cover for the rest of the session. Pure, like the other report
/// formatters, so the wording is testable without capturing stderr.
fn artwork_failure_report(url: &str, failure: &crate::artwork::ArtworkFailure) -> String {
    let retry = if failure.is_retryable() {
        "; the next File info open will try again"
    } else {
        "; it will not be retried"
    };
    format!("cover art for {url:?} could not be loaded: {failure}{retry}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artwork::ArtworkFailure;

    #[test]
    fn artwork_failure_report_names_the_url_and_whether_it_will_be_retried() {
        let url = "https://example.test/art.jpg";
        assert_eq!(
            artwork_failure_report(url, &ArtworkFailure::transient("timed out")),
            "cover art for \"https://example.test/art.jpg\" could not be loaded: timed out; \
             the next File info open will try again"
        );
        assert_eq!(
            artwork_failure_report(url, &ArtworkFailure::permanent("HTTP 404")),
            "cover art for \"https://example.test/art.jpg\" could not be loaded: HTTP 404; \
             it will not be retried"
        );
    }

    #[test]
    fn artwork_failure_report_escapes_control_characters_in_the_url() {
        let report = artwork_failure_report(
            "https://example.test/art\u{1b}[2J.jpg",
            &ArtworkFailure::permanent("HTTP 404"),
        );
        assert!(!report.contains('\u{1b}'), "{report:?}");
        assert!(report.contains("\\u{1b}"), "{report:?}");
    }
}
