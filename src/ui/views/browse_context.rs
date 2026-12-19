//! The transient browse context menu: a modal overlay a browse row's right
//! press opens, listing the actions the showing browse level offers plus
//! Close. Its rows come from
//! [`handlers::browse::context::context_rows_for`], the same list the action
//! handler runs, so a row on screen is always an action that does something
//! for the showing level — the shape the Sort panel shares.

use iced::Element;
use iced::widget::Column;

use crate::ui::handlers;
use crate::ui::message::BrowseContextRow;
use crate::ui::{CurrentView, Message};

use super::labeled_button;
use super::modal::{modal_overlay, panel_heading};
use super::options::options_row_style;

/// The heading the menu draws above its rows. The view test pins the same
/// string.
pub(in crate::ui) const HEADING: &str = "BROWSE";

/// Stacks the transient context menu over `base` through [`modal_overlay`]:
/// the tape [`HEADING`], one button per `context_rows_for` row publishing
/// [`Message::BrowseContextAction`] with its own action, and a `Close` row.
/// The backdrop and `Close` publish [`Message::CloseBrowseContext`], and
/// Escape closes the menu through the shared transient-panel closer without
/// running an action. `saved_list` adds the Playlists level's saved-list rows
/// when the right-pressed row is a saved list's sentinel, with the move rows
/// only for a side that has a neighbour in stored order; the caller computes
/// it, so a library playlist row draws no such row.
/// `saved_lists_exist` draws the song levels' `Add to list` row after
/// `Save list`; with no saved lists the row is absent, so the menu never
/// draws an append with nowhere to go. `queued_here` labels the song levels'
/// `Play next` row `Cancel play next` when the selected row is already
/// queued, so the same row toggles the queue off. `row_move` draws the selected
/// row's `Move row up`, `Move row down`, `Move row to top`, and `Move row to
/// bottom` between `Add to list` and `Sort` for the moves that would change
/// the order; the caller passes `None` for a saved-list sentinel row so its
/// `Move list up`/`Move list down` rows keep the menu's only move vocabulary.
/// Like
/// the Sort panel the menu maps `base` to [`Message::Ignored`], so a covered
/// control cannot act behind it. `selected` highlights the keyboard row — the
/// OPTIONS menu's row-highlight style — without changing the labels or mouse
/// messages; the `Close` row sits at the action rows' count.
pub fn view_browse_context_overlay<'a>(
    base: Element<'a, Message>,
    view: &CurrentView,
    saved_list: Option<handlers::browse::context::SavedListActions>,
    saved_lists_exist: bool,
    queued_here: bool,
    row_move: Option<handlers::browse::context::RowMoveActions>,
    selected: usize,
) -> Element<'a, Message> {
    // The menu keeps the Sort panel's tighter 8-px row spacing rather than the
    // naming panels' 10-px body, so it starts from a bare Column and shares
    // only the panels' tape heading.
    let mut content = Column::new()
        .spacing(8)
        .align_x(iced::alignment::Horizontal::Center)
        .push(panel_heading(HEADING));
    let rows = handlers::browse::context::context_rows_for(
        view,
        saved_list,
        saved_lists_exist,
        queued_here,
        row_move,
    );
    let close_index = rows.len();
    for (index, BrowseContextRow { label, action }) in rows.into_iter().enumerate() {
        content = content.push(
            labeled_button(label, Message::BrowseContextAction(action))
                .style(move |_, status| options_row_style(index == selected, status)),
        );
    }
    content = content.push(
        labeled_button("Close", Message::CloseBrowseContext)
            .style(move |_, status| options_row_style(close_index == selected, status)),
    );

    modal_overlay(
        base.map(|_| Message::Ignored),
        content,
        Message::CloseBrowseContext,
    )
}
