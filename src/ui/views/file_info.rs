//! The transient File info panel: a modal overlay over the normal-mode screen naming the current
//! track's title, artist, album, year, genre, track number, disc number, composer, content rating,
//! length, and — while the loaded preview reports one — its format.

use iced::Element;
use iced::widget::{Row, Text};

use crate::audio::PlaybackFormat;
use crate::ui::{Message, theme};

use super::{
    KnownTrack, labeled_button,
    modal::{NamingPanel, modal_overlay, panel_column, view_naming_panel},
    now_playing::{channel_mode_label, format_playback_prefix},
};

/// The label before the track's title.
const TITLE_LABEL: &str = "Title: ";

/// The label before the track's artist.
const ARTIST_LABEL: &str = "Artist: ";

/// The label before the track's album.
const ALBUM_LABEL: &str = "Album: ";

/// The label before the track's release year.
const YEAR_LABEL: &str = "Year: ";

/// The label before the track's primary genre.
const GENRE_LABEL: &str = "Genre: ";

/// The label before the track's 1-based album position.
const TRACK_NUMBER_LABEL: &str = "Track #: ";

/// The label before the track's disc number.
const DISC_NUMBER_LABEL: &str = "Disc #: ";

/// The label before the track's composer.
const COMPOSER_LABEL: &str = "Composer: ";
/// The label before the track's content rating.
const CONTENT_RATING_LABEL: &str = "Rating: ";

/// The label before the track's formatted length.
const LENGTH_LABEL: &str = "Length: ";

/// The label before the loaded preview's format.
const FORMAT_LABEL: &str = "Format: ";

/// The label before the track's saved user note.
const NOTES_LABEL: &str = "Notes: ";

/// The Edit note box's widget id, so the panel can focus it on opening.
pub const NOTE_EDIT_INPUT_ID: &str = "nostalgia-note-edit";

/// The Edit note panel's wording and messages, as the shared naming panel
/// draws them. It is the File info panel's own naming panel: no `Delete`
/// row, because a cleared box submitted is the deletion (an empty text
/// removes the saved line).
const NOTE_EDIT_NAMING: NamingPanel = NamingPanel {
    heading: "EDIT NOTE",
    placeholder: "Note",
    input_id: NOTE_EDIT_INPUT_ID,
    on_input: Message::NoteEditChanged,
    submit: Message::NoteEditSubmitted,
    delete: None,
    close: Message::ToggleNoteEdit,
};

/// Stacks the transient Edit note naming panel over `base`, prefilled with
/// `text`.
///
/// The panel is modal (see [`view_naming_panel`]): `Close` and the backdrop
/// each publish [`Message::ToggleNoteEdit`] — the File info flag stays up
/// underneath, so the panel lands back on File info — while `Save` and Enter
/// in the box publish [`Message::NoteEditSubmitted`] (an empty text deletes
/// the note). No state or playback is touched here.
pub fn view_note_edit_overlay<'a>(
    base: Element<'a, Message>,
    text: &'a str,
) -> Element<'a, Message> {
    view_naming_panel(NOTE_EDIT_NAMING, base, text, None)
}

/// Stacks the transient File info panel for `track` over `base`.
///
/// The panel is modal (see [`modal_overlay`]): `Close` and the backdrop each publish
/// [`Message::ToggleFileInfo`]. It lists the title, the artist, the album, the release year, the
/// genre, the track number, the disc number, the composer, and the content rating (each left out
/// when the source supplied none), the length, which is `--:--` for an unknown duration, and —
/// after the length and only while the loaded preview reports one (`format` is `Some`) — the format
/// line built from the LCD status row's prefix and channel label, for example
/// `Format: 256 KBPS  44 KHZ STEREO`, and — between the format line (or the
/// length, when `format` is `None`) and the button row, only when `note` is
/// `Some` — the `Notes:` line carrying the track's saved user note. The
/// button row holds `Edit note` (publishing [`Message::ToggleNoteEdit`], the
/// Edit note naming panel) beside `Close`. No state or playback is touched
/// here.
///
/// `track` is taken by value, not by reference, because one caller — the File info branch of
/// `ui::screen::overlay` — resolves an ephemeral selected-row entry on the spot; the element it
/// returns borrows only `base`, so an owned entry built in its body lives exactly as long as the
/// panel needs it. The current-track fallback path clones the recorded entry in, and the view
/// tests clone their fixtures in.
pub fn view_file_info_overlay<'a>(
    base: Element<'a, Message>,
    track: KnownTrack,
    format: Option<PlaybackFormat>,
    note: Option<&str>,
) -> Element<'a, Message> {
    let mut content = panel_column("FILE INFO")
        .push(Text::new(format!("{TITLE_LABEL}{}", track.title)).color(theme::TEXT));
    if !track.artist.is_empty() {
        content =
            content.push(Text::new(format!("{ARTIST_LABEL}{}", track.artist)).color(theme::TEXT));
    }
    if !track.album.is_empty() {
        content =
            content.push(Text::new(format!("{ALBUM_LABEL}{}", track.album)).color(theme::TEXT));
    }
    if let Some(year) = track.year {
        content = content.push(Text::new(format!("{YEAR_LABEL}{year}")).color(theme::TEXT));
    }
    if !track.genre.is_empty() {
        content =
            content.push(Text::new(format!("{GENRE_LABEL}{}", track.genre)).color(theme::TEXT));
    }
    if let Some(track_number) = track.track_number {
        content = content
            .push(Text::new(format!("{TRACK_NUMBER_LABEL}{track_number}")).color(theme::TEXT));
    }
    if let Some(disc_number) = track.disc_number {
        content =
            content.push(Text::new(format!("{DISC_NUMBER_LABEL}{disc_number}")).color(theme::TEXT));
    }
    if !track.composer.is_empty() {
        content = content
            .push(Text::new(format!("{COMPOSER_LABEL}{}", track.composer)).color(theme::TEXT));
    }
    if let Some(rating) = track.content_rating {
        content = content.push(
            Text::new(format!("{CONTENT_RATING_LABEL}{}", rating.label())).color(theme::TEXT),
        );
    }
    content = content.push(Text::new(format!("{LENGTH_LABEL}{}", track.time)).color(theme::TEXT));
    if let Some(note) = note {
        content = content.push(Text::new(format!("{NOTES_LABEL}{note}")).color(theme::TEXT));
    }
    if let Some(format) = format {
        content = content.push(
            Text::new(format!(
                "{FORMAT_LABEL}{} {}",
                format_playback_prefix(format),
                channel_mode_label(format.channels)
            ))
            .color(theme::TEXT),
        );
    }
    content = content.push(
        Row::new()
            .spacing(10)
            .push(labeled_button("Edit note", Message::ToggleNoteEdit))
            .push(labeled_button("Close", Message::ToggleFileInfo)),
    );
    modal_overlay(base, content, Message::ToggleFileInfo)
}
