//! The Jump to File title filter: its lowercased-title cache and the cached
//! match list the panel, the highlight moves, and the submit handler share.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use crate::ui::CurrentView;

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
/// [`MatchListKey`](super::MatchListKey) covers for the built rows. A query that extends the cached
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
    /// widgets (which would rebuild one [`LazyRow`](super::LazyRow) wrapper per match).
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
        self.labels.extend(self.matches.iter().map(|&index| {
            Arc::from(super::jump_file_row_label(index, &titles[index]).into_boxed_str())
        }));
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
