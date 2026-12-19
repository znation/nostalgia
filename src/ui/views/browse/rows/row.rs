//! One browse row's widget: its style, its playing-row prefix, and the button
//! that selects a row and opens its context menu.
//!
//! The list builders in the parent module cache one of these per row by the
//! row's [`RowKey`](super::RowKey); the style is pure so a test can read the
//! colors back.

use std::borrow::Cow;

use iced::{
    Background, Element, Length,
    widget::{Button, MouseArea, Row, Text, button, container, text::Wrapping},
};

use crate::ui::views::SelectionCell;
use crate::ui::{Message, style, theme};

use super::super::super::spacer;
use super::text::{ROW_MARKER, row_number_prefix};
use super::{ROW_LABEL_SIZE, ROW_MARKER_GAP, ROW_TEXT_SIZE};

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

/// Flattens the line breaks in a browse row's `title` to spaces. cosmic-text
/// starts a new `BufferLine` at `\n`, `\r\n`, or a lone `\r` even with
/// wrapping disabled, so a title carrying one would make its row taller than
/// [`BROWSE_ROW_HEIGHT`](super::BROWSE_ROW_HEIGHT); the scroll-to-row offset
/// counts on every row having exactly that pitch.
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

/// The widgets a row's title leads with: a non-playing row draws its
/// `{n}. ` number alone in the letterform face, while a playing row draws
/// the [`ROW_MARKER`] glyph with [`theme::shape_font`] (the only face
/// that covers `▶` crisply — Silkscreen's `▶` falls back to an anti-aliased
/// shape), one [`ROW_MARKER_GAP`] space wide, then the same number.
/// `super::text::row_prefix` (the test-fenced composition pin) composes the same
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
/// calls this only when the row's [`RowKey`](super::RowKey) changes, so the strings are owned
/// by the cached element and the row can outlive the view that first built it.
/// When `selection` is present, the button's style closure reads it at draw
/// time, so moving the selection restyles the cached row without rebuilding
/// it; otherwise the row's own `is_selected` flag is final. `row_drag_active`
/// tells the row a song-row drag is in progress: only then does the wrapping
/// [`MouseArea`] publish [`Message::RowDragHovered`] as the cursor moves over
/// the row, so an idle cursor publishes nothing and starting or ending a drag
/// rebuilds the rows once (the flag is part of their cache key).
#[allow(clippy::too_many_arguments)]
pub(super) fn row_button(
    title: String,
    label: String,
    epoch: u64,
    position: usize,
    is_current: bool,
    is_selected: bool,
    selection: Option<SelectionCell>,
    row_drag_active: bool,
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
    .style(move |_theme, status| {
        let is_selected = selection
            .as_ref()
            .map_or(is_selected, |cell| cell.get() == Some(position));
        browse_row_style(status, is_current, is_selected)
    });

    // A right press selects the row and opens the context menu over it. The
    // MouseArea wraps the button rather than containing it, and iced only asks
    // a widget that did not capture the event, so the button keeps handling
    // the left button (selection, double-click to open) and the area sees only
    // the right and middle presses. The epoch and position come from the same
    // cached row key as the left press's `SelectRow`, so a menu opened from a
    // row rendered before its list was replaced is rejected like a stale left
    // press.
    //
    // While a song-row drag is active the same area publishes the cursor's
    // move over the row as `RowDragHovered`, so the drag's selection follows
    // the cursor; the button captures only left presses and releases, so the
    // hover still reaches the area. The flag is part of the row's cache key,
    // so toggling it rebuilds the row once each way and an idle row carries no
    // hover publisher at all.
    let area = MouseArea::new(button).on_right_press(Message::BrowseRowContext {
        epoch,
        index: position,
    });
    if row_drag_active {
        area.on_move(move |_point| Message::RowDragHovered {
            epoch,
            index: position,
        })
        .into()
    } else {
        area.into()
    }
}

// Counts browse row builds on the current test thread, so a test can prove
// the real list reuses cached rows instead of rebuilding them.
#[cfg(test)]
thread_local! {
    static ROW_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many browse rows the current test thread has built. Test-only.
#[cfg(test)]
pub(in crate::ui::views) fn row_build_count() -> usize {
    ROW_BUILDS.with(std::cell::Cell::get)
}
