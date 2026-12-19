//! The transient Sort panel: a modal overlay over the normal-mode screen
//! listing the fields the showing browse level can reorder by, each as an
//! ascending and a descending row, plus Close. The rows come from
//! [`sort_rows_for`], derived from the same per-level field list the sort
//! handler accepts, so a row on screen is always a row that reorders
//! something.

use iced::Element;
use iced::widget::Column;

use crate::ui::handlers;
use crate::ui::message::{SortField, SortOrder};
use crate::ui::{CurrentView, Message};

use super::labeled_button;
use super::modal::{modal_overlay, panel_heading};
use super::options::options_row_style;

/// The Sort panel's row labels, as drawn: each field's own word with the
/// direction's `Asc`/`Desc` short form after a colon. `Title` is the Name
/// field's word on a song or album list, where the key is the row's rendered
/// `artist - title` text; `Name` is the word on the artist, playlist, and group
/// lists, whose rows carry a name and no song fields. The labels are `static`
/// constants so the panel needs no allocation per frame, like the options
/// menu's rows. Pure so the wording is testable without a renderer.
pub fn sort_field_label(field: SortField, order: SortOrder, group: bool) -> &'static str {
    let (asc, desc) = match field {
        SortField::Name if group => ("Name: Asc", "Name: Desc"),
        SortField::Name => ("Title: Asc", "Title: Desc"),
        SortField::Artist => ("Artist: Asc", "Artist: Desc"),
        SortField::Album => ("Album: Asc", "Album: Desc"),
        SortField::TrackNumber => ("Track #: Asc", "Track #: Desc"),
        SortField::Length => ("Length: Asc", "Length: Desc"),
        SortField::Year => ("Year: Asc", "Year: Desc"),
    };
    match order {
        SortOrder::Ascending => asc,
        SortOrder::Descending => desc,
    }
}

/// One row of the Sort panel: the field it sorts by, the direction it sorts in,
/// and the label it draws.
pub(in crate::ui) struct SortRow {
    /// The field the row sorts by.
    pub field: SortField,
    /// The direction the row sorts in.
    pub order: SortOrder,
    /// The button's label, from [`sort_field_label`].
    pub label: &'static str,
}

/// Whether the showing level `view` is one whose rows carry a name and no song
/// fields — the artist, playlist, genre, year, and composer lists. The panel
/// names the Name field after this, and the song/album levels' field lists
/// decide the rest of the rows.
fn is_group_level(view: &CurrentView) -> bool {
    matches!(
        view,
        CurrentView::Artists
            | CurrentView::Playlists
            | CurrentView::Genres
            | CurrentView::Years
            | CurrentView::Composers
    )
}

/// The Sort panel's rows for the browse level `view`: every field
/// [`handlers::browse::ordering::sort_fields_for`] offers, in an
/// ascending-then-descending pair, then the Close row's count. So the panel
/// lists Title, Artist, Album, Track #, and Length (ten rows) over a song list,
/// Title, Artist, Year, and Length over an album list, and Name over every other
/// level. The panel draws exactly these rows and the sort handler accepts
/// exactly these for the showing level, so the two cannot drift.
pub fn sort_rows_for(view: &CurrentView) -> Vec<SortRow> {
    let group = is_group_level(view);
    let mut rows = Vec::new();
    for field in handlers::browse::ordering::sort_fields_for(view) {
        for order in [SortOrder::Ascending, SortOrder::Descending] {
            rows.push(SortRow {
                field: *field,
                order,
                label: sort_field_label(*field, order, group),
            });
        }
    }
    rows
}

/// Stacks the transient Sort panel over `base` through [`modal_overlay`]: the
/// tape `SORT` heading, one button per [`sort_rows_for`] row publishing
/// [`Message::SortFieldSelected`] with its own field and direction (which
/// reorders the showing list and closes the panel), and a `Close` row. The
/// backdrop and `Close` publish [`Message::ToggleSortMenu`], and Escape closes
/// the panel through the shared transient-panel closer without reordering
/// anything. `selected` highlights the keyboard row — the OPTIONS menu's
/// row-highlight style — without changing the labels or mouse messages; the
/// `Close` row sits at the field rows' count. Like the options menu the panel
/// maps `base` to [`Message::Ignored`], so a covered control cannot act behind
/// it.
pub fn view_sort_menu_overlay<'a>(
    base: Element<'a, Message>,
    view: &CurrentView,
    selected: usize,
) -> Element<'a, Message> {
    // The Sort panel keeps the options menu's tighter 8-px row spacing, so it
    // starts from a bare Column but shares the panels' tape heading.
    let mut content = Column::new()
        .spacing(8)
        .align_x(iced::alignment::Horizontal::Center)
        .push(panel_heading("SORT"));
    let rows = sort_rows_for(view);
    for (index, row) in rows.iter().enumerate() {
        content = content.push(
            labeled_button(row.label, Message::SortFieldSelected(row.field, row.order))
                .style(move |_, status| options_row_style(index == selected, status)),
        );
    }
    let close_index = rows.len();
    content = content.push(
        labeled_button("Close", Message::ToggleSortMenu)
            .style(move |_, status| options_row_style(close_index == selected, status)),
    );

    modal_overlay(
        base.map(|_| Message::Ignored),
        content,
        Message::ToggleSortMenu,
    )
}
