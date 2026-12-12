//! The transient Jump to File panel: a modal overlay over the showing song
//! list with a filter box and one row per matching title.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use iced::{
    Element, Length,
    widget::{Button, Column, Scrollable, Text},
};

use crate::ui::{CurrentView, Message, style, theme};

use super::browse::rows::LazyRow;
use super::modal::{modal_overlay, panel_column};
use super::{PANEL_TEXT_SIZE, chrome_text_input, labeled_button};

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

/// The source indices of the `titles` matching `query`, in list order.
///
/// The query is split on whitespace and an index matches when its title
/// contains every word as a case-insensitive substring, in any order; a blank
/// query has no words and matches every index. [`MatchCache`] filters through
/// the same lowercased comparison, and the view, the highlight moves, and the
/// submit handler all read its cached result, so the rows shown and the row
/// Enter plays cannot drift.
pub(crate) fn jump_file_matches(titles: &[String], query: &str) -> Vec<usize> {
    // A blank query matches every index without reading a title, so it neither
    // lowercases nor allocates one: opening the panel on a large library does
    // not pay a full title pass it would only discard.
    if query.split_whitespace().next().is_none() {
        return (0..titles.len()).collect();
    }
    jump_file_matches_lower(&lowercase_titles(titles), query, 0..titles.len())
}

/// The titles lowercased for a case-insensitive filter, built once per list
/// revision so typing on reuses them. Test builds count the titles sampled.
fn lowercase_titles(titles: &[String]) -> Vec<String> {
    titles
        .iter()
        .map(|title| {
            #[cfg(test)]
            LOWERCASE_TITLE_RUNS.with(|count| count.set(count.get() + 1));
            title.to_lowercase()
        })
        .collect()
}

/// [`jump_file_matches`] over `lowercase_titles`, restricted to `candidates`,
/// the source indices a previous query already matched. Every title matching
/// an extended query also matches the shorter query it extends, so typing on
/// can check only the previous matches instead of rescanning the whole list.
fn jump_file_matches_lower(
    lowercase_titles: &[String],
    query: &str,
    candidates: impl IntoIterator<Item = usize>,
) -> Vec<usize> {
    #[cfg(test)]
    FILTER_RUNS.with(|count| count.set(count.get() + 1));

    let query = query.to_lowercase();
    let words: Vec<&str> = query.split_whitespace().collect();
    candidates
        .into_iter()
        .filter(|&index| {
            #[cfg(test)]
            TITLE_CHECKS.with(|count| count.set(count.get() + 1));
            words
                .iter()
                .all(|word| lowercase_titles[index].contains(word))
        })
        .collect()
}

// Counts title-list filters the current test thread has run, so a test can
// prove the panel reuses one filtered match list across a highlight move
// instead of rescanning every title again.
#[cfg(test)]
thread_local! {
    static FILTER_RUNS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static TITLE_CHECKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static LOWERCASE_TITLE_RUNS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many title lists the current test thread has filtered. Test-only.
#[cfg(test)]
pub(crate) fn filter_run_count() -> usize {
    FILTER_RUNS.with(std::cell::Cell::get)
}

/// How many titles the current test thread's filters have checked, so a test
/// can prove an extended query checks only the previous matches. Test-only.
#[cfg(test)]
pub(crate) fn title_check_count() -> usize {
    TITLE_CHECKS.with(std::cell::Cell::get)
}

/// How many titles the current test thread has lowercased, so a test can prove
/// a typed query reuses the list revision's lowercased titles. Test-only.
#[cfg(test)]
pub(crate) fn lowercase_title_run_count() -> usize {
    LOWERCASE_TITLE_RUNS.with(std::cell::Cell::get)
}

/// One Jump to File match list, kept in the player so the view, the highlight
/// moves, and the submit handler reuse one filter result instead of each
/// rescanning the whole showing list.
///
/// Refreshing filters only when the list, its revision, or the typed query
/// changed. The key carries the list's identity as well as its epoch because
/// epochs count per list and two lists can carry the same number;
/// `title_count` stands in for the titles' revision when a list is emptied at
/// an unchanged epoch (see `BrowseList::clear`/`fail`), the same gap
/// [`MatchListKey`] covers for the built rows. A query that extends the cached
/// one checks only the cached matches: every title matching the longer query
/// also matches its prefix, so the dropped titles cannot match. The revision's
/// lowercased titles are kept too, so typing on compares the same copies
/// instead of lowercasing every candidate again.
#[derive(Default)]
pub(crate) struct MatchCache {
    key: Option<MatchCacheKey>,
    query: String,
    matches: Vec<usize>,
    /// The numbered labels for `matches`, in the same order. Shared with the
    /// view so a moved highlight can reuse them instead of formatting every
    /// match's label again.
    labels: Vec<Arc<str>>,
    /// The current list revision's titles lowercased for the filter, built on
    /// the first non-blank query and reused while the key still fits, so typing
    /// on does not lowercase every candidate title again. Released when the
    /// panel closes, since only an open panel reads it.
    lowercase_titles: Vec<String>,
    lowercase_titles_current: bool,
    /// The source index the view currently highlights, shared by every cached
    /// match row's style. The view writes the resolved highlight here on every
    /// refresh, so moving it restyles the cached rows without rebuilding their
    /// widgets (which would rebuild one [`LazyRow`] wrapper per match).
    highlight: Rc<Cell<Option<usize>>>,
}

/// What a [`MatchCache`] result was filtered from: the list revision. The
/// query is kept separately in [`MatchCache`] because an extended query reuses
/// the previous match list instead of invalidating it.
struct MatchCacheKey {
    list: std::mem::Discriminant<CurrentView>,
    epoch: u64,
    title_count: usize,
}

impl MatchCacheKey {
    fn fits(&self, list: &CurrentView, epoch: u64, title_count: usize) -> bool {
        self.list == std::mem::discriminant(list)
            && self.epoch == epoch
            && self.title_count == title_count
    }
}

impl MatchCache {
    /// The cell the view and its cached rows share for the current highlight.
    /// The view writes it on every refresh; each row's style reads it when
    /// drawn, so a highlight move changes no row's cache key.
    pub(crate) fn highlight_cell(&self) -> Rc<Cell<Option<usize>>> {
        Rc::clone(&self.highlight)
    }

    /// Refreshes and returns the indices matching `query` over `titles`,
    /// filtering only when the list revision or `query` changed. A query that
    /// starts with the cached one narrows the cached matches instead of
    /// rescanning every title, so typing on stays cheap.
    pub(crate) fn matches(
        &mut self,
        list: &CurrentView,
        titles: &[String],
        epoch: u64,
        query: &str,
    ) -> &[usize] {
        let same_revision = self
            .key
            .as_ref()
            .is_some_and(|key| key.fits(list, epoch, titles.len()));
        if !same_revision {
            self.lowercase_titles.clear();
            self.lowercase_titles_current = false;
            self.refilter(titles, query, None);
            self.cache_labels(titles);
            self.query.clear();
            self.query.push_str(query);
            self.key = Some(MatchCacheKey {
                list: std::mem::discriminant(list),
                epoch,
                title_count: titles.len(),
            });
        } else if query != self.query {
            let previous = std::mem::take(&mut self.matches);
            let candidates = query.starts_with(self.query.as_str()).then_some(previous);
            self.refilter(titles, query, candidates);
            self.cache_labels(titles);
            self.query.clear();
            self.query.push_str(query);
        }
        &self.matches
    }

    /// Filters `titles` into `self.matches`, from `candidates` when a previous
    /// query's matches can be narrowed and from the whole list otherwise. A
    /// blank query matches every index without reading or lowercasing a title;
    /// any other query builds this revision's lowercased titles once and then
    /// reuses them.
    fn refilter(&mut self, titles: &[String], query: &str, candidates: Option<Vec<usize>>) {
        let candidates = candidates.unwrap_or_else(|| (0..titles.len()).collect());
        if query.split_whitespace().next().is_none() {
            self.matches = candidates;
            return;
        }
        if !self.lowercase_titles_current {
            self.lowercase_titles = lowercase_titles(titles);
            self.lowercase_titles_current = true;
        }
        self.matches = jump_file_matches_lower(&self.lowercase_titles, query, candidates);
    }

    /// Drops the lowercased titles, which only an open panel reads, so a large
    /// list's copy does not sit in memory after the panel closes. The cached
    /// matches and labels stay for a reopen with the same revision and query.
    pub(crate) fn release_titles(&mut self) {
        self.lowercase_titles.clear();
        self.lowercase_titles_current = false;
    }

    /// Rebuilds the numbered labels for `matches` after the match list
    /// changed, once per filter result rather than once per view refresh or
    /// highlight move.
    fn cache_labels(&mut self, titles: &[String]) {
        self.labels.clear();
        self.labels.extend(
            self.matches.iter().map(|&index| {
                Arc::from(jump_file_row_label(index, &titles[index]).into_boxed_str())
            }),
        );
    }

    /// The cached indices and their labels when they are current for the same
    /// list, epoch, title count, and query; `None` asks the caller to filter
    /// and format instead.
    pub(crate) fn current(
        &self,
        list: &CurrentView,
        title_count: usize,
        epoch: u64,
        query: &str,
    ) -> Option<(&[usize], &[Arc<str>])> {
        self.key
            .as_ref()
            .filter(|key| key.fits(list, epoch, title_count) && self.query == query)
            .map(|_| (self.matches.as_slice(), self.labels.as_slice()))
    }
}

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
