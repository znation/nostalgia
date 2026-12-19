//! Browse list construction: the widget id and row geometry, the scrollable
//! list that lays out numbered rows, and the list builders with their count
//! and playing-time footers.
//!
//! These are the widget pieces the public browse views in the parent module
//! assemble. The pure wording, row-label, and summary resolution they draw
//! lives in the [`text`] submodule; one row's widget lives in [`row`] and the
//! footer beneath a loaded list in [`footer`]. This module knows nothing about
//! `WinampPlayer` or the update loop.

use std::borrow::Cow;

use iced::{
    Element, Length, Size,
    widget::{Column, Scrollable, Text},
};

use crate::library::Album;
use crate::ui::loading::report_names_auth_failure;
use crate::ui::views::SelectionCell;
use crate::ui::{CurrentView, Message, style, theme};

use super::SongListData;

mod footer;
mod lazy;
mod row;
pub(in crate::ui::views) mod text;

// Shared by the row and strip elements that build once per key, so each uses
// the same build-on-key-change cache.
pub(in crate::ui::views) use self::lazy::LazyRow;
#[cfg(test)]
pub(in crate::ui::views) use self::lazy::layout_computation_count;

#[cfg(test)]
pub(in crate::ui::views) use self::footer::summary_build_count;
pub(in crate::ui::views) use self::footer::{SummaryKey, list_with_count, summary_footer};
pub(in crate::ui::views) use self::row::browse_row_style;
#[cfg(test)]
pub(in crate::ui::views) use self::row::row_build_count;

use self::row::row_button;

use self::text::{album_list_summary, album_row, song_list_summary, song_row, with_cache_note};

/// The one browse [`Scrollable`]'s widget id: the update loop's snap-to-top
/// operation targets it, so every view assembled by [`scrollable_list_element`] can be
/// returned to its first row by [`Message::ScrollBrowseToTop`], its
/// scroll-to-row operation targets it to bring a stepped-to row into view, and
/// its page-scroll operation targets it to move one keyboard page at a time.
pub const BROWSE_LIST_ID: &str = "nostalgia-browse-list";

/// The padding [`scrollable_list_element`] puts around its rows. Row `i`'s top sits
/// `BROWSE_LIST_PADDING + i * BROWSE_ROW_HEIGHT` from the list's top, so the
/// transport's scroll-to-playing-row operation includes this padding in its
/// absolute offset.
pub const BROWSE_LIST_PADDING: f32 = 20.0;

/// The on-grid size the list hands iced for its prefix, title, and
/// empty-marker text: the out-of-grid 18 it replaced, rebased onto the 8-px
/// grid the vendored faces shape crisply (only multiples of 8 are crisp),
/// drawn in [`theme::ui_font`].
const ROW_TEXT_SIZE: f32 = 16.0;

/// The on-grid size of a row's right-aligned secondary label, the 14 it
/// replaced — [`theme::ui_font`] again, one grid step up.
const ROW_LABEL_SIZE: f32 = 16.0;

/// The on-grid size of a loaded list's footer line (the count, the running
/// time), the 14 it replaced.
const FOOTER_TEXT_SIZE: f32 = 16.0;

/// The gap between a playing row's [`text::ROW_MARKER`] glyph and its number:
/// a Tiny5 space's advance at [`ROW_TEXT_SIZE`], probed 4.0. The composed
/// `row_prefix` string reads `▶ {n}. `, and the split widgets keep that
/// spacing by measuring it instead of guessing one.
const ROW_MARKER_GAP: f32 = 4.0;

/// The vertical pitch between consecutive laid-out browse rows: the row
/// button's padding plus its 16px text height. [`scrollable_list_element`] stacks the
/// rows in a plain [`Column`], flattens line breaks, and clips each title to
/// its column, so each row is exactly this tall. Measured by
/// `browse_row_height_matches_the_laid_out_row_pitch`, which lays out the root
/// view with an overlong title and checks consecutive row prefixes land
/// exactly this far apart, so a styling change cannot leave a stale constant
/// behind.
pub const BROWSE_ROW_HEIGHT: f32 = 30.8;

/// The distance one keyboard page scrolls the browse list: eight rows of the
/// same pitch as [`BROWSE_ROW_HEIGHT`]. `Page Up` and `Page Down` scroll by
/// this amount rather than by the viewport height, so a page step is stable
/// across window sizes; iced clamps the result to the list's bounds.
pub const BROWSE_PAGE_HEIGHT: f32 = 8.0 * BROWSE_ROW_HEIGHT;

/// Builds a scrollable list where each item is a button showing its 1-based
/// position, a title, and a secondary label pinned to the row's right edge.
/// The tuple's final element marks the currently playing row: its prefix
/// carries a `▶` marker first and its text is white, without a background bar
/// of its own, so the list reads as a playlist. Only the song row mapping ever sets the
/// flag to true.
///
/// Every row button emits [`Message::SelectRow`] with the list's `epoch` and
/// the row's position: a single press only selects the row (drawing the blue
/// [`theme::row_highlight()`] bar with white text when `selected` names
/// it), and a second press on the selected row or the Open button dispatches
/// the existing open action. The `▶` prefix stays tied to `is_current`, so a
/// row that is both playing and selected keeps the bar and is still
/// identifiable as the playing one.
///
/// A title carrying a line break is flattened to one line, and a title too
/// long for its column is clipped there, so it can neither grow the row past
/// [`BROWSE_ROW_HEIGHT`] nor draw over the right-aligned label.
///
/// When `items` yields nothing, the list renders `empty_label` in place of a
/// blank panel. The caller picks the wording via [`text::browse_placeholder`],
/// which distinguishes a fetch failure, a buffer no reply has populated yet
/// (still loading), and one that loaded empty and names the list.
///
/// The primary title and the secondary label are both [`Cow`]s: a song or
/// album row's title and label are borrowed from the loaded list's caches in
/// the common case and only composed on the fallback path, while a playlist
/// row borrows its name and static hint. `queued` names the row the pending
/// `Play next` queue still holds, if any: that row's label gains a `Next`
/// prefix (`Next  3:30`), and every other row keeps its label exactly. This
/// builder runs on every view refresh, so borrowing avoids a `String`
/// allocation per row per refresh; the rows are collected once so the whole
/// list can be cached by [`ListKey`] without building one element per row on
/// every refresh.
///
/// The list is wrapped in [`LazyRow`] keyed by [`ListKey`], so a playback or
/// position poll that changes none of its fields reuses the built
/// [`Scrollable`], its [`Column`], and every row instead of allocating a fresh
/// row wrapper per song. Inside it, each row's button — including its prefix
/// and the owned copies of its title and label — is cached by [`RowKey`] and
/// rebuilt only when that key changes. Neither key rescans the row text: the
/// list's epoch is the text's revision, because
/// [`crate::ui::browse::BrowseList`] bumps it whenever it stores or reorders
/// rows with their cached titles and labels. The selected and queued flags and
/// the playing row are key fields of their own, so moving a marker rebuilds the
/// list wrapper and just the rows it changes without bumping the epoch (which
/// would invalidate the queue itself). This test-only builder keeps the
/// selection in the keys; production callers use [`scrollable_list_lazy`],
/// which passes the player's shared cell so a selection move reuses the list
/// and every row.
#[cfg(test)]
pub(in crate::ui::views) fn scrollable_list<'a>(
    items: impl IntoIterator<Item = (Cow<'a, str>, Cow<'a, str>, bool)>,
    list: &CurrentView,
    epoch: u64,
    queued: Option<usize>,
    selected: Option<usize>,
    empty_label: &'a str,
) -> Element<'a, Message> {
    let rows: Vec<_> = items.into_iter().collect();
    let key = list_key(&ListFrame {
        list: *list,
        epoch,
        queued,
        selected,
        selection: None,
        row_count: rows.len(),
        current: rows.iter().position(|(_, _, is_current)| *is_current),
        row_drag_active: false,
        empty_label,
        note_revision: 0,
    });
    cached_list(key, move |key: &ListKey| {
        #[cfg(test)]
        LIST_BUILDS.with(|count| count.set(count.get() + 1));
        scrollable_list_element(&rows, key, None)
    })
}

/// The framing every browse list shares: the list's identity and cache
/// revisions, the selection's two carriers, and the row chrome. Named fields
/// so the callers' adjacent `Option<usize>`s, `false`, and `0`s carry their
/// meaning at the call site instead of riding positionally.
pub(in crate::ui::views) struct ListFrame<'a> {
    /// The browse level the list belongs to.
    pub list: CurrentView,
    /// The browse level's text revision: a bump rebuilds the cached rows.
    pub epoch: u64,
    /// The row the pending `Play next` queue still holds, if any.
    pub queued: Option<usize>,
    /// The selected row, when no shared [`SelectionCell`] carries it.
    pub selected: Option<usize>,
    /// The player's shared selection cell when the rows should restyle at
    /// draw time; its presence keeps the selected index out of the list key.
    pub selection: Option<&'a SelectionCell>,
    /// How many rows the list will yield.
    pub row_count: usize,
    /// The position of the list's playing row, if any.
    pub current: Option<usize>,
    /// Whether a row drag-reorders, so the rows carry a hover publisher.
    pub row_drag_active: bool,
    /// The empty-list wording.
    pub empty_label: &'a str,
    /// The player's saved-note revision: a move rebuilds the rows that draw
    /// a note marker; `0` never moves.
    pub note_revision: u64,
}

/// The test-only `scrollable_list` wrapper's lazy equivalent, for a caller
/// that can state the list's shape without
/// collecting its rows: the frame's `row_count` is how many rows the list
/// will yield and `current` the position of its playing row. The [`ListKey`]
/// comes from the frame, so an unchanged refresh reuses the built list
/// without walking or allocating a tuple per row; `rows` runs only when the
/// key changes. The production browse views use this one, because the whole
/// screen is rebuilt on every playback poll and a large song list would
/// otherwise collect tens of thousands of borrowed title and label tuples to
/// discover it had no work to do. The frame's `selection` is the player's
/// shared selection cell when the rows should restyle at draw time; its index
/// then stays out of the list key, so a selection move also reuses the built
/// list. Every list passes it, so the cell always names the showing list's
/// selected row. The frame's `note_revision` is the player's saved-note
/// revision: the song lists pass it so a note save rebuilds their rows and
/// the trailing ` N` marker follows the save, while a list that draws no note
/// marker carries `note_revision: 0`, whose revision never moves.
pub(in crate::ui::views) fn scrollable_list_lazy<'a>(
    frame: ListFrame<'a>,
    rows: impl Fn() -> Vec<(Cow<'a, str>, Cow<'a, str>, bool)> + 'a,
) -> Element<'a, Message> {
    // The cached rows read the cell while drawing; setting it here (rather
    // than in each list body) keeps every browse level's selection in step
    // with the list it is showing.
    let selection = frame.selection;
    if let Some(cell) = selection {
        cell.set(frame.selected);
    }
    let key = list_key(&frame);
    cached_list(key, move |key: &ListKey| {
        #[cfg(test)]
        {
            LIST_BUILDS.with(|count| count.set(count.get() + 1));
            ROW_SOURCE_BUILDS.with(|count| count.set(count.get() + 1));
        }
        let rows = rows();
        scrollable_list_element(&rows, key, selection)
    })
}

/// The cache key both list builders share, from the frame's values.
fn list_key(frame: &ListFrame) -> ListKey {
    ListKey {
        list: std::mem::discriminant(&frame.list),
        epoch: frame.epoch,
        rows: frame.row_count,
        queued: frame.queued,
        // A shared selection cell restyles the cached rows at draw time, so the
        // list itself does not depend on the selected index.
        selected: if frame.selection.is_some() {
            None
        } else {
            frame.selected
        },
        current: frame.current,
        empty_label: frame.empty_label.to_string(),
        row_drag_active: frame.row_drag_active,
        note_revision: frame.note_revision,
    }
}

/// Wraps a built-list builder in the whole-list [`LazyRow`]. The outer key
/// carries the queued and playing markers and, for a builder given no
/// [`SelectionCell`], the selected marker too, so a poll whose view did not
/// change keeps the whole scrollable element while a marker move rebuilds it
/// and lets each inner [`RowKey`] reuse every row except the two the move
/// changed. With a shared cell the selection stays out of both keys: a
/// selection move leaves the element and every row cached, and only the rows'
/// draw-time style re-reads the cell.
fn cached_list<'a>(
    key: ListKey,
    build: impl Fn(&ListKey) -> Element<'static, Message> + 'a,
) -> Element<'a, Message> {
    LazyRow::with_size_hint(
        key,
        Size {
            width: Length::Fill,
            height: Length::FillPortion(3),
        },
        build,
    )
    .into()
}

/// Builds the [`Scrollable`] and its rows for one [`ListKey`]. Called only
/// when the list cache's key changes; every row converts its borrowed text to
/// owned strings before its own [`LazyRow`] holds it, so the cached element
/// outlives the list slices this build borrowed.
fn scrollable_list_element(
    rows: &[(Cow<'_, str>, Cow<'_, str>, bool)],
    key: &ListKey,
    selection: Option<&SelectionCell>,
) -> Element<'static, Message> {
    let mut column = Column::new().padding(BROWSE_LIST_PADDING);
    let mut is_empty = true;

    // An auth-kind failure's report ends with the auth recovery hint (see
    // `loading::report_names_auth_failure`) — the one failure the panel can
    // fix in place. The button re-runs the `MusicKit` sign-in flow through
    // `Message::SignInAgain`, so a stale token no longer means quitting and
    // relaunching; every other report stays text-only. The report and button
    // are drawn above the rows when the offline cache served them after that
    // failure (the cached serve keeps the auth report on the list), so the
    // recovery stays visible instead of hiding behind stale rows. Erase the
    // button to `Element` before pushing: `Button` is invariant over its
    // content lifetime, so its `Button<'static>` form cannot coerce into this
    // column's `Element<'a>` — its element form can.
    let auth_failure = report_names_auth_failure(&key.empty_label);
    if auth_failure {
        column = column.push(
            Text::new(key.empty_label.clone())
                .size(ROW_TEXT_SIZE)
                .font(theme::ui_font()),
        );
        let button = super::super::labeled_button("Sign in again", Message::SignInAgain);
        column = column.push(Element::from(button));
    }

    for (position, (title, label, is_current)) in rows.iter().enumerate() {
        is_empty = false;
        // A shared cell carries the selection at draw time; without one the
        // selection is part of the row key, as it always was.
        let is_selected = selection.is_none() && key.selected == Some(position);
        let is_queued = key.queued == Some(position);
        // The built row is cached across views by its dependency: the list
        // browse level, epoch, the row's position and flags, and the player's
        // note revision. The epoch is the row text's
        // revision too — `BrowseList` bumps it on every store and reorder,
        // together with the cached titles and labels — so this key does not
        // rescan the text each refresh; the note revision revises the row text
        // a note save changes (the trailing ` N` marker) the same way.
        let row_key = RowKey {
            list: key.list,
            epoch: key.epoch,
            position,
            is_current: *is_current,
            is_selected,
            is_queued,
            row_drag_active: key.row_drag_active,
            note_revision: key.note_revision,
        };
        let title = title.to_string();
        let label = label.to_string();
        let row_selection = selection.cloned();
        let row = LazyRow::new(row_key, move |key: &RowKey| {
            let label = if key.is_queued {
                format!("Next  {label}")
            } else {
                label.clone()
            };
            row_button(
                title.clone(),
                label,
                key.epoch,
                key.position,
                key.is_current,
                key.is_selected,
                row_selection.clone(),
                key.row_drag_active,
            )
        });
        // Unselected rows are green, the playing row is white without a bar,
        // and the selected row draws the blue bar with white text; the prefix
        // already distinguishes the current track.
        column = column.push(row);
    }

    if is_empty && !auth_failure {
        column = column.push(
            Text::new(key.empty_label.clone())
                .size(ROW_TEXT_SIZE)
                .font(theme::ui_font()),
        );
    }

    Scrollable::new(column)
        .id(BROWSE_LIST_ID)
        .width(Length::Fill)
        .height(Length::FillPortion(3))
        .style(|_theme, _status| style::playlist_scrollable_style())
        .into()
}

/// The cache key for one browse list: everything its built scrollable depends
/// on. The browse level identifies the list, its epoch revises the cached row
/// text, `note_revision` revises the rows a saved note marks (the song lists
/// pass the player's revision, every other list `0`), and `rows` keeps a
/// shorter replacement from reusing rows past its end. The selected and queued
/// positions and the playing row move the
/// markers without changing the rows; `empty_label` keeps a loading, failed,
/// or empty list from showing another list's placeholder. A playback or
/// position poll changes none of them, so the list keeps its built element.
/// When a shared [`SelectionCell`] carries the selection, the selected index
/// is omitted from this key: the cached rows read the cell while drawing.
/// `row_drag_active` records whether a song-row drag is in progress: toggling
/// it rebuilds the list and its rows once each way, because the rows' hover
/// publisher follows it.
#[derive(Clone, PartialEq, Eq)]
struct ListKey {
    list: std::mem::Discriminant<CurrentView>,
    epoch: u64,
    rows: usize,
    queued: Option<usize>,
    selected: Option<usize>,
    current: Option<usize>,
    empty_label: String,
    row_drag_active: bool,
    note_revision: u64,
}

/// The cache key for one browse row: what changes the widget it builds. The
/// browse level identifies the list, and its epoch revises its cached titles and labels;
/// `BrowseList` bumps it on every store and reorder, so a text change always
/// rebuilds the affected rows without rescanning their text here, and the
/// list's `note_revision` revises a row's trailing ` N` note marker the same
/// way. With a shared [`SelectionCell`], `is_selected` stays false and the
/// button's style closure reads the cell instead. `row_drag_active` carries
/// the drag state the row's hover publisher depends on, so starting or ending
/// a drag rebuilds the rows exactly once each and an idle row carries no
/// publisher.
#[derive(Clone, Copy, PartialEq, Eq)]
struct RowKey {
    list: std::mem::Discriminant<CurrentView>,
    epoch: u64,
    position: usize,
    is_current: bool,
    is_selected: bool,
    is_queued: bool,
    row_drag_active: bool,
    note_revision: u64,
}

// Counts browse list builds on the current test thread, so a test can prove
// an unchanged refresh reuses the built list, and list row-source collections,
// so a test can prove an unchanged refresh does not build the rows at all.
#[cfg(test)]
thread_local! {
    static LIST_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static ROW_SOURCE_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many browse list elements the current test thread has built. Test-only.
#[cfg(test)]
pub(in crate::ui::views) fn list_build_count() -> usize {
    LIST_BUILDS.with(std::cell::Cell::get)
}

/// How many times the current test thread has collected a lazy list's row
/// tuples. Test-only, so a test can prove an unchanged refresh does not build
/// the rows at all.
#[cfg(test)]
pub(in crate::ui::views) fn row_source_build_count() -> usize {
    ROW_SOURCE_BUILDS.with(std::cell::Cell::get)
}

/// Builds an album list: the shared body of [`super::view_albums`] and
/// [`super::view_all_albums`], mapping each album to an [`album_row`] by its
/// position in `albums` and pairing it with the cached title and running time
/// at the same index (see [`album_row`]). `epoch`, `selected`, and `selection`
/// reach [`scrollable_list_lazy`], so every row press selects and the selected
/// row draws the blue bar through the shared cell. `placeholder` is the
/// caller's [`text::browse_placeholder`] wording
/// for an empty list. A non-empty list also appends its count-and-time footer
/// ([`album_list_summary`]), which includes the selected album's running time
/// and, when `note` is present (the offline-cache serve), the cached-library
/// wording.
#[allow(clippy::too_many_arguments)]
pub(in crate::ui::views) fn album_list<'a>(
    albums: &'a [Album],
    titles: &'a [String],
    labels: &'a [String],
    view: &CurrentView,
    epoch: u64,
    selected: Option<usize>,
    selection: Option<&'a SelectionCell>,
    placeholder: &'a str,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    let rows = scrollable_list_lazy(
        ListFrame {
            list: *view,
            epoch,
            queued: None,
            selected,
            selection,
            row_count: albums.len(),
            current: None,
            row_drag_active: false,
            empty_label: placeholder,
            note_revision: 0,
        },
        || {
            albums
                .iter()
                .enumerate()
                .map(|(index, album)| {
                    album_row(
                        album,
                        titles.get(index).map(String::as_str),
                        labels.get(index).map(String::as_str),
                    )
                })
                .collect()
        },
    );
    if albums.is_empty() {
        return rows;
    }
    summary_footer(
        rows,
        SummaryKey::new(view, epoch, selected, note),
        move || with_cache_note(album_list_summary(albums, selected), note),
    )
}

/// Builds a song list: the shared body of [`super::view_songs`],
/// [`super::view_all_songs`] and [`super::view_recently_played`], mapping each
/// song to a [`song_row`] by its
/// position in `songs` and pairing it with the cached title and length at the
/// same index (see [`song_row`]). `epoch`, `queued`, and `selected` reach
/// [`scrollable_list_lazy`], so every row press selects, the selected row draws
/// the blue bar, and the queued row's label gains its `Next` prefix. When
/// `selection` is present, the shared cell names the selected row and the
/// cached rows read it while drawing, so a selection move restyles them without
/// rebuilding the list wrapper. `noted` is the owned snapshot of the song ids
/// carrying a saved non-blank note (see `crate::ui::handlers::file_info::noted_song_ids`)
/// and `note_revision` its revision: a row whose song id the snapshot names
/// draws the trailing ` N` marker, and the revision joins the list and
/// row cache keys so a note save rebuilds the rows on the next view.
/// `placeholder` is the caller's [`text::browse_placeholder`]
/// wording for an empty list; it differs between the callers because only a
/// search reads as "no matches". A non-empty list also appends the count-and-time
/// footer ([`song_list_summary`], which includes the selected row's length,
/// and the offline-cache note when `note` is present) beneath its rows; an
/// empty list returns only the scrollable so its loading, error, or empty
/// placeholder stays alone. `row_drag_active` tells the rows a song-row drag
/// is in progress, so their hover publisher follows the drag state (see
/// [`scrollable_list_lazy`]).
pub(in crate::ui::views) fn song_list<'a, 'b>(
    data: SongListData<'a, 'b>,
    view: &CurrentView,
    placeholder: &'a str,
) -> Element<'a, Message> {
    let SongListData {
        songs,
        titles,
        labels,
        epoch,
        selected,
        selection,
        current_track,
        noted,
        note_revision,
        note,
        queued,
        row_drag_active,
        ..
    } = data;
    let current = current_track.and_then(|id| songs.iter().position(|song| song.id.as_str() == id));
    // The builder marks every row whose id matches, as it always has; the key
    // only needs the first such row. Own the id so the cache's builder can hold
    // it without borrowing the caller's state guard.
    let current_track = current_track.map(str::to_owned);
    let list = scrollable_list_lazy(
        ListFrame {
            list: *view,
            epoch,
            queued,
            selected,
            selection,
            row_count: songs.len(),
            current,
            row_drag_active,
            empty_label: placeholder,
            note_revision,
        },
        move || {
            songs
                .iter()
                .enumerate()
                .map(|(index, song)| {
                    // The snapshot holds only non-blank notes — only a
                    // hand-edited settings file can carry a blank entry, and
                    // it draws no marker (see
                    // `crate::ui::handlers::file_info::noted_song_ids`).
                    let has_note = noted.contains(&song.id);
                    song_row(
                        song,
                        titles.get(index).map(String::as_str),
                        labels.get(index).map(String::as_str),
                        current_track.as_deref(),
                        has_note,
                    )
                })
                .collect()
        },
    );
    if songs.is_empty() {
        return list;
    }
    summary_footer(
        list,
        SummaryKey::new(view, epoch, selected, note),
        move || with_cache_note(song_list_summary(songs, selected), note),
    )
}

/// The row text sizes are literals the builders consume and iced exposes no
/// way to read back, so these tests pin them to the 8-px grid the vendored
/// pixel faces render sharply — off-grid sizes blend instead (see the
/// pixel-font split in `PLANS-DONE.md`).
#[cfg(test)]
mod size_pins {
    use super::{FOOTER_TEXT_SIZE, ROW_LABEL_SIZE, ROW_TEXT_SIZE};

    #[test]
    fn browse_text_sizes_stay_on_the_pixel_grid() {
        assert_eq!(ROW_TEXT_SIZE, 16.0);
        assert_eq!(ROW_LABEL_SIZE, 16.0);
        assert_eq!(FOOTER_TEXT_SIZE, 16.0);
        for size in [ROW_TEXT_SIZE, ROW_LABEL_SIZE, FOOTER_TEXT_SIZE] {
            assert_eq!(size % 8.0, 0.0, "size {size} must sit on the 8-px grid");
        }
    }
}
