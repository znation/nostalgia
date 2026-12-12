//! Browse row and list construction: the row coloring, the widget id and row
//! geometry, the scrollable list that lays out numbered rows, and the list
//! builders with their count and playing-time footers.
//!
//! These are the widget pieces the public browse views in the parent module
//! assemble. The pure wording, row-label, and summary resolution they draw
//! lives in the [`text`] submodule; this module knows nothing about
//! `WinampPlayer` or the update loop.

use std::borrow::Cow;

use iced::{
    Background, Element, Length, Size,
    widget::{Button, Column, MouseArea, Row, Scrollable, Text, button, container, text::Wrapping},
};

use crate::library::{Album, Song};
use crate::ui::loading::report_names_auth_failure;
use crate::ui::{CurrentView, Message, style, theme};

use super::super::spacer;

mod lazy;
pub(in crate::ui::views) mod text;

// Shared by the row and strip elements that build once per key, so each uses
// the same build-on-key-change cache.
pub(in crate::ui::views) use self::lazy::LazyRow;
#[cfg(test)]
pub(in crate::ui::views) use self::lazy::layout_computation_count;

use self::text::{
    ROW_MARKER, album_list_summary, album_row, list_count_summary, row_number_prefix,
    song_list_summary, song_row, with_cache_note,
};

/// The style for a browse row, colored by whether it is playing or selected.
///
/// Starts from the flat [`style::playlist_row_style`], so an ordinary row is
/// green on the near-black well and still lifts and sinks under the cursor.
/// A selected row draws the blue [`theme::row_highlight()`] bar in every
/// hover/press state; a playing or selected row draws white
/// [`theme::playing_row_text()`]. A row that is both playing and selected keeps
/// the bar and stays identifiable by its `▶` prefix. Pure, so the colors —
/// which iced's `Element` API gives no way to read back from the built
/// `Button`, and whose closure runs only at render time — are testable.
pub(in crate::ui::views) fn browse_row_style(
    status: button::Status,
    is_current: bool,
    is_selected: bool,
) -> button::Style {
    let mut row = style::playlist_row_style(status);
    if is_selected {
        row.background = Some(Background::Color(theme::row_highlight()));
    }
    if is_current || is_selected {
        row.text_color = theme::playing_row_text();
    }
    row
}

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

/// Flattens the line breaks in a browse row's `title` to spaces. cosmic-text
/// starts a new `BufferLine` at `\n`, `\r\n`, or a lone `\r` even with
/// wrapping disabled, so a title carrying one would make its row taller than
/// [`BROWSE_ROW_HEIGHT`]; the scroll-to-row offset counts on every row having
/// exactly that pitch.
fn one_line_title<'a>(title: Cow<'a, str>) -> Cow<'a, str> {
    if title.contains('\n') || title.contains('\r') {
        Cow::Owned(
            title
                .chars()
                .map(|character| match character {
                    '\n' | '\r' => ' ',
                    other => other,
                })
                .collect(),
        )
    } else {
        title
    }
}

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
/// would invalidate the queue itself).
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
    let key = list_key(
        list,
        epoch,
        queued,
        selected,
        rows.len(),
        rows.iter().position(|(_, _, is_current)| *is_current),
        empty_label,
    );
    cached_list(key, move |key: &ListKey| {
        #[cfg(test)]
        LIST_BUILDS.with(|count| count.set(count.get() + 1));
        scrollable_list_element(&rows, key)
    })
}

/// The test-only `scrollable_list` wrapper's lazy equivalent, for a caller
/// that can state the list's shape without
/// collecting its rows: `row_count` is how many rows the list will yield and
/// `current` the position of its playing row. The [`ListKey`] comes from those,
/// so an unchanged refresh reuses the built list without walking or allocating
/// a tuple per row; `rows` runs only when the key changes. The production
/// browse views use this one, because the whole screen is rebuilt on every
/// playback poll and a large song list would otherwise collect tens of
/// thousands of borrowed title and label tuples to discover it had no work to
/// do.
#[allow(clippy::too_many_arguments)]
pub(in crate::ui::views) fn scrollable_list_lazy<'a>(
    list: &CurrentView,
    epoch: u64,
    queued: Option<usize>,
    selected: Option<usize>,
    row_count: usize,
    current: Option<usize>,
    empty_label: &'a str,
    rows: impl Fn() -> Vec<(Cow<'a, str>, Cow<'a, str>, bool)> + 'a,
) -> Element<'a, Message> {
    let key = list_key(
        list,
        epoch,
        queued,
        selected,
        row_count,
        current,
        empty_label,
    );
    cached_list(key, move |key: &ListKey| {
        #[cfg(test)]
        {
            LIST_BUILDS.with(|count| count.set(count.get() + 1));
            ROW_SOURCE_BUILDS.with(|count| count.set(count.get() + 1));
        }
        let rows = rows();
        scrollable_list_element(&rows, key)
    })
}

/// The cache key both list builders share, from values the caller already has.
fn list_key(
    list: &CurrentView,
    epoch: u64,
    queued: Option<usize>,
    selected: Option<usize>,
    row_count: usize,
    current: Option<usize>,
    empty_label: &str,
) -> ListKey {
    ListKey {
        list: std::mem::discriminant(list),
        epoch,
        rows: row_count,
        queued,
        selected,
        current,
        empty_label: empty_label.to_string(),
    }
}

/// Wraps a built-list builder in the whole-list [`LazyRow`]. The outer key
/// carries the selected, queued, and playing markers, so a poll whose view did
/// not change keeps the whole scrollable element while a marker move rebuilds
/// it and lets each inner [`RowKey`] reuse every row except the two the move
/// changed.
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
        let is_selected = key.selected == Some(position);
        let is_queued = key.queued == Some(position);
        // The built row is cached across views by its dependency: the list
        // browse level, epoch, the row's position and flags. The epoch is the row text's
        // revision too — `BrowseList` bumps it on every store and reorder,
        // together with the cached titles and labels — so this key does not
        // rescan the text each refresh.
        let row_key = RowKey {
            list: key.list,
            epoch: key.epoch,
            position,
            is_current: *is_current,
            is_selected,
            is_queued,
        };
        let title = title.to_string();
        let label = label.to_string();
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
/// text, and `rows` keeps a shorter replacement from reusing rows past its
/// end. The selected and queued positions and the playing row move the
/// markers without changing the rows; `empty_label` keeps a loading, failed,
/// or empty list from showing another list's placeholder. A playback or
/// position poll changes none of them, so the list keeps its built element.
#[derive(Clone, PartialEq, Eq)]
struct ListKey {
    list: std::mem::Discriminant<CurrentView>,
    epoch: u64,
    rows: usize,
    queued: Option<usize>,
    selected: Option<usize>,
    current: Option<usize>,
    empty_label: String,
}

/// The cache key for one browse row: what changes the widget it builds. The
/// browse level identifies the list, and its epoch revises its cached titles and labels;
/// `BrowseList` bumps it on every store and reorder, so a text change always
/// rebuilds the affected rows without rescanning their text here.
#[derive(Clone, Copy, PartialEq, Eq)]
struct RowKey {
    list: std::mem::Discriminant<CurrentView>,
    epoch: u64,
    position: usize,
    is_current: bool,
    is_selected: bool,
    is_queued: bool,
}

// Counts browse row builds on the current test thread, so a test can prove
// the real list reuses cached rows instead of rebuilding them.
#[cfg(test)]
thread_local! {
    static ROW_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static LIST_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static ROW_SOURCE_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many browse rows the current test thread has built. Test-only.
#[cfg(test)]
pub(in crate::ui::views) fn row_build_count() -> usize {
    ROW_BUILDS.with(std::cell::Cell::get)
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

#[cfg(test)]
thread_local! {
    static SUMMARY_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many list summary footers the current test thread has built. Test-only.
#[cfg(test)]
pub(in crate::ui::views) fn summary_build_count() -> usize {
    SUMMARY_BUILDS.with(std::cell::Cell::get)
}

/// The widgets a row's title leads with: a non-playing row draws its
/// `{n}. ` number alone in the letterform face, while a playing row draws
/// the [`text::ROW_MARKER`] glyph with [`theme::shape_font`] (the only face
/// that covers `▶` crisply — Silkscreen's `▶` falls back to an anti-aliased
/// shape), one [`ROW_MARKER_GAP`] space wide, then the same number.
/// `text::row_prefix` (the test-fenced composition pin) composes the same
/// strings; this builds them from the same pieces so the faces can differ.
fn row_prefix_mark(position: usize, is_current: bool) -> Element<'static, Message> {
    if is_current {
        Row::new()
            .push(
                Text::new(ROW_MARKER)
                    .size(ROW_TEXT_SIZE)
                    .font(theme::shape_font()),
            )
            .push(spacer(ROW_MARKER_GAP))
            .push(
                Text::new(row_number_prefix(position))
                    .size(ROW_TEXT_SIZE)
                    .font(theme::ui_font()),
            )
            .into()
    } else {
        Text::new(row_number_prefix(position))
            .size(ROW_TEXT_SIZE)
            .font(theme::ui_font())
            .into()
    }
}

/// Builds one browse row button from its owned text and flags. `LazyRow`
/// calls this only when the row's [`RowKey`] changes, so the strings are owned
/// by the cached element and the row can outlive the view that first built it.
fn row_button(
    title: String,
    label: String,
    epoch: u64,
    position: usize,
    is_current: bool,
    is_selected: bool,
) -> Element<'static, Message> {
    #[cfg(test)]
    ROW_BUILDS.with(|count| count.set(count.get() + 1));

    let button = Button::new(
        Row::new()
            .width(Length::Fill)
            .push(row_prefix_mark(position, is_current))
            // A wrapped title would make its row taller than
            // BROWSE_ROW_HEIGHT and break the absolute scroll offset.
            // The fill container clips a title wider than its column so
            // it cannot draw under the right-aligned label.
            .push(
                container(
                    Text::new(one_line_title(Cow::Owned(title)))
                        .size(ROW_TEXT_SIZE)
                        .font(theme::ui_font())
                        .wrapping(Wrapping::None),
                )
                .width(Length::Fill)
                .clip(true),
            )
            .push(spacer(10.0))
            .push(Text::new(label).size(ROW_LABEL_SIZE).font(theme::ui_font())),
    )
    .width(Length::Fill)
    .on_press(Message::SelectRow {
        epoch,
        index: position,
    })
    .style(move |_theme, status| browse_row_style(status, is_current, is_selected));

    // A right press selects the row and opens the context menu over it. The
    // MouseArea wraps the button rather than containing it, and iced only asks
    // a widget that did not capture the event, so the button keeps handling
    // the left button (selection, double-click to open) and the area sees only
    // the right and middle presses. The epoch and position come from the same
    // cached row key as the left press's `SelectRow`, so a menu opened from a
    // row rendered before its list was replaced is rejected like a stale left
    // press.
    MouseArea::new(button)
        .on_right_press(Message::BrowseRowContext {
            epoch,
            index: position,
        })
        .into()
}

/// Builds an album list: the shared body of [`super::view_albums`] and
/// [`super::view_all_albums`], mapping each album to an [`album_row`] by its
/// position in `albums` and pairing it with the cached title and running time
/// at the same index (see [`album_row`]). `epoch` and `selected` reach
/// [`scrollable_list_lazy`], so every row press selects and the selected row draws
/// the blue bar. `placeholder` is the caller's [`text::browse_placeholder`] wording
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
    placeholder: &'a str,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    let rows = scrollable_list_lazy(
        view,
        epoch,
        None,
        selected,
        albums.len(),
        None,
        placeholder,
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

/// Appends an already-built footer line beneath a loaded list, filling the
/// browse panel. The uncached path, used by the item-count-only Playlists
/// footer ([`list_with_count`]); the list footers that sum their rows go
/// through [`summary_footer`], which reuses their wording across refreshes.
/// Callers skip this for an empty list, whose loading, error, or empty
/// placeholder must stay alone beneath the rows it replaces.
pub(in crate::ui::views) fn with_footer<'a>(
    list: Element<'a, Message>,
    footer: String,
) -> Element<'a, Message> {
    footer_column(
        list,
        Text::new(footer)
            .size(FOOTER_TEXT_SIZE)
            .font(theme::ui_font())
            .into(),
    )
}

/// Stacks a loaded list above a footer element and fills the browse panel;
/// the shared layout of both footer paths.
fn footer_column<'a>(
    list: Element<'a, Message>,
    footer: Element<'a, Message>,
) -> Element<'a, Message> {
    Column::new()
        .push(list)
        .push(footer)
        .width(Length::Fill)
        .height(Length::FillPortion(3))
        .into()
}

/// The cache key for one list's summary footer: everything its wording
/// depends on. The browse level identifies the footer, the list's epoch
/// revises its rows (`crate::ui::browse::BrowseList` bumps it on every store,
/// reorder, and removal), and the selection and offline-cache note change the
/// wording without touching the rows. A playback poll changes none of them,
/// so [`summary_footer`] reuses the text it already built instead of summing
/// the whole list's durations again.
#[derive(Clone, PartialEq, Eq)]
pub(in crate::ui::views) struct SummaryKey {
    list: std::mem::Discriminant<CurrentView>,
    epoch: u64,
    selected: Option<usize>,
    note: Option<String>,
}

impl SummaryKey {
    /// The key for a footer beneath `list`'s rows at `epoch`, with `selected`
    /// naming the highlighted row and `note` the offline-cache wording.
    pub(in crate::ui::views) fn new(
        list: &CurrentView,
        epoch: u64,
        selected: Option<usize>,
        note: Option<&str>,
    ) -> Self {
        Self {
            list: std::mem::discriminant(list),
            epoch,
            selected,
            note: note.map(str::to_owned),
        }
    }
}

/// Appends a loaded list's summary footer line beneath it, rebuilding the
/// wording only when [`SummaryKey`] changes. `build` sums the whole list (or
/// every group's songs), so it must not run on every view refresh: the footer
/// is wrapped in a [`LazyRow`] keyed by `key`, which runs `build` once per key
/// and reuses the built text for a playback or position poll. The built text
/// is owned, so it outlives the list slices `build` borrows.
pub(in crate::ui::views) fn summary_footer<'a>(
    list: Element<'a, Message>,
    key: SummaryKey,
    build: impl Fn() -> String + 'a,
) -> Element<'a, Message> {
    let footer = LazyRow::new(key, move |_key: &SummaryKey| {
        #[cfg(test)]
        SUMMARY_BUILDS.with(|count| count.set(count.get() + 1));
        let text = Text::new(build())
            .size(FOOTER_TEXT_SIZE)
            .font(theme::ui_font());
        Element::from(text)
    });
    footer_column(list, Element::from(footer))
}

/// Wraps a playlist list in a footer naming how many rows it holds; the artists
/// list builds its own count-and-album footer ([`super::view_artists`]) and the
/// other lists use their count-and-total or count-and-time footers instead. A
/// zero count returns `list` unchanged: the list is then showing its loading,
/// error, or empty placeholder, and a `0 playlists` footer beneath that wording
/// would describe rows the panel does not have.
pub(in crate::ui::views) fn list_with_count<'a>(
    list: Element<'a, Message>,
    count: usize,
    singular: &str,
    plural: &str,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    if count == 0 {
        return list;
    }
    with_footer(
        list,
        with_cache_note(list_count_summary(count, singular, plural), note),
    )
}

/// Builds a song list: the shared body of [`super::view_songs`],
/// [`super::view_all_songs`] and [`super::view_recently_played`], mapping each
/// song to a [`song_row`] by its
/// position in `songs` and pairing it with the cached title and length at the
/// same index (see [`song_row`]). `epoch`, `queued`, and `selected` reach
/// [`scrollable_list_lazy`], so every row press selects, the selected row draws
/// the blue bar, and the queued row's label gains its `Next` prefix.
/// `placeholder` is the caller's [`text::browse_placeholder`]
/// wording for an empty list; it differs between the callers because only a
/// search reads as "no matches". A non-empty list also appends the count-and-time
/// footer ([`song_list_summary`], which includes the selected row's length,
/// and the offline-cache note when `note` is present) beneath its rows; an
/// empty list returns only the scrollable so its loading, error, or empty
/// placeholder stays alone.
#[allow(clippy::too_many_arguments)]
pub(in crate::ui::views) fn song_list<'a>(
    songs: &'a [Song],
    titles: &'a [String],
    labels: &'a [String],
    view: &CurrentView,
    epoch: u64,
    selected: Option<usize>,
    current_track: Option<&str>,
    placeholder: &'a str,
    note: Option<&'a str>,
    queued: Option<usize>,
) -> Element<'a, Message> {
    let current = current_track.and_then(|id| songs.iter().position(|song| song.id.as_str() == id));
    // The builder marks every row whose id matches, as it always has; the key
    // only needs the first such row. Own the id so the cache's builder can hold
    // it without borrowing the caller's state guard.
    let current_track = current_track.map(str::to_owned);
    let list = scrollable_list_lazy(
        view,
        epoch,
        queued,
        selected,
        songs.len(),
        current,
        placeholder,
        move || {
            songs
                .iter()
                .enumerate()
                .map(|(index, song)| {
                    song_row(
                        song,
                        titles.get(index).map(String::as_str),
                        labels.get(index).map(String::as_str),
                        current_track.as_deref(),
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
