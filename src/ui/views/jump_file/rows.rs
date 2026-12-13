//! The cached Jump to File match rows: their labels, cache keys, and builders.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use iced::{
    Element, Length,
    widget::{Button, Column, Text},
};

use crate::ui::{Message, theme};

use super::super::PANEL_TEXT_SIZE;
use super::super::browse::rows::LazyRow;
use super::{
    JUMP_FILE_LIST_PADDING, JUMP_FILE_ROW_HEIGHT, JUMP_FILE_ROW_SPACING, MatchListKey,
    jump_file_highlighted, jump_file_matches, jump_file_row_label, jump_file_row_style,
};
#[cfg(test)]
use super::{MATCH_LIST_BUILDS, MATCH_ROW_BUILDS};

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
pub(super) struct MatchRowKey {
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
pub(super) fn match_rows(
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
