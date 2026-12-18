//! Browse list footers: the count-and-time line beneath a loaded list, its
//! cache key, and the helpers that stack it under the list.
//!
//! The list builders in the parent module pass their footer wording through
//! [`summary_footer`], which reuses the built text until [`SummaryKey`] changes.

use iced::{
    Element, Length,
    widget::{Column, Text},
};

use crate::ui::{CurrentView, Message, bevel, theme};

use super::text::{list_count_summary, with_cache_note};
use super::{FOOTER_TEXT_SIZE, LazyRow};

/// The status strip's height in px: the browse footers' count-and-time line
/// sits in this fixed band, tall enough for the 16px footer text with a few
/// px of margin above and below, as the base skin's playlist status strip is.
const STATUS_STRIP_HEIGHT: f32 = 24.0;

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
            .color(theme::lcd_green())
            .into(),
    )
}

/// Stacks a loaded list above its footer's status strip and fills the browse
/// panel; the shared layout of both footer paths. The footer line draws in a
/// [`bevel::sunken_panel`] strip painted pure black, the base skin's
/// dedicated status strip, with the line in the LCD green the rows use.
fn footer_column<'a>(
    list: Element<'a, Message>,
    footer: Element<'a, Message>,
) -> Element<'a, Message> {
    Column::new()
        .push(list)
        .push(bevel::sunken_panel(footer, STATUS_STRIP_HEIGHT))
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
            .font(theme::ui_font())
            .color(theme::lcd_green());
        Element::from(text)
    });
    footer_column(list, Element::from(footer))
}

/// Wraps a playlist list in a footer naming how many rows it holds; the artists
/// list builds its own count-and-album footer ([`super::super::view_artists`]) and the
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

#[cfg(test)]
thread_local! {
    static SUMMARY_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many list summary footers the current test thread has built. Test-only.
#[cfg(test)]
pub(in crate::ui::views) fn summary_build_count() -> usize {
    SUMMARY_BUILDS.with(std::cell::Cell::get)
}
