//! The Preferences panel's key-binding row: the action pick, the new-binding
//! box, and its `Set`, `Clear`, `Default`, and `Reset all` buttons. The
//! handlers edit the running keymap through the same validator the saved
//! `key-<action>=` rows use. The panel's open/close script and the other rows
//! live in the parent [`super`].

use iced::Task;

use crate::settings::keymap::{ACTIONS, KeyBindingProblem};
use crate::ui::views::{
    PREFERENCES_KEY_CLAIMED_NOTE, PREFERENCES_KEY_EMPTY_NOTE, PREFERENCES_KEY_MALFORMED_NOTE,
};
use crate::ui::{Message, WinampPlayer};

/// A press on the Preferences key row's action pick list: select a
/// configurable action. A name outside [`ACTIONS`] changes nothing. A known
/// pick clears the new-binding box and note, like the other rows' changes.
pub(in crate::ui) fn preferences_key_action_picked(
    player: &mut WinampPlayer,
    action: &'static str,
) -> Task<Message> {
    if !player.preferences_open || !ACTIONS.iter().any(|definition| definition.name == action) {
        return Task::none();
    }
    player.preferences_key_action = action;
    player.preferences_key_text.clear();
    player.preferences_key_note = None;
    Task::none()
}

/// A keystroke in the Preferences key row's new-binding box: store the typed
/// text and clear the row's note, so the next submit re-asks from a clean
/// slate.
pub(in crate::ui) fn preferences_key_binding_changed(
    player: &mut WinampPlayer,
    text: String,
) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    player.preferences_key_text = text;
    player.preferences_key_note = None;
    Task::none()
}

/// Enter in the key row's new-binding box or a press on `Set`: bind the
/// selected action through [`crate::settings::keymap::Keymap::set`], the same
/// parser and refusal rules the `key-<action>=` rows use. The change applies
/// to the running window at once because the shortcut mapper reads
/// [`WinampPlayer::keymap`]. An empty box binds nothing and shows
/// [`PREFERENCES_KEY_EMPTY_NOTE`]; a malformed keysym or one another saved
/// override claims shows the matching note and leaves the map alone. An
/// accepted binding clears the box and note.
pub(in crate::ui) fn preferences_key_binding_submitted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    let trimmed = player.preferences_key_text.trim();
    if trimmed.is_empty() {
        player.preferences_key_note = Some(PREFERENCES_KEY_EMPTY_NOTE.to_string());
        return Task::none();
    }
    match player.keymap.set(player.preferences_key_action, trimmed) {
        Ok(()) => {
            player.preferences_key_text.clear();
            player.preferences_key_note = None;
        }
        Err(KeyBindingProblem::AlreadyClaimed { action }) => {
            player.preferences_key_note = Some(format!("{PREFERENCES_KEY_CLAIMED_NOTE} {action}"));
        }
        Err(KeyBindingProblem::MalformedKeysym | KeyBindingProblem::UnknownAction) => {
            player.preferences_key_note = Some(PREFERENCES_KEY_MALFORMED_NOTE.to_string());
        }
    }
    Task::none()
}

/// A press on the key row's `Clear`: unbind the selected action with an empty
/// override, leaving every other action's override untouched, and clear the
/// box and note.
pub(in crate::ui) fn preferences_key_binding_cleared(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    let _ = player.keymap.set(player.preferences_key_action, "");
    player.preferences_key_text.clear();
    player.preferences_key_note = None;
    Task::none()
}

/// A press on the key row's `Default`: drop the selected action's saved
/// override, restoring its classic binding and leaving the other overrides
/// alone, and clear the box and note.
pub(in crate::ui) fn preferences_key_binding_defaulted(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    player.keymap.clear_override(player.preferences_key_action);
    player.preferences_key_text.clear();
    player.preferences_key_note = None;
    Task::none()
}

/// A press on the key row's `Reset all`: drop every saved override, restoring
/// the whole classic table, and clear the box and note.
pub(in crate::ui) fn preferences_keymap_reset(player: &mut WinampPlayer) -> Task<Message> {
    if !player.preferences_open {
        return Task::none();
    }
    player.keymap.clear_overrides();
    player.preferences_key_text.clear();
    player.preferences_key_note = None;
    Task::none()
}

/// The remote `reset-keys` command: drop every saved override through
/// [`crate::settings::keymap::Keymap::clear_overrides`], the same step the key
/// row's `Reset all` runs, with no panel guard and no panel-state writes —
/// unlike the panel handler it leaves the row's box text and note alone, so a
/// remote press never reads or touches the Preferences panel. Playback, the
/// saved lists, notes, bookmarks, and every other setting stay untouched, and
/// an open panel stays open with its row unchanged; the emptied map reaches
/// the settings snapshot at the next save, and a map with no overrides
/// changes nothing.
pub(in crate::ui) fn reset_keys_remote(player: &mut WinampPlayer) -> Task<Message> {
    player.keymap.clear_overrides();
    Task::none()
}

/// The remote `set-key` command: bind one action through
/// [`crate::settings::keymap::Keymap::set`], the same validator the key row's
/// `Set` and the saved `key-<action>=` rows use, with no panel guard and no
/// panel-state writes — unlike the panel handler it leaves the row's box text
/// and note alone, so a remote press never reads or touches the Preferences
/// panel. The value is the `action=keysym` pair the settings file stores,
/// split on its first `=` with both sides trimmed; a value with no `=` — the
/// wire seam accepts any text, so a hand-built line can carry one — changes
/// nothing and reports. On a refusal — an unknown action, a malformed
/// keysym, or a chord another saved override claims — one stderr line names
/// the problem and the map stays untouched; an accepted binding applies to
/// the running window at once because the shortcut mapper reads
/// [`WinampPlayer::keymap`], and reaches the settings snapshot at the next
/// save, the same write that carries `--reset-keys`' emptiness. Playback, the
/// saved lists, notes, bookmarks, and every other setting stay untouched.
pub(in crate::ui) fn set_key_remote(player: &mut WinampPlayer, text: &str) -> Task<Message> {
    let Some((action, keysym)) = text.split_once('=') else {
        eprintln!("{}", set_key_pair_report(text));
        return Task::none();
    };
    let (action, keysym) = (action.trim(), keysym.trim());
    if let Err(problem) = player.keymap.set(action, keysym) {
        eprintln!("{}", set_key_refusal_report(action, keysym, problem));
    }
    Task::none()
}

/// The one stderr line the remote `set-key` command prints for a value with
/// no `=`: the typed value is escaped like the CLI refusals escape command
/// text, and the line says the map is untouched. Pure, so the wording is
/// testable without a player.
pub(in crate::ui) fn set_key_pair_report(value: &str) -> String {
    format!("set-key: {value:?} is not an action=keysym value, so no binding changes")
}

/// The one stderr line the remote `set-key` command prints when
/// [`crate::settings::keymap::Keymap::set`] refused the binding: names the
/// typed sides and which of the three rules it broke, mirroring the loader's
/// `key-<action>=` row reports in one line. Pure, so the wording is testable
/// without a player.
pub(in crate::ui) fn set_key_refusal_report(
    action: &str,
    keysym: &str,
    problem: KeyBindingProblem,
) -> String {
    match problem {
        KeyBindingProblem::UnknownAction => {
            format!("set-key: {action:?} names an unknown action, so no binding changes")
        }
        KeyBindingProblem::MalformedKeysym => format!(
            "set-key: the {action:?} value {keysym:?} is not a valid keysym (one \
             non-control, non-whitespace character or a named key, optionally \
             prefixed by ctrl+ (or control+), shift+, alt+, and logo+ (or cmd+), \
             each at most once), so no binding changes"
        ),
        KeyBindingProblem::AlreadyClaimed { action: holder } => format!(
            "set-key: the {action:?} value {keysym:?} is already claimed by the \
             {holder:?} override, so no binding changes"
        ),
    }
}
