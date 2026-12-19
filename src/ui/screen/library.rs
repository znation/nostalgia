//! The browse level of the root screen: the library title band, the Back and Retry buttons, the
//! Open and Top/Sort/Reload/Save list rows, the flat-list buttons the Artists view offers, the
//! search row, the current browse list for the view [`WinampPlayer::current_view`] names, and the
//! compact library transport footer beneath it.

use crate::ui::player::CurrentView;
use crate::ui::{message::Message, player::WinampPlayer, views};
use iced::Element;
use iced::widget::Column;

/// Builds the browse column for the view [`WinampPlayer::current_view`] names,
/// above the `footer` strip the caller supplies (the footer
/// `player_panels` returns).
pub(super) fn view_library<'a>(
    player: &'a WinampPlayer,
    footer: Element<'a, Message>,
) -> Element<'a, Message> {
    // The queued row's `Next` marker is derived per frame from the pending
    // queue and the showing list, never stored: it moves, clears, or drops
    // with the queue itself.
    let queued = crate::ui::handlers::browse::context::queued_row(player);
    let main_content = match &player.current_view {
        CurrentView::Artists => views::view_artists(
            &player.artists.items,
            &player.artists.labels,
            player.artists.epoch,
            player.artists.selected(),
            Some(&player.browse_selection),
            player.artists.loading,
            player.artists.error.as_deref(),
            player.artists.note.as_deref(),
        ),
        CurrentView::Albums => views::view_albums(
            &player.albums.items,
            &player.albums.titles,
            &player.albums.labels,
            player.albums.epoch,
            player.albums.selected(),
            Some(&player.browse_selection),
            player.albums.loading,
            player.albums.error.as_deref(),
            player.albums.note.as_deref(),
        ),
        // A second short lock (like the label block above) hands the current
        // track's id and the noted-id snapshot to the Songs view so it can
        // mark the playing row and the noted rows. The id is owned inside
        // `song_list`'s builder and the snapshot is owned by the built rows —
        // the guard dies at the end of this arm, so the view tree carries the
        // note data it needs instead of borrowing the map — and no per-frame
        // `Option<String>` clone is needed.
        CurrentView::Songs => {
            let state = player.state.blocking_lock();
            let noted = crate::ui::handlers::file_info::noted_song_ids(&state.notes);
            views::view_songs(
                views::SongListData {
                    songs: &player.songs.items,
                    titles: &player.songs.titles,
                    labels: &player.songs.labels,
                    epoch: player.songs.epoch,
                    selected: player.songs.selected(),
                    selection: Some(&player.browse_selection),
                    loading: player.songs.loading,
                    error: player.songs.error.as_deref(),
                    current_track: state.current_track.as_deref(),
                    noted,
                    note_revision: player.note_revision,
                    note: player.songs.note.as_deref(),
                    queued,
                    // The song arms are the only views a drag reorder exists
                    // on, so the flag is the drag state itself here.
                    row_drag_active: player.row_drag.is_some(),
                },
                player.search_active,
            )
        }
        // The flat whole-library view marks its playing row and its noted rows
        // from the same second lock the Songs arm takes.
        CurrentView::AllSongs => {
            let state = player.state.blocking_lock();
            let noted = crate::ui::handlers::file_info::noted_song_ids(&state.notes);
            views::view_all_songs(views::SongListData {
                songs: &player.all_songs.items,
                titles: &player.all_songs.titles,
                labels: &player.all_songs.labels,
                epoch: player.all_songs.epoch,
                selected: player.all_songs.selected(),
                selection: Some(&player.browse_selection),
                loading: player.all_songs.loading,
                error: player.all_songs.error.as_deref(),
                current_track: state.current_track.as_deref(),
                noted,
                note_revision: player.note_revision,
                note: player.all_songs.note.as_deref(),
                queued,
                row_drag_active: player.row_drag.is_some(),
            })
        }
        // The flat album list renders like the per-artist Albums view: album
        // rows with no current-track marker, drawing the cached title and
        // running time the load stored.
        CurrentView::AllAlbums => views::view_all_albums(
            &player.all_albums.items,
            &player.all_albums.titles,
            &player.all_albums.labels,
            player.all_albums.epoch,
            player.all_albums.selected(),
            Some(&player.browse_selection),
            player.all_albums.loading,
            player.all_albums.error.as_deref(),
            player.all_albums.note.as_deref(),
        ),
        CurrentView::RecentlyAdded => views::view_recently_added(
            &player.recently_added.items,
            &player.recently_added.titles,
            &player.recently_added.labels,
            player.recently_added.epoch,
            player.recently_added.selected(),
            Some(&player.browse_selection),
            player.recently_added.loading,
            player.recently_added.error.as_deref(),
            player.recently_added.note.as_deref(),
        ),
        // Like All Songs, the flat recently played list marks its playing row
        // and its noted rows.
        CurrentView::RecentlyPlayed => {
            let state = player.state.blocking_lock();
            let noted = crate::ui::handlers::file_info::noted_song_ids(&state.notes);
            views::view_recently_played(views::SongListData {
                songs: &player.recently_played.items,
                titles: &player.recently_played.titles,
                labels: &player.recently_played.labels,
                epoch: player.recently_played.epoch,
                selected: player.recently_played.selected(),
                selection: Some(&player.browse_selection),
                loading: player.recently_played.loading,
                error: player.recently_played.error.as_deref(),
                current_track: state.current_track.as_deref(),
                noted,
                note_revision: player.note_revision,
                note: player.recently_played.note.as_deref(),
                queued,
                row_drag_active: player.row_drag.is_some(),
            })
        }
        CurrentView::Genres => views::view_genres(
            &player.genres.items,
            &player.genres.labels,
            player.genres.epoch,
            player.genres.selected(),
            Some(&player.browse_selection),
            player.genres.loading,
            player.genres.error.as_deref(),
            player.genres.note.as_deref(),
        ),
        CurrentView::Years => views::view_years(
            &player.years.items,
            &player.years.labels,
            player.years.epoch,
            player.years.selected(),
            Some(&player.browse_selection),
            player.years.loading,
            player.years.error.as_deref(),
            player.years.note.as_deref(),
        ),
        CurrentView::Composers => views::view_composers(
            &player.composers.items,
            &player.composers.labels,
            player.composers.epoch,
            player.composers.selected(),
            Some(&player.browse_selection),
            player.composers.loading,
            player.composers.error.as_deref(),
            player.composers.note.as_deref(),
        ),
        CurrentView::Playlists => views::view_playlists(
            &player.playlists.items,
            player.playlists.epoch,
            player.playlists.selected(),
            Some(&player.browse_selection),
            player.playlists.loading,
            player.playlists.error.as_deref(),
            player.playlists.note.as_deref(),
            // A saved-list row drag-reorders, so the Playlists arm tracks the
            // drag state like the song-list arms do.
            player.row_drag.is_some(),
        ),
    };

    let mut library = Column::new().push(views::view_title_band("NOSTALGIA LIBRARY"));
    // The Back button sits above the list it navigates and exists only where
    // the hierarchy has a level above to return to (see `views::can_go_back`).
    if views::can_go_back(&player.current_view) {
        library = library.push(views::view_back_button());
    }
    // The showing list's own failure offers Retry on Artists and the eight
    // flat root lists, whose fetches are issued directly; an album's or song
    // list's failure recovers by pressing Back and reopening its parent row,
    // so those levels draw no Retry.
    if views::can_retry_list(&player.current_view, showing_list_error(player)) {
        library = library.push(views::view_retry_button());
    }
    // The Top, Sort, Reload, and Save list buttons share one row, so the
    // current list can always be returned to its first row, reordered in
    // place, replaced with a freshly fetched artists list, or named. Open
    // sits above them, on every browse level, and opens the row a first
    // click selected; with nothing selected it does nothing.
    library = library.push(views::view_open_button());
    library = library.push(views::view_browse_nav_buttons());
    // The All Songs, All Albums, Playlists, Genres, Years, Composers, Recently
    // Added, and Recently Played buttons open the library's other browse
    // lists; they live on the Artists view, beside Back/Retry, so each list is
    // one press from the top of the hierarchy. They share one row (see
    // `view_flat_list_buttons`) so the first launch's three artist rows,
    // footer, and compact transport strip stay inside the fixed window while
    // the equalizer is open.
    if matches!(player.current_view, CurrentView::Artists) {
        library = library.push(views::view_flat_list_buttons());
    }
    // The search box and its Clear button sit on every browse screen, so a
    // query can be typed from (and cleared at) any level of the hierarchy.
    library = library.push(views::view_search_row(&player.search_query));
    library.push(main_content).push(footer).into()
}

/// The failure report of the browse list [`WinampPlayer::current_view`]
/// shows, or `None` while that list has not failed. Retry reads the showing
/// level's own error, not the artists error, so a failed flat list offers the
/// button even while another list is healthy (and vice versa).
fn showing_list_error(player: &WinampPlayer) -> Option<&str> {
    match &player.current_view {
        CurrentView::Artists => player.artists.error.as_deref(),
        CurrentView::Albums => player.albums.error.as_deref(),
        CurrentView::Songs => player.songs.error.as_deref(),
        CurrentView::AllSongs => player.all_songs.error.as_deref(),
        CurrentView::AllAlbums => player.all_albums.error.as_deref(),
        CurrentView::RecentlyAdded => player.recently_added.error.as_deref(),
        CurrentView::RecentlyPlayed => player.recently_played.error.as_deref(),
        CurrentView::Playlists => player.playlists.error.as_deref(),
        CurrentView::Genres => player.genres.error.as_deref(),
        CurrentView::Years => player.years.error.as_deref(),
        CurrentView::Composers => player.composers.error.as_deref(),
    }
}
