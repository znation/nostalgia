//! The browse fetch failure results: every `*LoadFailed` handler and the
//! offline-cache fallback they share.
//!
//! A level's failure handler either serves that level's cached rows through
//! the same store call its success handler uses, or records the report on the
//! list. The success handlers live in the parent [`super`] module.

use iced::Task;

use crate::settings::cache;
use crate::settings::cache::{BrowseCache, CACHED_LIBRARY_NOTE};
use crate::ui::browse::BrowseList;
use crate::ui::loading::report_names_auth_failure;
use crate::ui::{Message, WinampPlayer};

use super::{store_albums, store_artists, store_grouped, store_songs};

/// Record a fetch failure on one browse list, or serve the offline browse
/// cache instead. When `cache` holds non-empty rows for `level`, they are
/// stored through the same store call the level's success handler uses (the
/// `serve` closure, so cached rows render exactly like live ones) and the
/// note [`CACHED_LIBRARY_NOTE`] is appended for the view's footer; when the
/// cache holds nothing usable — no file, a corrupt one, or no rows — the
/// plain `report` is recorded and the buffer stays empty, unchanged from the
/// pre-cache behavior. Leave the UI task-free either way.
///
/// An auth-kind report is the one failure the panel can fix in place, so a
/// cached serve keeps that report on the list as well as the rows: the view
/// draws the report and its `Sign in again` button above the served rows (see
/// `views::browse::rows::scrollable_list`), so the cache never hides the only
/// recovery the panel offers. Every other report is dropped by the serve, as
/// it was before.
fn fail_serving_cache<T: serde::de::DeserializeOwned + Send + 'static>(
    cache: &BrowseCache,
    level: &str,
    list: &mut BrowseList<T>,
    report: String,
    serve: impl FnOnce(&mut BrowseList<T>, Vec<T>),
) -> Task<Message> {
    let auth_failure = report_names_auth_failure(&report);
    if let Some(rows) = cache.read_level(level).filter(|rows| !rows.is_empty()) {
        serve(list, rows);
        list.note = Some(CACHED_LIBRARY_NOTE.to_string());
        if auth_failure {
            list.error = Some(report);
        }
        return Task::none();
    }
    list.fail(report);
    Task::none()
}

/// The artists fetch failed: record the report so the browse panel can show
/// why the list is empty instead of misreading the failure as an empty
/// library — or, when the offline cache holds the artists rows, serve them
/// with [`CACHED_LIBRARY_NOTE`] appended (see [`fail_serving_cache`]).
pub(in crate::ui) fn artists_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_ARTISTS,
        &mut player.artists,
        report,
        store_artists,
    )
}

/// The albums fetch failed: record the report on the albums list, or serve
/// the cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn albums_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_ALBUMS,
        &mut player.albums,
        report,
        store_albums,
    )
}

/// The songs fetch failed: record the report on the songs list, or serve the
/// cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn songs_load_failed(player: &mut WinampPlayer, report: String) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_SONGS,
        &mut player.songs,
        report,
        store_songs,
    )
}

/// The flat whole-library songs fetch failed: record the report on the All
/// Songs list, or serve the cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn all_songs_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_ALL_SONGS,
        &mut player.all_songs,
        report,
        store_songs,
    )
}

/// The flat whole-library albums fetch failed: record the report on the All
/// Albums list, or serve the cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn all_albums_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_ALL_ALBUMS,
        &mut player.all_albums,
        report,
        store_albums,
    )
}

/// The recently added albums fetch failed: record the report on the Recently
/// Added list, or serve the cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn recently_added_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_RECENTLY_ADDED,
        &mut player.recently_added,
        report,
        store_albums,
    )
}

/// The years fetch failed: record the report on the years list.
pub(in crate::ui) fn years_load_failed(player: &mut WinampPlayer, report: String) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_YEARS,
        &mut player.years,
        report,
        store_grouped,
    )
}

/// The composers fetch failed: record the report on the composers list, or
/// serve the cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn composers_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_COMPOSERS,
        &mut player.composers,
        report,
        store_grouped,
    )
}

/// The recently played songs fetch failed: record the report on the Recently
/// Played list, or serve the cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn recently_played_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_RECENTLY_PLAYED,
        &mut player.recently_played,
        report,
        store_songs,
    )
}

/// The playlists fetch failed: record the report on the playlists list, or
/// serve the cached rows (see [`fail_serving_cache`]). The serve is the
/// plain `store` path: the cache holds the library's own playlists, and the
/// saved sentinel rows the success handler appends are not cached rows.
pub(in crate::ui) fn playlists_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_PLAYLISTS,
        &mut player.playlists,
        report,
        BrowseList::store,
    )
}

/// The genres fetch failed: record the report on the genres list, or serve
/// the cached rows (see [`fail_serving_cache`]).
pub(in crate::ui) fn genres_load_failed(
    player: &mut WinampPlayer,
    report: String,
) -> Task<Message> {
    fail_serving_cache(
        &player.browse_cache,
        cache::LEVEL_GENRES,
        &mut player.genres,
        report,
        store_grouped,
    )
}
