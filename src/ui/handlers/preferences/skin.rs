//! The Preferences panel's skin-file row: the typed text, the bounded check
//! that saves a readable pack's canonical path, and the panel-independent
//! remote `set-skin` and `clear-skin` commands. Each check and remote command
//! bumps the skin epoch, so a superseded check cannot overwrite a newer pick.
//! The panel's open/close script and the other rows live in the parent
//! [`super`].

use std::path::Path;
use std::time::Duration;

use iced::Task;

use crate::ui::views::{
    PREFERENCES_SKIN_FAILURE_NOTE, PREFERENCES_SKIN_LINE_BREAK_NOTE, PREFERENCES_SKIN_PENDING_NOTE,
    PREFERENCES_SKIN_RESTART_NOTE,
};
use crate::ui::{Message, WinampPlayer};

/// A keystroke in the Preferences skin-file box: store the typed text and
/// clear the row's inline note, so the next submit re-asks from a clean
/// slate.
pub(in crate::ui) fn preferences_skin_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    player.preferences_skin_text = text;
    player.preferences_skin_note = None;
    Task::none()
}

/// Enter in the Preferences skin-file box: trim the text, then check the pack.
/// An empty box clears the saved path at once. A trimmed path carrying a `\n`
/// or `\r` keeps the panel open with [`PREFERENCES_SKIN_LINE_BREAK_NOTE`] and
/// starts no check: the settings file stores the path on one `skin=` row, so
/// the writer would flatten the break and the next launch would read back a
/// different path. The refusal still bumps the check epoch, so a check an
/// earlier submit started cannot overwrite its note. A non-empty path is
/// checked on a task, not here: the read can involve up to 64 MiB and the
/// unzip and BMP decode run over every recognized entry, so a large pack — or
/// a filesystem read that hangs — would otherwise stall the window with no
/// deadline. [`preferences_skin_settled`] applies the answer; a
/// [`PREFERENCES_SKIN_PENDING_NOTE`] shows while it is in flight. A readable
/// `.wsz` pack saves its canonical absolute path, so a relative path typed here
/// still names the pack at the next launch from another directory; a path that
/// cannot be read keeps the previous pick. Every outcome leaves the panel open,
/// and an accepted or cleared path shows [`PREFERENCES_SKIN_RESTART_NOTE`]
/// because the palette was installed before the first view. A failure names the
/// reason after [`PREFERENCES_SKIN_FAILURE_NOTE`] (a read error also names the
/// path), like the device row's note. Each submit
/// bumps [`WinampPlayer::preferences_skin_epoch`] so a check superseded by a
/// newer one changes nothing.
pub(in crate::ui) fn preferences_skin_submitted(player: &mut WinampPlayer) -> Task<Message> {
    preferences_skin_submitted_with(player, crate::skin::LOAD_TIMEOUT, |path| {
        crate::skin::load_file(path).map(|_skin| ())
    })
}

/// [`preferences_skin_submitted`] with its load and bound injected, so a test
/// can prove a load that never returns is reported as a failed check instead
/// of leaving the row pending forever.
pub(in crate::ui) fn preferences_skin_submitted_with(
    player: &mut WinampPlayer,
    timeout: Duration,
    load: impl FnOnce(&Path) -> Result<(), crate::skin::SkinError> + Send + 'static,
) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    let trimmed = player.preferences_skin_text.trim();
    player.preferences_skin_epoch += 1;
    if trimmed.contains(['\n', '\r']) {
        player.preferences_skin_note = Some(PREFERENCES_SKIN_LINE_BREAK_NOTE.to_string());
        return Task::none();
    }
    if trimmed.is_empty() {
        player.skin_path = None;
        player.preferences_skin_note = Some(PREFERENCES_SKIN_RESTART_NOTE.to_string());
        return Task::none();
    }
    let epoch = player.preferences_skin_epoch;
    let path = trimmed.to_string();
    player.preferences_skin_note = Some(PREFERENCES_SKIN_PENDING_NOTE.to_string());
    let request = path.clone();
    Task::perform(
        async move { crate::skin::canonical_pack_path_within(Path::new(&request), timeout, load) },
        move |result| {
            let saved_path = match &result {
                Ok(canonical) => canonical.to_string_lossy().into_owned(),
                Err(_) => path,
            };
            Message::PreferencesSkinSettled {
                epoch,
                path: saved_path,
                result: result.map(|_| ()),
            }
        },
    )
}

/// A skin check's reply: `epoch` is the check's
/// [`WinampPlayer::preferences_skin_epoch`] and `path` the pick it was issued
/// for and, on success, the canonical path the check read. A reply a newer check
/// superseded changes nothing. A success saves the path with the restart note; a
/// failure keeps the previous pick and draws the pack's error. The panel stays
/// open whether it was still open or not: a note set while the panel is closed is
/// cleared by the next open.
pub(in crate::ui) fn preferences_skin_settled(
    player: &mut WinampPlayer,
    epoch: u64,
    path: String,
    result: Result<(), crate::skin::SkinError>,
) -> Task<Message> {
    if epoch != player.preferences_skin_epoch {
        return Task::none();
    }
    match result {
        Ok(()) => {
            player.skin_path = Some(path);
            player.preferences_skin_note = Some(PREFERENCES_SKIN_RESTART_NOTE.to_string());
        }
        Err(error) => {
            player.preferences_skin_note =
                Some(format!("{PREFERENCES_SKIN_FAILURE_NOTE}: {error}"));
        }
    }
    Task::none()
}

/// The remote `set-skin` command: store the canonical absolute path the client
/// read and decoded as the saved pack, and bump
/// [`WinampPlayer::preferences_skin_epoch`] so a Preferences skin check already
/// in flight cannot later overwrite it. The palette is installed at the next
/// launch; the running window keeps the one it has. It never opens, closes, or
/// edits the Preferences panel or its skin box and note, and the shared persist
/// sweep writes the changed `skin=` line.
pub(in crate::ui) fn set_skin_remote(player: &mut WinampPlayer, path: &str) -> Task<Message> {
    player.skin_path = Some(path.to_string());
    player.preferences_skin_epoch += 1;
    Task::none()
}

/// The remote `clear-skin` command: drop the saved pack, returning to the base
/// palette at the next launch exactly as an empty Preferences skin box does.
/// It bumps [`WinampPlayer::preferences_skin_epoch`], so a check in flight
/// cannot restore a path after the clear, and never opens, closes, or edits the
/// panel or its skin box and note. The shared persist sweep drops the file's
/// `skin=` line.
pub(in crate::ui) fn clear_skin_remote(player: &mut WinampPlayer) -> Task<Message> {
    player.skin_path = None;
    player.preferences_skin_epoch += 1;
    Task::none()
}
