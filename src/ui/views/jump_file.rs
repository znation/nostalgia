//! The transient Jump to File panel: a modal overlay over the showing song
//! list with a filter box and one row per matching title.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use iced::{
    Element, Length,
    widget::{Button, Column, Scrollable, Text},
};

use crate::ui::{Message, style, theme};

use super::browse::rows::LazyRow;
use super::modal::{modal_overlay, panel_column};
use super::{PANEL_TEXT_SIZE, chrome_text_input, labeled_button};

mod matching;
pub(crate) use matching::*;

/// The Jump to File box's widget id, so `J` can focus it on opening.
pub const JUMP_FILE_INPUT_ID: &str = "nostalgia-jump-file";

/// The Jump to File match list's widget id, so a highlight move can reveal
/// its row.
pub const JUMP_FILE_LIST_ID: &str = "nostalgia-jump-file-list";

/// A Jump to File row's drawn height, matching the label's vertical button
/// padding so the reveal arithmetic follows the list's real row pitch.
pub const JUMP_FILE_ROW_HEIGHT: f32 = 32.0;

/// The vertical gap between two Jump to File rows.
pub const JUMP_FILE_ROW_SPACING: f32 = 2.0;

/// The match list's padding on every side; its top edge offsets the first
/// row from the scrollable's top.
pub const JUMP_FILE_LIST_PADDING: f32 = 4.0;

/// The match list's fixed height, which a page of matches fits without
/// clipping a row.
pub const JUMP_FILE_LIST_HEIGHT: f32 = 180.0;

/// How many matches Page Up and Page Down move the highlight by: the rows
/// that fit the fixed-height match list.
pub const JUMP_FILE_PAGE_ROWS: isize = 5;

/// The source index the Jump to File panel highlights: `selected` when it is
/// still one of the `matches`, otherwise the first match. `None` for an empty
/// match list.
///
/// The view and the submit handler both call this one function, so the row
/// drawn with the selection bar and the row Enter or `Jump` plays cannot
/// drift. A selection that outlived a changed filter falls back to the first
/// match, the same as `None`.
pub(crate) fn jump_file_highlighted(matches: &[usize], selected: Option<usize>) -> Option<usize> {
    selected
        .filter(|index| matches.contains(index))
        .or_else(|| matches.first().copied())
}

/// The label a Jump to File row draws for the source `index`: its 1-based
/// position in the showing list, then a period, then its cached title.
///
/// `index` is the same 0-based source index [`jump_file_matches`] returns and
/// a row press dispatches, so a filtered list keeps the number its source list
/// shows instead of renumbering the matches.
pub(crate) fn jump_file_row_label(index: usize, title: &str) -> String {
    #[cfg(test)]
    LABEL_BUILDS.with(|count| count.set(count.get() + 1));
    format!("{}. {title}", index + 1)
}

/// The style for a Jump to File row, colored by whether it is highlighted.
///
/// `highlighted` marks the row Enter or `Jump` plays: it takes the browse
/// selection style — the blue [`theme::row_highlight()`] bar behind white
/// [`theme::playing_row_text()`] — while every other row keeps the flat green
/// playlist-row colors. Pure, like `super::browse::rows::browse_row_style`, so
/// the colors are testable without a renderer.
pub(crate) fn jump_file_row_style(
    highlighted: bool,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style {
    super::browse::rows::browse_row_style(status, false, highlighted)
}

// Counts match-list, match-row, and row-label builds on the current test
// thread, so a test can prove the panel reuses its built rows across view
// refreshes, rebuilds only the rows a moved highlight changes, and does not
// format every label again when it reuses the cached ones.
#[cfg(test)]
thread_local! {
    static MATCH_LIST_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static MATCH_ROW_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static LABEL_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many Jump to File match lists the current test thread has built.
#[cfg(test)]
pub(super) fn match_list_build_count() -> usize {
    MATCH_LIST_BUILDS.with(std::cell::Cell::get)
}

/// How many Jump to File match rows the current test thread has built.
#[cfg(test)]
pub(super) fn match_row_build_count() -> usize {
    MATCH_ROW_BUILDS.with(std::cell::Cell::get)
}

/// How many Jump to File row labels the current test thread has formatted.
#[cfg(test)]
pub(super) fn label_build_count() -> usize {
    LABEL_BUILDS.with(std::cell::Cell::get)
}

/// The cached match list's dependency: everything that changes the rows it
/// builds. The list reuses its built buttons while these are equal, so a
/// view rebuild driven by a playback poll or marquee tick does not re-filter
/// the whole song list or rebuild every match row. Production lists bump
/// `epoch` whenever their titles change (see `BrowseList`); `title_count`
/// keeps the empty-list wording honest for any caller that does not. When the
/// caller shares a highlight cell, `selected` is left out because the cached
/// rows restyle from that cell; a caller without one still keys on it.
#[derive(Clone, Copy, PartialEq, Eq)]
struct MatchListKey {
    epoch: u64,
    query: u64,
    title_count: usize,
    selected: Option<usize>,
}

/// A stable hash of the typed query, so an unchanged filter reuses the built
/// rows without comparing (or re-filtering) the whole title list.
fn query_hash(query: &str) -> u64 {
    use std::hash::{Hash, Hasher};

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    query.hash(&mut hasher);
    hasher.finish()
}

/// A match row's label: the player's cached text, or one this rebuilt list
/// formatted because no current cache was handed to it. Both yield an owned
/// string only when the row actually builds.
#[derive(Clone)]
enum RowLabel {
    Cached(Arc<str>),
    Formatted(String),
}

impl RowLabel {
    fn text(&self) -> String {
        match self {
            Self::Cached(label) => label.as_ref().to_owned(),
            Self::Formatted(label) => label.clone(),
        }
    }
}

/// The cache key for one match row: what changes the widget it builds. The
/// list epoch revises the title cache and `index` names the source row.
/// `highlighted` is used only when the caller shares no highlight cell: then
/// a move rebuilds the two rows it changes. With a shared cell the rows read
/// the current highlight when drawn, so their keys stay stable across a move.
#[derive(Clone, Copy, PartialEq, Eq)]
struct MatchRowKey {
    epoch: u64,
    index: usize,
    highlighted: bool,
}

/// Builds one match row button from its label and key. [`LazyRow`] calls this
/// only when the row's [`MatchRowKey`] changes, so a view refresh or a
/// highlight move that leaves a row alone reuses that row's built button. When
/// `highlight` is present, the style reads the shared current highlight at
/// draw time instead of baking it into the key, so a highlight move rebuilds
/// no row at all.
fn match_row(
    label: String,
    key: &MatchRowKey,
    highlight: Option<Rc<Cell<Option<usize>>>>,
) -> Element<'static, Message> {
    #[cfg(test)]
    MATCH_ROW_BUILDS.with(|count| count.set(count.get() + 1));

    let baked = key.highlighted;
    let index = key.index;
    Button::new(Text::new(label).size(PANEL_TEXT_SIZE))
        .width(Length::Fill)
        .height(Length::Fixed(JUMP_FILE_ROW_HEIGHT))
        .on_press(Message::JumpFileRowSelected {
            epoch: key.epoch,
            index,
        })
        .style(move |_theme, status| {
            let highlighted = highlight
                .as_ref()
                .map_or(baked, |cell| cell.get() == Some(index));
            jump_file_row_style(highlighted, status)
        })
        .into()
}

/// Builds one row per title matching `query`, numbered by its source position,
/// with the highlighted row drawn from `highlight`'s current value, or from
/// [`jump_file_highlighted`] over `key.selected` when no cell is shared.
/// Called by the list cache only when [`MatchListKey`] changes; each row is
/// itself cached by [`MatchRowKey`], so a move rebuilds only the two rows a
/// cell-less caller changes, and no row at all with a shared cell.
fn match_rows(
    query: &str,
    titles: &[String],
    cached: Option<(&[usize], &[Arc<str>])>,
    key: &MatchListKey,
    highlight: Option<&Rc<Cell<Option<usize>>>>,
) -> Column<'static, Message> {
    #[cfg(test)]
    MATCH_LIST_BUILDS.with(|count| count.set(count.get() + 1));

    let computed;
    let (matches, labels) = match cached {
        Some((matches, labels)) => {
            debug_assert_eq!(matches.len(), labels.len());
            (matches, Some(labels))
        }
        None => {
            computed = jump_file_matches(titles, query);
            (&computed[..], None)
        }
    };
    let highlighted = highlight.map_or_else(
        || jump_file_highlighted(matches, key.selected),
        |cell| cell.get(),
    );
    let mut rows = Column::new()
        .spacing(JUMP_FILE_ROW_SPACING)
        .padding(JUMP_FILE_LIST_PADDING);
    for (position, &index) in matches.iter().enumerate() {
        // A cached label is only shared here; the row turns it into its own
        // string only when its [`MatchRowKey`] changes. With no current cache
        // the labels are formatted once for this rebuilt list, as before.
        let label = match labels {
            Some(labels) => RowLabel::Cached(Arc::clone(&labels[position])),
            None => RowLabel::Formatted(jump_file_row_label(index, &titles[index])),
        };
        let row_key = MatchRowKey {
            epoch: key.epoch,
            index,
            // A shared highlight restyles through the cell, so the key must
            // not carry it or every move would rebuild every matching row.
            highlighted: highlight.is_none() && highlighted == Some(index),
        };
        let row_highlight = highlight.cloned();
        rows = rows.push(LazyRow::new(row_key, move |key: &MatchRowKey| {
            match_row(label.text(), key, row_highlight.clone())
        }));
    }
    if titles.is_empty() {
        rows = rows.push(
            Text::new("No songs")
                .size(PANEL_TEXT_SIZE)
                .color(theme::text()),
        );
    } else if highlighted.is_none() {
        rows = rows.push(
            Text::new("No matching songs")
                .size(PANEL_TEXT_SIZE)
                .color(theme::text()),
        );
    }
    rows
}

/// Stacks the transient Jump to File panel over `base`.
///
/// The panel is modal (see [`modal_overlay`]): `Close` and the backdrop each
/// publish [`Message::ToggleJumpFile`], while `Jump` and Enter in the box
/// publish [`Message::JumpFileSubmitted`] and `Enqueue` publishes
/// [`Message::JumpFileEnqueued`]. Each matching row publishes
/// [`Message::JumpFileRowSelected`] with the `epoch` of the list that supplied
/// `titles` and its source index. Every row is numbered with its source
/// position by [`jump_file_row_label`]; the row [`jump_file_highlighted`]
/// resolves from `selected` — the first match until the user moves it — is
/// the row Enter or `Jump` plays and carries the browse selection style
/// through [`jump_file_row_style`]. An empty list reads `No songs`; a list
/// with no match reads `No matching songs`. No state or playback is touched
/// here.
///
/// The rows are wrapped in a [`LazyRow`] keyed by [`MatchListKey`], and each
/// match row is cached by its own [`MatchRowKey`], so view refreshes whose
/// filter and list epoch are unchanged reuse every row. `highlight` is the
/// player's shared [`MatchCache`] cell: the view writes the resolved highlight
/// into it on every refresh and the cached rows read it when drawn, so moving
/// the highlight rebuilds neither the list nor any row. Without a cell the
/// selection stays in the list key and a move rebuilds only the two affected
/// rows, formatting only their labels. `cached` carries the player's
/// [`MatchCache`] indices and labels when they are current for this query and
/// list revision (the caller validates them through [`MatchCache::current`]);
/// the rows then reuse those labels instead of formatting every title again,
/// and a `None` means the cache is stale and the rows filter and format
/// themselves.
pub fn view_jump_file_overlay<'a>(
    base: Element<'a, Message>,
    query: &'a str,
    titles: &'a [String],
    epoch: u64,
    selected: Option<usize>,
    cached: Option<(&'a [usize], &'a [Arc<str>])>,
    highlight: Option<Rc<Cell<Option<usize>>>>,
) -> Element<'a, Message> {
    // Resolve the highlight before the cached list is reused, so the cell the
    // built rows read is current even when this refresh rebuilds no widget.
    if let Some(cell) = highlight.as_ref() {
        let current = match cached {
            Some((matches, _)) => jump_file_highlighted(matches, selected),
            None => jump_file_highlighted(&jump_file_matches(titles, query), selected),
        };
        cell.set(current);
    }
    let rows = LazyRow::new(
        MatchListKey {
            epoch,
            query: query_hash(query),
            title_count: titles.len(),
            // A shared highlight changes no built row, so it stays out of the
            // list key; without one the key still carries the selection.
            selected: if highlight.is_some() { None } else { selected },
        },
        move |key: &MatchListKey| match_rows(query, titles, cached, key, highlight.as_ref()).into(),
    );

    let input = chrome_text_input(
        "Filter songs",
        query,
        JUMP_FILE_INPUT_ID,
        Message::JumpFileChanged,
        Message::JumpFileSubmitted,
    );
    let content = panel_column("JUMP TO FILE")
        .push(input)
        .push(
            Scrollable::new(rows)
                .id(JUMP_FILE_LIST_ID)
                .width(Length::Fill)
                .height(Length::Fixed(JUMP_FILE_LIST_HEIGHT))
                .style(|_theme, _status| style::playlist_scrollable_style()),
        )
        .push(
            iced::widget::Row::new()
                .spacing(10)
                .push(labeled_button("Jump", Message::JumpFileSubmitted))
                .push(labeled_button("Enqueue", Message::JumpFileEnqueued))
                .push(labeled_button("Close", Message::ToggleJumpFile)),
        );
    modal_overlay(base, content, Message::ToggleJumpFile)
}
