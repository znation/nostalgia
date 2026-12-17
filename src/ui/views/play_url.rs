//! The transient Play URL panel: a modal overlay over the normal-mode screen
//! whose box carries a URL to play directly, the user-facing entry to
//! [`crate::apple_music::AppleMusicService::play_url`] — a way to play what
//! the library does not name, such as an internet radio stream.

use iced::Element;

use crate::ui::Message;

use super::modal::{NamingPanel, view_naming_panel};

/// The Play URL box's widget id, so the panel can focus it on opening.
pub const PLAY_URL_INPUT_ID: &str = "nostalgia-play-url";

/// The panel's note for a blank box: Enter or `Save` keeps the panel open
/// and asks for a URL instead of calling the service with nothing.
pub const PLAY_URL_EMPTY_NOTE: &str = "Type a URL";

/// The panel's note when the box is submitted with a URL longer than the
/// play-URL bound ([`crate::settings::MAX_PLAY_URL_BYTES`]): a successful play
/// would store the URL verbatim as the settings file's `last_play_url=` line,
/// and an unbounded URL could carry the file past the loader's read cap and
/// make every later save refuse. The submit refuses such a URL with this note
/// before any play machinery runs; nothing plays and nothing is recorded.
pub const PLAY_URL_TOO_LONG_NOTE: &str = "URL is too long";

/// The panel's note after `Bookmark` saved the box's URL. The URL is kept even
/// when it has not been played; a relaunch restores it as a saved stream
/// bookmark.
pub const BOOKMARK_SAVED_NOTE: &str = "Bookmarked";

/// The panel's note when `Bookmark` is pressed on a URL already saved. The
/// list keeps one entry per URL, so nothing is written twice.
pub const BOOKMARK_DUPLICATE_NOTE: &str = "Already bookmarked";

/// The panel's note when `Bookmark` is pressed on a URL longer than the
/// bookmark URL bound. Such a URL is not saved, so the saved list stays within
/// its bounds.
pub const BOOKMARK_TOO_LONG_NOTE: &str = "URL is too long";

/// The panel's note when `Bookmark` is pressed while the saved list already
/// holds the most bookmarks it may keep. Nothing is saved or evicted.
pub const BOOKMARKS_FULL_NOTE: &str = "Bookmark list is full";

/// The panel's wording and messages, as the shared naming panel draws them.
/// No `Delete` message: a URL is played, never deleted from here, so the row
/// reads `Save` / `Bookmark` / `Close`.
const NAMING: NamingPanel = NamingPanel {
    heading: "PLAY URL",
    placeholder: "https:// URL",
    input_id: PLAY_URL_INPUT_ID,
    on_input: Message::PlayUrlChanged,
    submit: Message::PlayUrlSubmitted,
    delete: None,
    extra: Some(("Bookmark", Message::BookmarkUrl)),
    close: Message::TogglePlayUrl,
};

/// Stacks the transient Play URL panel over `base`.
///
/// The panel is modal (see [`view_naming_panel`] and the
/// [`super::modal::modal_overlay`] it wraps): `Close` and the backdrop each
/// publish [`Message::TogglePlayUrl`], while `Save` and Enter in the box
/// publish [`Message::PlayUrlSubmitted`] and `Bookmark` publishes
/// [`Message::BookmarkUrl`]. The box shows the typed `url` and `note`, an
/// inline message a refused submit or bookmark stored — `Type a URL` for a
/// blank box, the service's `play_url` error text for a URL the seam refuses,
/// `Bookmarked` or `Already bookmarked` for the bookmark button; `None`
/// draws no note, as on opening. No playback state is touched here; the
/// handlers play or save the URL.
pub fn view_play_url_overlay<'a>(
    base: Element<'a, Message>,
    url: &'a str,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    view_naming_panel(NAMING, base, url, note)
}
