//! The transient File info panel: a modal overlay over the normal-mode screen naming the track it
//! shows — the showing song list's selected row, otherwise the current track — with its title,
//! artist, album, year, genre, track number, disc number, composer, content rating, length, its
//! format while the loaded preview reports one, its saved user note, and its cover art when the
//! fetch has produced one. The `Artist:` and `Album:` lines draw as chrome navigation buttons
//! jumping the library to the resolved browse row when the names resolve there (see
//! `view_file_info_overlay`'s `artist_target` / `album_target`), and stay plain text otherwise.

use iced::Element;
use iced::widget::{Button, Column, Container, Row, Text, image};

use crate::audio::PlaybackFormat;
use crate::ui::{Message, style, theme};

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

/// The note the Edit note box shows for a note carrying a line break, which
/// the settings file's one-row-per-note format cannot carry.
pub const NOTE_EDIT_LINE_BREAK_NOTE: &str = "Use one line";

/// The note the Edit note box shows for a note longer than
/// [`crate::settings::MAX_NOTE_BYTES`], which the settings file's size cap
/// would otherwise refuse to save.
pub const NOTE_EDIT_TOO_LONG_NOTE: &str = "Note is too long";

/// The File info panel's cover-art widget id, so the view test can confirm the
/// image element is laid out when a handle is available.
pub const ARTWORK_ID: &str = "nostalgia-file-info-artwork";

/// The cover art's rendered edge length, small enough to sit beside the
/// metadata inside the panel's 420-pixel maximum width.
pub(crate) const ARTWORK_SIZE: f32 = 120.0;

/// The gap between the cover art and the metadata column.
const ARTWORK_SPACING: f32 = 12.0;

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
    extra: None,
    close: Message::ToggleNoteEdit,
};

/// Stacks the transient Edit note naming panel over `base`, prefilled with
/// `text` and showing `note` under the box when the handler stored a refusal.
///
/// The panel is modal (see [`view_naming_panel`]): `Close` and the backdrop
/// each publish [`Message::ToggleNoteEdit`] — the File info flag stays up
/// underneath, so the panel lands back on File info — while `Save` and Enter
/// in the box publish [`Message::NoteEditSubmitted`] (an empty text deletes
/// the note). A refused submit keeps the panel open and carries its reason in
/// `note`. No state or playback is touched here.
pub fn view_note_edit_overlay<'a>(
    base: Element<'a, Message>,
    text: &'a str,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    view_naming_panel(NOTE_EDIT_NAMING, base, text, note)
}

/// A chrome button for a File info metadata line: the panel's own button
/// vocabulary — the `ui_font` face, [`style::chrome_button_style`], snug
/// width — carrying an owned label, in the shape of
/// `views::bookmarks::bookmark_button`. The line buttons draw the same text
/// the plain lines do, so a resolved line reads identically until it is
/// pressed.
fn metadata_line_button(label: String, message: Message) -> Button<'static, Message> {
    Button::new(Text::new(label).font(theme::ui_font()))
        .on_press(message)
        .style(|_theme, status| style::chrome_button_style(status))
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
/// Edit note naming panel) beside `Close`. When `artwork` is `Some`, the
/// metadata column sits beside a fixed-size cover image instead of filling the
/// panel alone; without one the panel is text-only. No state or playback is
/// touched here.
///
/// `track` is taken by value, not by reference, because one caller — the File info branch of
/// `ui::screen::overlay` — resolves an ephemeral selected-row entry on the spot; the element it
/// returns borrows only `base`, so an owned entry built in its body lives exactly as long as the
/// panel needs it. The current-track fallback path clones the recorded entry in, and the view
/// tests clone their fixtures in.
///
/// `artist_target` and `album_target` name the browse rows the `Artist:` and `Album:` lines jump
/// to, as the list epoch and row index each resolver answered
/// (`WinampPlayer::file_info_artist_target` / `file_info_album_target`). With `Some((epoch,
/// index))` the line draws as a chrome button publishing [`Message::FileInfoArtist`] or
/// [`Message::FileInfoAlbum`] carrying that pair; with `None` the line stays the plain text it is
/// today. A line is drawn only while its field is non-empty, as today.
pub fn view_file_info_overlay<'a>(
    base: Element<'a, Message>,
    track: KnownTrack,
    format: Option<PlaybackFormat>,
    note: Option<&str>,
    artwork: Option<image::Handle>,
    artist_target: Option<(u64, usize)>,
    album_target: Option<(u64, usize)>,
) -> Element<'a, Message> {
    let mut details = Column::new()
        .spacing(10)
        .align_x(iced::alignment::Horizontal::Center)
        .push(Text::new(format!("{TITLE_LABEL}{}", track.title)).color(theme::text()));
    if !track.artist.is_empty() {
        let label = format!("{ARTIST_LABEL}{}", track.artist);
        let line: Element<'_, Message> = match artist_target {
            Some((epoch, index)) => {
                metadata_line_button(label, Message::FileInfoArtist { epoch, index }).into()
            }
            None => Text::new(label).color(theme::text()).into(),
        };
        details = details.push(line);
    }
    if !track.album.is_empty() {
        let label = format!("{ALBUM_LABEL}{}", track.album);
        let line: Element<'_, Message> = match album_target {
            Some((epoch, index)) => {
                metadata_line_button(label, Message::FileInfoAlbum { epoch, index }).into()
            }
            None => Text::new(label).color(theme::text()).into(),
        };
        details = details.push(line);
    }
    if let Some(year) = track.year {
        details = details.push(Text::new(format!("{YEAR_LABEL}{year}")).color(theme::text()));
    }
    if !track.genre.is_empty() {
        details =
            details.push(Text::new(format!("{GENRE_LABEL}{}", track.genre)).color(theme::text()));
    }
    if let Some(track_number) = track.track_number {
        details = details
            .push(Text::new(format!("{TRACK_NUMBER_LABEL}{track_number}")).color(theme::text()));
    }
    if let Some(disc_number) = track.disc_number {
        details = details
            .push(Text::new(format!("{DISC_NUMBER_LABEL}{disc_number}")).color(theme::text()));
    }
    if !track.composer.is_empty() {
        details = details
            .push(Text::new(format!("{COMPOSER_LABEL}{}", track.composer)).color(theme::text()));
    }
    if let Some(rating) = track.content_rating {
        details = details.push(
            Text::new(format!("{CONTENT_RATING_LABEL}{}", rating.label())).color(theme::text()),
        );
    }
    details = details.push(Text::new(format!("{LENGTH_LABEL}{}", track.time)).color(theme::text()));
    if let Some(format) = format {
        details = details.push(
            Text::new(format!(
                "{FORMAT_LABEL}{} {}",
                format_playback_prefix(format),
                channel_mode_label(format.channels)
            ))
            .color(theme::text()),
        );
    }
    if let Some(note) = note {
        details = details.push(Text::new(format!("{NOTES_LABEL}{note}")).color(theme::text()));
    }
    details = details.push(
        Row::new()
            .spacing(10)
            .push(labeled_button("Edit note", Message::ToggleNoteEdit))
            .push(labeled_button("Close", Message::ToggleFileInfo)),
    );
    let body: Element<'a, Message> = match artwork {
        Some(handle) => Row::new()
            .spacing(ARTWORK_SPACING)
            .align_y(iced::alignment::Vertical::Top)
            .push(
                Container::new(
                    image::Image::new(handle)
                        .width(ARTWORK_SIZE)
                        .height(ARTWORK_SIZE),
                )
                .id(ARTWORK_ID),
            )
            .push(details)
            .into(),
        None => details.into(),
    };
    modal_overlay(
        base,
        panel_column("FILE INFO").push(body),
        Message::ToggleFileInfo,
    )
}
