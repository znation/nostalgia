//! Widget construction for the player's UI.
//!
//! Pure functions: each turns plain data — the current track and the loaded
//! songs, the playback state, or `&[Artist]` / `&[Album]` / `&[Song]` /
//! `&[Playlist]` — into an `Element` (a few label helpers return `&str` or
//! `Cow<str>` instead) and knows nothing about the player's state or update
//! loop. Keeping them free of the `WinampPlayer` struct means the view layer
//! can be reworked (or tested) independently of how the app is booted.
//!
//! Each panel lives in its own submodule — `about` (the transient About overlay), `options` (the
//! transient options menu), `browse` (the artist → album → song drill-down, the flat lists, and
//! Playlists, with their list scaffolding in `browse::rows` and pure row wording and labels in
//! `browse::rows::text`), `title_bar`, `shade` (the rolled-up single-shade-bar view),
//! `mini_transport` (the compact row the library footer builds and the shade bar re-specs at the
//! title bar's smaller text sizes), `now_playing` (the LCD well, title row, indicator strip, status
//! row, and visualizer row, with its pure label, time, and marquee resolution in
//! `now_playing::text`), `seek_bar`, `transport`, `equalizer`, and `modal` (the shared modal
//! overlay the transient panels stack through, plus the naming panel the Save list, Rename
//! list, Save preset, Play URL, and Edit note panels share),
//! `file_info`, `jump_time`, `jump_file`, `save_list`, `add_to_list`, `save_preset`,
//! `play_url`, `bookmarks`, `preferences`, `playlist` (the playlist editor window's title
//! bar and shade strip), `visualization` (the visualization window's field and title
//! bar), `sort_menu`, and `browse_context` — while the chrome
//! helpers, slider specs, and track-length formatting the panels share ([`spacer`],
//! [`labeled_button`], [`fixed_width_button`], [`chrome_text_input`], [`chrome_slider`], and
//! [`format_track_time`]) live here. The transient overlays are `about`, `options`, `file_info`,
//! `jump_time`, `jump_file`, `save_list`, `add_to_list`, `save_preset`, `play_url`, `bookmarks`,
//! `preferences`, `sort_menu`, and `browse_context`.

use iced::{
    Element, Length,
    mouse::ScrollDelta,
    widget::{Button, Slider, Space, Text, TextInput},
};

use crate::library::Album;
use crate::ui::{Message, style, theme};

/// The showing browse list's selected row, shared between the cached browse
/// rows and the update loop. A row's style closure reads it while drawing, so
/// moving the selection restyles the rows in place instead of rebuilding the
/// whole list wrapper. The scratch cell is owned by the player, so the rows
/// cached across views keep reading the same cell.
pub(in crate::ui) type SelectionCell = std::rc::Rc<std::cell::Cell<Option<usize>>>;

mod about;
mod add_to_list;
mod bookmarks;
mod browse;
mod browse_context;
mod equalizer;
mod file_info;
mod jump_file;
mod jump_time;
mod mini_transport;
mod modal;
mod now_playing;
mod options;
mod play_url;
mod playlist;
mod preferences;
mod resize_grip;
mod save_list;
mod save_preset;
mod seek_bar;
mod shade;
mod sort_menu;
mod title_bar;
mod transport;
mod visualization;

pub use about::view_about_overlay;
pub use add_to_list::{
    ADD_TO_LIST_INPUT_ID, ADD_TO_LIST_LIST_PADDING, ADD_TO_LIST_PICK_LIST_ID,
    ADD_TO_LIST_ROW_HEIGHT, ADD_TO_LIST_ROW_SPACING, view_add_to_list_overlay,
};
#[cfg(test)]
pub(crate) use bookmarks::bookmark_label;
pub use bookmarks::view_bookmarks_overlay;
pub(crate) use browse::artist_album_count_label;
pub use browse::{
    BROWSE_LIST_ID, BROWSE_LIST_PADDING, BROWSE_PAGE_HEIGHT, BROWSE_ROW_HEIGHT, BROWSE_SEARCH_ID,
    SongListData, can_go_back, can_retry_list, view_albums, view_all_albums, view_all_songs,
    view_artists, view_back_button, view_browse_nav_buttons, view_composers,
    view_flat_list_buttons, view_genres, view_open_button, view_playlists, view_recently_added,
    view_recently_played, view_retry_button, view_search_row, view_songs, view_years,
};
#[cfg(test)]
pub(crate) use browse::{
    view_all_albums_button, view_all_songs_button, view_composers_button, view_genres_button,
    view_playlists_button, view_recently_added_button, view_recently_played_button,
    view_years_button,
};
pub use browse_context::view_browse_context_overlay;
pub(in crate::ui) use equalizer::preset_choices;
pub use equalizer::view_eq_preset_menu_overlay;
pub use equalizer::view_equalizer;
pub use file_info::{
    NOTE_EDIT_INPUT_ID, NOTE_EDIT_LINE_BREAK_NOTE, NOTE_EDIT_TOO_LONG_NOTE, view_file_info_overlay,
    view_note_edit_overlay,
};
// The cover-art container's id is only read by the tests that confirm the
// image was laid out; production draws the widget without naming it.
#[cfg(test)]
pub use file_info::ARTWORK_ID;
#[cfg(test)]
pub(crate) use jump_file::filter_run_count;
pub use jump_file::{
    JUMP_FILE_INPUT_ID, JUMP_FILE_LIST_ID, JUMP_FILE_LIST_PADDING, JUMP_FILE_PAGE_ROWS,
    JUMP_FILE_ROW_HEIGHT, JUMP_FILE_ROW_SPACING, view_jump_file_overlay,
};
#[cfg(test)]
pub(crate) use jump_file::{JUMP_FILE_LIST_HEIGHT, jump_file_row_label, jump_file_row_style};
pub(crate) use jump_file::{MatchCache, jump_file_highlighted};
pub use jump_time::{
    JUMP_TIME_BAD_TIME_NOTE, JUMP_TIME_EMPTY_NOTE, JUMP_TIME_INPUT_ID, view_jump_time_overlay,
};
pub(crate) use mini_transport::MINI_TRANSPORT_HEIGHT;
pub use mini_transport::view_library_strip;
// The compact row's elapsed-over-total readout rule, shared with the remote
// `now-playing` query's handler so the query prints the same time string the
// compact strip draws.
pub(in crate::ui) use mini_transport::mini_transport_readout;
pub use now_playing::{
    IndicatorModes, KnownTrack, MixerDrag, TimeDisplay, dragged_marquee_offset, marquee_cycle_len,
    mixer_readout_text, needs_marquee, next_spectrum_bars, next_spectrum_peaks, now_playing_artist,
    now_playing_elapsed, now_playing_label, now_playing_number, now_playing_time,
    seek_readout_text, stream_url, view_now_playing, visible_spectrum,
};
pub use options::{OptionsState, view_options_overlay};
pub use play_url::{
    BOOKMARK_DUPLICATE_NOTE, BOOKMARK_SAVED_NOTE, BOOKMARK_TOO_LONG_NOTE, BOOKMARKS_FULL_NOTE,
    PLAY_URL_EMPTY_NOTE, PLAY_URL_INPUT_ID, PLAY_URL_TOO_LONG_NOTE, view_play_url_overlay,
};
pub use playlist::{view_playlist_resize_grip, view_playlist_shade_strip, view_playlist_title_bar};
pub use preferences::{
    PREFERENCES_DEVICE_FAILURE_NOTE, PREFERENCES_DEVICE_LIST_PENDING_NOTE,
    PREFERENCES_DEVICE_PENDING_NOTE, PREFERENCES_FADE_INPUT_ID, PREFERENCES_INVALID_NOTE,
    PREFERENCES_KEY_CLAIMED_NOTE, PREFERENCES_KEY_EMPTY_NOTE, PREFERENCES_KEY_MALFORMED_NOTE,
    PREFERENCES_SIGNED_OUT_NOTE, PREFERENCES_SKIN_FAILURE_NOTE, PREFERENCES_SKIN_LINE_BREAK_NOTE,
    PREFERENCES_SKIN_PENDING_NOTE, PREFERENCES_SKIN_RESTART_NOTE, PREFERENCES_TITLE_CONTROL_NOTE,
    PREFERENCES_TITLE_LINE_BREAK_NOTE, PREFERENCES_TITLE_TOO_LONG_NOTE, PreferencesState,
    view_preferences_overlay,
};
pub use resize_grip::view_resize_grip;
pub use save_list::{
    EXPORT_LIST_FAILED_NOTE, EXPORT_LIST_INPUT_ID, EXPORT_LIST_TYPE_PATH_NOTE,
    IMPORT_LIST_BAD_ID_NOTE, IMPORT_LIST_FAILED_NOTE, IMPORT_LIST_INPUT_ID,
    IMPORT_LIST_NO_IDS_NOTE, IMPORT_LIST_TYPE_PATH_NOTE, SAVE_LIST_INPUT_ID,
    SAVE_LIST_NO_SUCH_NOTE, SAVE_LIST_SYNC_AUTH_NOTE, SAVE_LIST_SYNC_FAILED_NOTE,
    SAVE_LIST_SYNC_SAVING_NOTE, SAVE_LIST_SYNC_SUCCESS_NOTE, SAVE_LIST_SYNC_THROTTLED_NOTE,
    SAVE_LIST_TAKEN_NAME_NOTE, view_export_list_overlay, view_import_list_overlay,
    view_rename_list_overlay, view_save_list_overlay,
};
pub use save_preset::{
    BUILT_IN_NAME_NOTE, NO_SUCH_PRESET_NOTE, PRESET_TAKEN_NAME_NOTE, SAVE_PRESET_INPUT_ID,
    view_delete_preset_overlay, view_rename_preset_overlay, view_save_preset_overlay,
};
pub use seek_bar::view_seek_bar;
pub use shade::view_shade_strip;
#[cfg(test)]
pub use sort_menu::sort_field_label;
pub use sort_menu::sort_rows_for;
pub use sort_menu::view_sort_menu_overlay;
pub use title_bar::{view_title_band, view_title_bar};
pub use transport::view_transport_controls;
pub use visualization::{
    view_visualization_field_filling, view_visualization_resize_grip, view_visualization_title_bar,
};

#[cfg(test)]
pub(super) use browse::BROWSE_VIEWS;
#[cfg(test)]
pub(super) use equalizer::{EQ_PREAMP_SLIDER_ID, eq_band_slider_id};
#[cfg(test)]
pub(crate) use mini_transport::{MINI_SEEK_ID, MINI_VOLUME_ID};
#[cfg(test)]
pub(super) use seek_bar::{SEEK_BAR_ID, SEEK_STRIP_ID, seek_bar_value};
pub(super) use shade::SHADED_HEIGHT;
#[cfg(test)]
pub(super) use title_bar::TITLE_BAR_HEIGHT;
#[cfg(test)]
pub(super) use transport::BALANCE_SLIDER_ID;

#[cfg(test)]
mod tests;

/// Formats `duration_ms` as zero-padded `m:ss`, with unbounded minutes so an hour or more reads as
/// `60:00`/`61:05` rather than rolling over. This is the shared core of [`format_track_time`],
/// whose zero case is the per-track `"--:--"` placeholder, and the browse song list's
/// total-playing-time footer, whose zero total is a real `"0:00"`, and the Jump to time box's
/// prefill. Shared by the Now Playing bar and the browse rows, so it lives beside the other
/// cross-panel helpers here rather than inside one panel.
pub(in crate::ui) fn format_minutes_seconds(duration_ms: u64) -> String {
    let total_seconds = duration_ms / 1000;
    format!("{}:{:02}", total_seconds / 60, total_seconds % 60)
}

/// A track's length readout for `duration_ms`: `"--:--"` when the source
/// supplied no duration (`0`), else the shared [`format_minutes_seconds`] form
/// (so a track under a minute reads `0:45` and one over an hour keeps counting
/// minutes rather than rolling into hours). Shared by the Now Playing bar and
/// the browse song rows, so it lives here rather than inside one panel. Pure so
/// the formatting is testable without an iced renderer.
pub fn format_track_time(duration_ms: u64) -> String {
    if duration_ms == 0 {
        return "--:--".to_string();
    }
    format_minutes_seconds(duration_ms)
}

/// The secondary label an album row shows: the release year and the running
/// time (`2001  10:30`) when [`Album::year`] is known, else just the running
/// time ([`format_track_time`], `--:--` when the source supplied no songs).
/// Pure so the formatting is testable without an iced renderer.
pub fn album_row_label(album: &Album) -> String {
    match album.year {
        Some(year) => format!("{year}  {}", format_track_time(album.duration_ms)),
        None => format_track_time(album.duration_ms),
    }
}

/// A fixed-width horizontal gap between adjacent widgets.
///
/// The browse rows (a 10px gap between the title and the secondary label),
/// the transport row (a 20px gap between each control), the equalizer header
/// (an 8px gap between its on/off button and preset pick list), and the
/// compact transport row drawn by the shade strip and the library footer
/// (a 6px gap between its transport buttons) all construct the same `Space`,
/// so the `Space::new().width(Length::Fixed(..))` expression lives here once
/// instead of being repeated at every call site.
fn spacer(width: f32) -> Space {
    Space::new().width(Length::Fixed(width))
}

/// A button showing a single text label that emits `message` on press.
///
/// Word-labelled buttons call this directly: the browse navigation, list, and
/// search-row buttons, the options menu's rows, the transient panels' action
/// and `Close` buttons, and the browse row's `Sign in again`; the equalizer
/// panel's on/off button reaches the shared [`text_button`] through
/// [`toggle_button`] with its own face; the library footer's compact strip
/// reaches it through [`fixed_width_button`]; the transport row's five glyph
/// buttons (Previous, Play, Pause, Stop, Next) and the row's `≡` options
/// button reach it through [`fixed_width_sized_button`]; the Repeat and
/// Shuffle glyph toggles and the title bar's and shade bar's own buttons
/// build fixed-width widgets directly. They all build the same
/// `Button::new(Text::new(..)).on_press(..)` widget, so that expression lives
/// here once instead of being repeated at every call site. The label is
/// `'static` — a literal, or a `&'static str` such as
/// [`transport_glyphs`](transport::transport_glyphs) returns — so the
/// resulting button is `'static` like the view builders that
/// push it. The label draws in the letterform face, the face the app also uses
/// as its default.
fn labeled_button(label: &'static str, message: Message) -> Button<'static, Message> {
    text_button(label, theme::ui_font(), message)
}

/// A [`labeled_button`]-style button whose label draws with `font`: the pixel-font
/// split gives every in-scope button an explicit face (word buttons take the
/// letterform face through `theme::ui_font`, glyph buttons the shape-glyph face
/// through `theme::shape_font` — see `theme` in `src/ui/theme.rs`).
fn text_button(
    label: &'static str,
    font: iced::Font,
    message: Message,
) -> Button<'static, Message> {
    Button::new(Text::new(label).font(font))
        .on_press(message)
        .style(|_theme, status| style::chrome_button_style(status))
}

/// A [`labeled_button`] pinned to `width`, so changing its label cannot
/// resize it and reflow the widgets beside it in a row.
fn fixed_width_button(
    label: &'static str,
    width: f32,
    font: iced::Font,
    message: Message,
) -> Button<'static, Message> {
    text_button(label, font, message).width(Length::Fixed(width))
}

/// A [`fixed_width_button`] whose label draws at `size` pixels: the main transport row's glyph
/// buttons and its `≡` options button reach it through here, because the row draws its glyphs at
/// [`transport::GLYPH_SIZE`] while the compact strips and the word
/// buttons stay at iced's default size. The bevel, the fixed width pin, and the press message are
/// the shared ones, so a sized button carries the same chrome as an unsized one.
fn fixed_width_sized_button(
    label: &'static str,
    width: f32,
    size: f32,
    font: iced::Font,
    message: Message,
) -> Button<'static, Message> {
    Button::new(Text::new(label).font(font).size(size))
        .on_press(message)
        .width(Length::Fixed(width))
        .style(|_theme, status| style::chrome_button_style(status))
}

/// A [`text_button`] whose label draws with `font` and that sinks while `on`
/// (see [`style::toggle_button_style`]), for a toggle whose width follows its
/// label: the equalizer's plain `EQ`.
fn toggle_button(
    label: &'static str,
    font: iced::Font,
    message: Message,
    on: bool,
) -> Button<'static, Message> {
    text_button(label, font, message)
        .style(move |_theme, status| style::toggle_button_style(on, status))
}

/// A [`fixed_width_button`] that sinks while `on` (see [`style::toggle_button_style`]). This is the
/// one place the sunken-on rule is applied to a fixed-width toggle: the transport row's `EQ` and
/// `PL` (through `transport::panel_toggle_button`) and the equalizer's `AUTO` build through it (the
/// title bar's and shade bar's shared `M` button applies the same style through
/// `title_bar::menu_button`, and the Repeat and Shuffle glyph toggles stay
/// raised in both states).
fn fixed_width_toggle_button(
    label: &'static str,
    width: f32,
    font: iced::Font,
    message: Message,
    on: bool,
) -> Button<'static, Message> {
    fixed_width_button(label, width, font, message)
        .style(move |_theme, status| style::toggle_button_style(on, status))
}

/// A chrome [`TextInput`] holding `value`: the placeholder text, the widget
/// `id` that lets a shortcut focus it, the `on_input` message carrying each
/// keystroke, and the `submit` message Enter publishes. Every chrome text box
/// in the app builds through here, so they all draw with
/// [`style::chrome_text_input_style`] and none can drift to a different bevel
/// or lose its submit-on-Enter binding.
fn chrome_text_input<'a>(
    placeholder: &str,
    value: &str,
    id: &'static str,
    on_input: impl Fn(String) -> Message + 'a,
    submit: Message,
) -> TextInput<'a, Message> {
    TextInput::new(placeholder, value)
        .id(id)
        .on_input(on_input)
        .on_submit(submit)
        .style(|_theme, status| style::chrome_text_input_style(status))
}

/// The size text in the modal panels draws at, including their headings and
/// the jump-file match rows. The pixel-font split re-based the panels' 18 px
/// texts onto the 8-px grid the vendored faces draw crisp at; named here so the
/// grid claim is one testable pin instead of a literal per panel (the pin test
/// in the `tests` submodule).
pub(super) const PANEL_TEXT_SIZE: f32 = 16.0;

/// The volume slider's silence floor, the same lower bound
/// `state::clamp_volume` clamps to. Named here so the slider spec is a
/// testable seam; the spec test in the `tests` submodule ties it to the clamp
/// so the two cannot drift apart.
const VOLUME_MIN: f32 = 0.0;

/// The volume slider's full-volume ceiling, the same upper bound
/// `state::clamp_volume` clamps to (see [`VOLUME_MIN`]).
const VOLUME_MAX: f32 = 1.0;

/// The volume slider's drag granularity: one percent, so a drag spans the
/// whole `[VOLUME_MIN, VOLUME_MAX]` scale in fine steps. `pub(super)` so the
/// keyboard volume handlers in `handlers::mixer` nudge by the slider's own
/// step.
pub(super) const VOLUME_STEP: f32 = 0.01;

/// Maps a wheel roll to the slider direction it asks for: `1.0` raises,
/// `-1.0` lowers, and `0.0` is a no-op for a horizontal-only or zero roll.
///
/// iced passes winit's wheel deltas, whose positive `y` is the direction that
/// scrolls up. Only the sign matters, so one event becomes one slider step
/// regardless of whether the backend reports lines or pixels — just like one
/// arrow press. A `NaN` vertical delta compares false both ways, so it is the
/// no-op too.
pub(super) fn wheel_direction(delta: ScrollDelta) -> f32 {
    let y = match delta {
        ScrollDelta::Lines { y, .. } | ScrollDelta::Pixels { y, .. } => y,
    };
    if y > 0.0 {
        1.0
    } else if y < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// Maps a wheel roll over the player panels to the volume direction it asks
/// for. The browse list sits outside the area that publishes this, so its own
/// `Scrollable` keeps the wheel there; the balance, preamp, and band sliders
/// are their own exceptions (see the sibling helpers below).
pub(super) fn volume_wheel_message(delta: ScrollDelta) -> Message {
    Message::VolumeWheel(wheel_direction(delta))
}

/// Maps a wheel roll over the balance slider to the balance direction it asks
/// for, using the same sign mapping as [`volume_wheel_message`].
pub(super) fn balance_wheel_message(delta: ScrollDelta) -> Message {
    Message::BalanceWheel(wheel_direction(delta))
}

/// Maps a wheel roll over the equalizer's preamp slider to its gain direction.
pub(super) fn eq_preamp_wheel_message(delta: ScrollDelta) -> Message {
    Message::EqPreampWheel(wheel_direction(delta))
}

/// Maps a wheel roll over equalizer band `index` to that band's gain
/// direction.
pub(super) fn eq_band_wheel_message(index: usize, delta: ScrollDelta) -> Message {
    Message::EqBandWheel(index, wheel_direction(delta))
}

/// The left and right arrows' seek granularity: classic Winamp seeks five
/// seconds back or forward per press.
pub(super) const SEEK_STEP_SECS: i64 = 5;

/// The balance slider's hard-left floor, the same lower bound
/// `state::clamp_balance` clamps to. Named here so the slider spec is a
/// testable seam; the spec test in the `tests` submodule ties it to the clamp
/// so the two cannot drift apart.
const BALANCE_MIN: f32 = -1.0;

/// The balance slider's hard-right ceiling, the same upper bound
/// `state::clamp_balance` clamps to (see [`BALANCE_MIN`]).
const BALANCE_MAX: f32 = 1.0;

/// The balance slider's drag granularity: one percent of the scale per step,
/// matching the volume slider's step. `pub(super)` so the wheel handler in
/// `handlers::mixer` nudges by the slider's own step.
pub(super) const BALANCE_STEP: f32 = 0.01;

/// The equalizer sliders' drag granularity: one decibel, so every preamp and
/// band slider lands on a whole-dB gain within `GAIN_MIN_DB..=GAIN_MAX_DB`.
/// `pub(super)` so the wheel handlers in `handlers::mixer` nudge by the
/// sliders' own step.
pub(super) const EQ_STEP: f32 = 1.0;

/// Builds one horizontal chrome slider: it spans `min..=max`, starts at
/// `value`, steps by `step`, and is `width` pixels wide, and paints the
/// classic sunken groove with the raised chrome thumb
/// ([`style::chrome_slider_style`]). Dragging it emits `on_change`.
///
/// The transport row's volume and balance sliders build through here, so both
/// draw the base skin's grooved slider. The compact strip's volume slider is
/// the one level slider that adds a groove tint on top of this construction
/// (see [`mini_transport::mini_volume_slider`]), and the seek bar and the
/// equalizer's sliders build their own and keep the neutral chrome groove from
/// [`style::chrome_slider_style`], untinted by the value or gain they carry.
fn chrome_slider(
    min: f32,
    max: f32,
    value: f32,
    step: f32,
    width: f32,
    on_change: fn(f32) -> Message,
) -> Element<'static, Message> {
    Slider::new(min..=max, value, on_change)
        .step(step)
        .width(Length::Fixed(width))
        .style(|_theme, status| style::chrome_slider_style(status))
        .on_release(Message::MixerReleased)
        .into()
}
