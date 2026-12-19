//! The iced application shell: the `WinampPlayer` app model, its `Message`
//! event vocabulary, and the `update`/`view` loop `init_ui` hands to iced.
//! The model lives in `player`, the events in `message`, and the root screen
//! assembly in `screen`; widget construction lives in the `views` submodule
//! (browse lists, the title bar, Now Playing bar, seek strip, transport
//! controls, and equalizer panel), the Previous/Next stepping arithmetic in
//! `transport`, the library-fetch and error-reporting adapter in `loading`,
//! the per-level browse state machine in `browse`, the classic key bindings in
//! `shortcuts`, and the iced subscription set — keyboard and mixer listeners
//! plus the marquee, position-poll, and spectrum-poll timers — in
//! `subscriptions`; `update` is a dispatch table over the
//! per-concern message handlers in `handlers`, and this module wires those to
//! the shared `AppState` and the `AppleMusicService` seam. Its unit tests live
//! in the `tests` submodule.

use iced::Task;
use std::sync::Arc;
use tokio::sync::Mutex;

mod bevel;
mod browse;
mod composers;
mod genres;
mod handlers;
#[cfg(test)]
pub(crate) mod layout_capture;
mod loading;
mod message;
mod naming;
mod player;
mod screen;
mod shortcuts;
mod song_groups;
mod style;
mod subscriptions;
mod theme;
mod transport;
mod views;
mod years;

pub(crate) use message::Message;
pub(crate) use message::{DeviceQueryCause, OptionsChoice, OptionsRow, ReplayLookup};
pub(crate) use message::{SortField, SortOrder};
#[cfg(test)]
pub(in crate::ui) use player::persist_run_count;
pub(in crate::ui) use player::{
    CurrentView, PlayNext, SAVED_PLAYLIST_ROW_ID, SongsOrigin, WinampPlayer,
};
#[cfg(test)]
pub(in crate::ui) use screen::view;

use subscriptions::{SubscriptionFlags, subscriptions};

use crate::settings::Settings;
use crate::settings::cache::BrowseCache;
use crate::settings::file_store::FileStore;
use crate::settings::writer::BackgroundWriter;
use crate::{apple_music::AppleMusicService, state::AppState};

/// Runs the UI, blocking until the window is closed.
///
/// `service` is the [`AppleMusicService`] `main` built and ran the startup sign-in on; the UI
/// stores a clone, so the session that sign-in stores is the session the UI later reads. `store`
/// and `saved` are the settings file's store and the snapshot `main` already restored into `state`;
/// the player keeps both so `update` can save every later change, with the blocking write on the
/// `BackgroundWriter` worker rather than the update thread, and `adopt_saved_settings` also
/// restores the player-owned elapsed/remaining readout mode from the snapshot. The iced window's
/// title follows the current track and its paused/stopped state: `WinampPlayer::window_title` names
/// it, falling back to `nostalgia` when none is known. `main` must call this from a plain
/// (non-async) context: iced drives its event loop synchronously on the calling thread, and
/// `update`/`view` use `blocking_lock` on the shared state, which panics inside a runtime.
///
/// # Errors
///
/// Returns the error iced reports when the application fails to start, such
/// as a window that cannot be created.
pub fn init_ui(
    state: Arc<Mutex<AppState>>,
    service: AppleMusicService,
    store: FileStore,
    saved: Settings,
) -> iced::Result {
    // The daemon opens no window itself, so the main window's settings move
    // here into boot. `exit_on_close_request` stays off: the daemon would keep
    // running after the main window closed, so `close_requests` forwards the
    // window manager's request to the update loop, which exits the process.
    // Install the launch palette before the first view's `winamp_theme()`
    // call reads it. A saved pack that cannot be read leaves the base palette
    // installed and prints its one report here, at launch.
    let (colors, skin_report) = theme::boot_colors(saved.skin());
    let _ = theme::install_colors(colors);
    if let Some(report) = skin_report {
        eprintln!("{report}");
    }
    let main_window = iced::window::Settings {
        size: handlers::window::MAIN_WINDOW_SIZE,
        decorations: false,
        resizable: false,
        position: handlers::window::launch_position(saved.window_position()),
        exit_on_close_request: false,
        ..Default::default()
    };
    iced::daemon(
        move || {
            let (mut player, task) = boot(state.clone(), service.clone(), main_window.clone());
            player.settings_store = Some(Box::new(BackgroundWriter::new(store.clone())));
            // The offline browse cache sits beside the same settings file the
            // writer resolved, so it follows `NOSTALGIA_SETTINGS_PATH` too;
            // with no path it stays disabled and nothing is cached.
            player.browse_cache = BrowseCache::beside_settings(store.cache_path().as_deref());
            player.adopt_saved_settings(saved.clone());
            let restore = handlers::browse::lists::restore_view(&mut player, saved.library_view());
            let playlist = handlers::window::restore_playlist_window(&mut player);
            // The saved open state reopens the visualization window before the
            // first update, so the restored id is in place before the first
            // settings snapshot is written.
            let visualization_restore = handlers::window::restore_visualization_window(
                &mut player,
                saved.visualization_window_visible(),
            );
            (
                player,
                Task::batch([task, restore, playlist, visualization_restore]),
            )
        },
        update,
        view_for_window,
    )
    .title(handlers::window::window_title)
    .theme(|_: &WinampPlayer, _window: iced::window::Id| theme::winamp_theme())
    // The vendored pixel faces the chrome's text will render in: the bytes
    // load at startup, so `Font::with_name` addresses them app-wide. The
    // letterform face is also the app-wide default, so the remaining
    // unlabeled panel text and any future text resolve in the pixel face
    // instead of the system sans; every control converted by parts 1–3 and
    // the shared `labeled_button` helper carries the face explicitly.
    .default_font(theme::ui_font())
    .font(std::borrow::Cow::Borrowed(
        include_bytes!("../../assets/fonts/Silkscreen-Regular.ttf").as_slice(),
    ))
    .font(std::borrow::Cow::Borrowed(
        include_bytes!("../../assets/fonts/Tiny5.ttf").as_slice(),
    ))
    .subscription(|player| {
        iced::Subscription::batch(subscriptions(
            SubscriptionFlags {
                marquee_needed: player.needs_lcd_tick(),
                position_needed: player.needs_position_poll(),
                spectrum_needed: player.needs_spectrum_poll(),
                mixer_readout_showing: player.mixer_drag.is_some(),
                jump_file_open: player.jump_file_visible,
                options_open: player.options_visible,
                sort_menu_open: player.sort_menu_open,
                browse_context_open: player.browse_context_open,
                add_to_list_open: player.add_to_list_open,
                bookmarks_open: player.bookmarks_open,
                transient_panel_open: player.transient_panel_open(),
                title_drag_active: player.title_drag.is_some(),
                row_drag_active: player.row_drag.is_some(),
                visualization_fullscreen: player.visualization_fullscreen,
            },
            &player.keymap,
            player.remote_commands.as_ref(),
        ))
    })
    .run()
}

/// The daemon view: each window id draws its own tree. A named function, not a
/// closure, so iced's `for<'a>` view bound holds for every borrow of the
/// player.
fn view_for_window(player: &WinampPlayer, window: iced::window::Id) -> iced::Element<'_, Message> {
    screen::view_for(player, window)
}

fn boot(
    state: Arc<Mutex<AppState>>,
    service: AppleMusicService,
    main_window: iced::window::Settings,
) -> (WinampPlayer, Task<Message>) {
    // The daemon opens no window, so boot opens the main one. Its id arrives
    // with the open task, together with the fetch and sign-in work: the
    // artists fetch does not wait on the id, and the sign-in wait does not
    // block the first fetch.
    let (_, open_main_window) = iced::window::open(main_window);
    let sign_in_service = service.clone();
    let mut player = WinampPlayer::new(state, service);
    // The remote-control listener is opt-out only when no socket path
    // resolves or another player owns the socket; `start_listener` reports
    // either case on stderr and returns `None`.
    player.remote_commands =
        crate::ipc::start_listener().map(|receiver| Arc::new(std::sync::Mutex::new(receiver)));
    (
        player,
        Task::batch([
            Task::done(Message::LoadArtists),
            // The last-played track the restored snapshot left in `current_track`
            // is named, not just shown: resolving it records its title, artist,
            // and rest into `known_tracks` so the bar and the window title name
            // it instead of the raw id. The offline sample library answers
            // immediately; an Apple Music id stays id-named until sign-in.
            Task::done(Message::ResolveCurrentTrack),
            // The signed-out Recently Played list the restored snapshot
            // carries in `recently_played=` is named back the same way: the
            // saved ids resolve into songs and record into the played list,
            // so the view reopens with them instead of the sample stand-in.
            // Runs after the init closure's `adopt_saved_settings` seeded the
            // player, exactly like the last-played resolve, and is a no-op
            // with a stored session, which fetches the service's own list.
            Task::done(Message::ResolveRecentlyPlayed),
            // The startup sign-in runs on a background thread, so the fetch
            // above can land before the session exists and answer from the
            // sample library. Refetch when a session arrives, replacing
            // the sample artists and any flat list with the signed-in library.
            Task::perform(
                async move { sign_in_service.wait_for_session().await },
                |()| Message::SessionReady,
            ),
            open_main_window.map(|id| Message::WindowIdResolved(Some(id))),
        ]),
    )
}

/// Routes each [`Message`] to the handler that owns its behavior: the
/// transport buttons and keys, the play request and its completion, the
/// elapsed/remaining toggle, and the marquee tick in `handlers::playback`; the
/// track stepping and the edge and ten-song jumps in
/// `handlers::playback::stepping`; the seek drag and release and the backend
/// polls in `handlers::playback::preview`; the volume, balance, seek nudges, the
/// equalizer, and the equalizer panel's show/hide toggle in `handlers::mixer`;
/// the Save preset naming panel in `handlers::save_preset`;
/// the browse row presses in `handlers::browse::selection`, the Artist-view
/// lists and Back in `handlers::browse::lists`, the row-order edits in
/// `handlers::browse::ordering`, the library search with its Clear button in
/// `handlers::browse::search`, the list's scroll operations in
/// `handlers::browse::scroll`, and the initial load and fetch results in
/// `handlers::browse::fetch`; and the custom title bar's window
/// actions in `handlers::window`. The table carries no behavior of its own,
/// so a change to one concern stays in that concern's module.
fn update(player: &mut WinampPlayer, message: Message) -> Task<Message> {
    // The backend polls, the marquee's own ticks, and the seek bar's drag moves
    // change no persisted value, so the save point skips them: it would
    // otherwise rebuild the settings snapshot and compare the saved lists and
    // notes several times a second while a preview plays, and once per pointer
    // move while the bar is scrubbed. A marquee tick during a fade is not
    // neutral — its final tick stops the transport — so it keeps the save
    // point, and so does a seek release, which stores the position the next
    // save records as the resume line. A "still playing" finished reply is
    // queried on every position tick and returns without touching any state, so
    // it skips the save point too; a finished reply can remove the ended
    // song's resume line and step the transport, so it keeps it.
    let skips_settings_persist = match &message {
        Message::SpectrumTick | Message::PositionTick | Message::Spectrum { .. } => true,
        Message::MarqueeTick => player.fade_out_ticks == 0,
        Message::SeekPreviewChanged(_) => true,
        Message::PlaybackFinished {
            finished: false, ..
        } => true,
        // The remote `now-playing` query reads state and answers a waiting
        // client; it publishes no change, so the save point skips it.
        Message::RemoteNowPlaying(_) => true,
        _ => false,
    };
    let task = match message {
        Message::PlayPause => handlers::playback::play_pause(player),
        Message::Play => handlers::playback::play(player),
        Message::Pause => handlers::playback::pause(player),
        Message::Stop => handlers::playback::stop(player),
        Message::FadeOutAndStop => handlers::playback::fade::fade_out_and_stop(player),
        Message::ToggleStopAfterCurrent => handlers::playback::toggle_stop_after_current(player),
        Message::ToggleRepeat => handlers::playback::toggle_repeat(player),
        Message::ToggleShuffle => handlers::playback::toggle_shuffle(player),
        Message::ToggleManualAdvance => handlers::playback::toggle_manual_advance(player),
        Message::MixerReleased => handlers::mixer::mixer_released(player),
        Message::VolumeChange(volume) => handlers::mixer::volume_change(player, volume),
        Message::SetVolume(volume) => handlers::mixer::set_volume(player, volume),
        Message::BalanceChange(balance) => handlers::mixer::balance_change(player, balance),
        Message::VolumeUp => handlers::mixer::volume_up(player),
        Message::VolumeDown => handlers::mixer::volume_down(player),
        Message::BalanceLeft => handlers::mixer::balance_left(player),
        Message::BalanceRight => handlers::mixer::balance_right(player),
        Message::VolumeWheel(direction) => handlers::mixer::volume_wheel(player, direction),
        Message::BalanceWheel(direction) => handlers::mixer::balance_wheel(player, direction),
        Message::EqPreampWheel(direction) => handlers::mixer::eq_preamp_wheel(player, direction),
        Message::EqBandWheel(band, direction) => {
            handlers::mixer::eq_band_wheel(player, band, direction)
        }
        Message::SeekBackward => handlers::mixer::seek_backward(player),
        Message::SeekForward => handlers::mixer::seek_forward(player),
        Message::SeekToPercent(percent) => {
            handlers::playback::preview::seek_to_percent(player, percent)
        }
        Message::ToggleEqualizerPanel => handlers::window::toggle_equalizer_panel(player),
        Message::ToggleLibraryPanel => handlers::window::toggle_library_panel(player),
        Message::TogglePlaylistWindow => handlers::window::toggle_playlist_window(player),
        Message::ToggleVisualizationWindow => handlers::window::toggle_visualization_window(player),
        Message::ToggleEqualizer => handlers::mixer::toggle_equalizer(player),
        Message::ToggleEqAuto => handlers::mixer::toggle_eq_auto(player),
        Message::EqPreampChange(gain) => handlers::mixer::eq_preamp_change(player, gain),
        Message::EqBandChange(band, gain) => handlers::mixer::eq_band_change(player, band, gain),
        Message::EqPreampRemote(gain) => handlers::mixer::eq_preamp_remote(player, gain),
        Message::EqBandRemote(band, gain) => handlers::mixer::eq_band_remote(player, band, gain),
        Message::EqBandsSetAll(gain) => handlers::mixer::eq_bands_set_all(player, gain),
        Message::EqPresetSelected(preset) => handlers::mixer::eq_preset_selected(player, preset),
        Message::ApplyNamedEqPreset(name) => handlers::mixer::apply_named_preset(player, &name),
        Message::NextTrack => {
            handlers::playback::stepping::step_track(player, transport::Direction::Forward)
        }
        Message::PreviousTrack => {
            handlers::playback::stepping::step_track(player, transport::Direction::Backward)
        }
        Message::NextAlbum => {
            handlers::playback::stepping::step_album(player, transport::Direction::Forward)
        }
        Message::PreviousAlbum => {
            handlers::playback::stepping::step_album(player, transport::Direction::Backward)
        }
        Message::NextButton => handlers::playback::stepping::next_button(player),
        Message::PreviousButton => handlers::playback::stepping::previous_button(player),
        Message::StopButton => handlers::playback::fade::stop_button(player),
        Message::ModifiersHeld { control, shift } => {
            player.control_held = control;
            player.shift_held = shift;
            Task::none()
        }
        Message::FirstTrack => {
            handlers::playback::stepping::jump_to_edge_track(player, transport::Edge::First)
        }
        Message::LastTrack => {
            handlers::playback::stepping::jump_to_edge_track(player, transport::Edge::Last)
        }
        Message::JumpTracksBack => {
            handlers::playback::stepping::jump_ten_tracks(player, transport::Direction::Backward)
        }
        Message::JumpTracksForward => {
            handlers::playback::stepping::jump_ten_tracks(player, transport::Direction::Forward)
        }
        Message::MarqueeTick => handlers::playback::marquee_tick(player),
        // The position poll asks the backend in tasks, as the service's
        // backend queries bound their own wait; `update` stays non-blocking.
        // Each reply carries the epoch it was issued under, so a transition that
        // lands first invalidates it. While a transport transition is still
        // reaching the backend, no query is issued: the backend would still
        // report the previous preview, and the epoch no longer identifies it.
        Message::PositionTick => handlers::playback::preview::position_tick(player),
        Message::PlaybackPosition { epoch, position } => {
            handlers::playback::preview::playback_position(player, epoch, position)
        }
        Message::PlaybackFormat { epoch, format } => {
            handlers::playback::preview::playback_format(player, epoch, format)
        }
        Message::PlaybackDuration { epoch, duration } => {
            handlers::playback::preview::playback_duration(player, epoch, duration)
        }
        Message::PlaybackFinished { epoch, finished } => {
            handlers::playback::preview::playback_finished(player, epoch, finished)
        }
        Message::SpectrumTick => handlers::playback::preview::spectrum_tick(player),
        Message::Spectrum { epoch, spectrum } => {
            handlers::playback::preview::spectrum(player, epoch, spectrum)
        }
        Message::SeekPreviewChanged(value) => {
            handlers::playback::preview::seek_preview_changed(player, value)
        }
        Message::SeekPreviewReleased => handlers::playback::preview::seek_preview_released(player),
        Message::RemoteSeek(seconds) => handlers::playback::preview::remote_seek(player, seconds),
        Message::RemoteFadeOut(seconds) => {
            handlers::playback::fade::remote_fade_out(player, seconds)
        }
        Message::RemoteNowPlaying(reply) => {
            handlers::now_playing::remote_now_playing(player, reply)
        }
        Message::TitleDragPressed => handlers::playback::title_drag::title_drag_pressed(player),
        Message::TitleDragMoved(x) => handlers::playback::title_drag::title_drag_moved(player, x),
        Message::TitleDragReleased => handlers::playback::title_drag::title_drag_released(player),
        Message::ToggleTimeDisplay => handlers::playback::toggle_time_display(player),
        Message::ToggleVisualizer => handlers::playback::toggle_visualizer(player),
        Message::CycleVisualizerMode => handlers::playback::cycle_visualizer(player),
        Message::SetVisualizerMode(mode) => handlers::playback::set_visualizer_mode(player, mode),
        Message::PlayUrlRemote(url) => handlers::play_url::play_url_remote(player, url),
        Message::SearchRemote(query) => handlers::browse::search::search_remote(player, query),
        Message::OpenSavedList(name) => handlers::save_list::open_saved_list(player, &name),
        Message::PlaySavedList(name) => handlers::save_list::play_saved_list(player, &name),
        Message::CatalogSearchRemote(query) => {
            handlers::browse::search::catalog_search_remote(player, query)
        }
        Message::ToggleAutoscroll => handlers::playback::toggle_autoscroll(player),
        Message::TrackSelected { epoch, index } => {
            handlers::playback::track_selected(player, epoch, index)
        }
        Message::SelectRow { epoch, index } => {
            handlers::browse::selection::select_row(player, epoch, index)
        }
        Message::RowDragHovered { epoch, index } => {
            handlers::browse::row_drag::row_drag_hovered(player, epoch, index)
        }
        Message::RowDragDrop => handlers::browse::row_drag::row_drag_drop(player),
        Message::RowDragCancel => handlers::browse::row_drag::row_drag_cancel(player),
        Message::BrowseRowContext { epoch, index } => {
            handlers::browse::context::browse_row_context(player, epoch, index)
        }
        Message::BrowseContextAction(action) => {
            handlers::browse::context::browse_context_action(player, action)
        }
        Message::PlayNextSelected => handlers::browse::context::play_next_selected(player),
        Message::CloseBrowseContext => handlers::browse::context::close_browse_context(player),
        Message::OpenBrowseContext => handlers::browse::context::open_browse_context(player),
        Message::BrowseContextSelectionUp => handlers::window::browse_context_selection_up(player),
        Message::BrowseContextSelectionDown => {
            handlers::window::browse_context_selection_down(player)
        }
        Message::BrowseContextSelectionActivate => {
            handlers::window::browse_context_selection_activate(player)
        }
        Message::ArtistSelected { epoch, index } => {
            handlers::browse::selection::artist_selected(player, epoch, index)
        }
        Message::AlbumSelected { epoch, index } => {
            handlers::browse::selection::album_selected(player, epoch, index)
        }
        Message::FileInfoArtist { epoch, index } => {
            handlers::file_info::file_info_artist(player, epoch, index)
        }
        Message::FileInfoAlbum { epoch, index } => {
            handlers::file_info::file_info_album(player, epoch, index)
        }
        Message::PlayAlbumSelected => handlers::browse::selection::play_selected_album(player),
        Message::PlayArtistSelected => handlers::browse::selection::play_selected_artist(player),
        Message::PlayGroupSelected => handlers::browse::selection::play_selected_group(player),
        Message::AddGroupToListSelected => handlers::save_list::open_add_group_to_list(player),
        Message::AddAlbumToListSelected => {
            handlers::browse::selection::add_selected_album_to_list(player)
        }
        Message::AddArtistToListSelected => {
            handlers::browse::selection::add_selected_artist_to_list(player)
        }
        Message::PlaylistSelected { epoch, index } => {
            handlers::browse::selection::playlist_selected(player, epoch, index)
        }
        Message::PlaySelectedPlaylist => {
            handlers::browse::selection::play_selected_playlist(player)
        }
        // (the saved-list sentinel rows route inside `playlist_selected` and
        // `play_selected_playlist`)
        Message::OpenSelected => handlers::browse::selection::open_selected(player),
        Message::Back => handlers::browse::lists::back(player),
        Message::ScrollBrowseToTop => handlers::browse::scroll::scroll_browse_to_top(),
        Message::ScrollBrowseToBottom => handlers::browse::scroll::scroll_browse_to_bottom(),
        Message::ScrollBrowsePageUp => handlers::browse::scroll::scroll_browse_page_up(),
        Message::ScrollBrowsePageDown => handlers::browse::scroll::scroll_browse_page_down(),
        Message::SortBrowse => handlers::browse::ordering::sort_browse(player),
        Message::ToggleSortMenu => handlers::browse::ordering::toggle_sort_menu(player),
        Message::SortFieldSelected(field, order) => {
            handlers::browse::ordering::sort_field_selected(player, field, order)
        }
        Message::SortFieldRemote(field, order) => {
            handlers::browse::ordering::sort_field_browse(player, field, order)
        }
        Message::SortMenuSelectionUp => handlers::window::sort_menu_selection_up(player),
        Message::SortMenuSelectionDown => handlers::window::sort_menu_selection_down(player),
        Message::SortMenuSelectionActivate => {
            handlers::window::sort_menu_selection_activate(player)
        }
        Message::ReverseBrowse => handlers::browse::ordering::reverse_browse(player),
        Message::RemoveAllBrowse => handlers::browse::ordering::remove_all(player),
        Message::CropBrowse => handlers::browse::ordering::crop_to_selected(player),
        Message::RemoveDuplicatesBrowse => handlers::browse::ordering::remove_duplicates(player),
        Message::RandomizeBrowse => handlers::browse::ordering::randomize_browse(player),
        Message::RemoveSelectedBrowse => handlers::browse::ordering::remove_selected(player),
        Message::MoveSelectedRowUp => handlers::browse::ordering::move_selected_row(player, false),
        Message::MoveSelectedRowDown => handlers::browse::ordering::move_selected_row(player, true),
        Message::MoveSelectedRowToTop => {
            handlers::browse::ordering::move_selected_row_to_edge(player, browse::RowEdge::Top)
        }
        Message::MoveSelectedRowToBottom => {
            handlers::browse::ordering::move_selected_row_to_edge(player, browse::RowEdge::Bottom)
        }
        Message::MoveBrowseSelectionUp => {
            handlers::browse::selection::move_browse_selection(player, false)
        }
        Message::MoveBrowseSelectionDown => {
            handlers::browse::selection::move_browse_selection(player, true)
        }
        Message::SelectRowRemote(row) => {
            handlers::browse::selection::select_row_remote(player, row)
        }
        Message::ReloadLibrary => handlers::browse::lists::reload_library(player),
        Message::ClearCache => handlers::browse::clear_cache::clear_cache(player),
        Message::ShowAllSongs => handlers::browse::lists::show_all_songs(player),
        Message::ShowAllAlbums => handlers::browse::lists::show_all_albums(player),
        Message::ShowRecentlyAdded => handlers::browse::lists::show_recently_added(player),
        Message::ShowRecentlyPlayed => handlers::browse::lists::show_recently_played(player),
        Message::ShowPlaylists => handlers::browse::lists::show_playlists(player),
        Message::ShowGenres => handlers::browse::lists::show_genres(player),
        Message::GenreSelected { epoch, index } => {
            handlers::browse::selection::genre_selected(player, epoch, index)
        }
        Message::GenresLoaded(genres) => handlers::browse::fetch::genres_loaded(player, genres),
        Message::GenresLoadFailed(report) => {
            handlers::browse::fetch::genres_load_failed(player, report)
        }
        Message::ShowYears => handlers::browse::lists::show_years(player),
        Message::YearSelected { epoch, index } => {
            handlers::browse::selection::year_selected(player, epoch, index)
        }
        Message::YearsLoaded(years) => handlers::browse::fetch::years_loaded(player, years),
        Message::YearsLoadFailed(report) => {
            handlers::browse::fetch::years_load_failed(player, report)
        }
        Message::ShowComposers => handlers::browse::lists::show_composers(player),
        Message::ComposerSelected { epoch, index } => {
            handlers::browse::selection::composer_selected(player, epoch, index)
        }
        Message::ComposersLoaded(composers) => {
            handlers::browse::fetch::composers_loaded(player, composers)
        }
        Message::ComposersLoadFailed(report) => {
            handlers::browse::fetch::composers_load_failed(player, report)
        }
        Message::SearchChanged(text) => handlers::browse::search::search_changed(player, text),
        Message::SearchSubmitted => handlers::browse::search::search_submitted(player),
        Message::CatalogSearchSubmitted => {
            handlers::browse::search::catalog_search_submitted(player)
        }
        Message::FocusSearch => handlers::browse::search::focus_search(),
        Message::ClearSearch => handlers::browse::search::clear_search(player),
        Message::LoadArtists => handlers::browse::fetch::load_artists(player),
        Message::RetryBrowseList => handlers::browse::lists::retry_showing_list(player),
        Message::SessionReady => handlers::browse::lists::session_ready(player),
        Message::SignInAgain => handlers::browse::sign_in::sign_in_again(player),
        Message::SignInAgainFinished(result) => {
            handlers::browse::sign_in::sign_in_again_finished(player, result)
        }
        Message::SignOut => handlers::preferences::sign_out(player),
        Message::SignOutRemote => handlers::preferences::sign_out_remote(player),
        Message::ResolveCurrentTrack => handlers::playback::resolve::resolve_current_track(player),
        Message::CurrentTrackResolved { id, song } => {
            handlers::playback::resolve::current_track_resolved(player, id, song)
        }
        Message::ResolveRecentlyPlayed => {
            handlers::playback::resolve::resolve_recently_played(player)
        }
        Message::RecentlyPlayedResolved { session, songs } => {
            handlers::playback::resolve::recently_played_resolved(player, session, songs)
        }
        Message::ArtistsLoaded(artists) => handlers::browse::fetch::artists_loaded(player, artists),
        Message::AlbumsLoaded(albums) => handlers::browse::fetch::albums_loaded(player, albums),
        Message::SongsLoaded(songs) => handlers::browse::fetch::songs_loaded(player, songs),
        Message::AlbumPlaybackLoaded(songs) | Message::ArtistPlaybackLoaded(songs) => {
            handlers::browse::fetch::songs_playback_loaded(player, songs)
        }
        Message::PlaylistPlaybackLoaded(songs) => {
            handlers::browse::fetch::playlist_playback_loaded(player, songs)
        }
        Message::AlbumSongsToAddLoaded(songs) | Message::ArtistSongsToAddLoaded(songs) => {
            handlers::browse::fetch::songs_to_add_loaded(player, songs)
        }
        Message::AlbumSongsToAddRemoteLoaded {
            name,
            session,
            songs,
        } => handlers::browse::fetch::album_songs_to_add_remote_loaded(
            player, &name, &session, songs,
        ),
        Message::ArtistSongsToAddRemoteLoaded {
            name,
            session,
            songs,
        } => handlers::browse::fetch::artist_songs_to_add_remote_loaded(
            player, &name, &session, songs,
        ),
        Message::RemoteSongsToAddFailed { report } => {
            handlers::browse::fetch::remote_songs_to_add_failed(report)
        }
        // A resolved saved song list is wrapped in `BrowseReply` and
        // re-checked like every fetch reply before its `update` call.
        Message::AllSongsLoaded(songs) => handlers::browse::fetch::all_songs_loaded(player, songs),
        Message::AllAlbumsLoaded(albums) => {
            handlers::browse::fetch::all_albums_loaded(player, albums)
        }
        Message::RecentlyAddedLoaded(albums) => {
            handlers::browse::fetch::recently_added_loaded(player, albums)
        }
        Message::RecentlyPlayedLoaded(songs) => {
            handlers::browse::fetch::recently_played_loaded(player, songs)
        }
        Message::PlaylistsLoaded(playlists) => {
            handlers::browse::fetch::playlists_loaded(player, playlists)
        }
        Message::ArtistsLoadFailed(report) => {
            handlers::browse::fetch::artists_load_failed(player, report)
        }
        Message::AlbumsLoadFailed(report) => {
            handlers::browse::fetch::albums_load_failed(player, report)
        }
        Message::SongsLoadFailed(report) => {
            handlers::browse::fetch::songs_load_failed(player, report)
        }
        Message::AllSongsLoadFailed(report) => {
            handlers::browse::fetch::all_songs_load_failed(player, report)
        }
        Message::AllAlbumsLoadFailed(report) => {
            handlers::browse::fetch::all_albums_load_failed(player, report)
        }
        Message::RecentlyAddedLoadFailed(report) => {
            handlers::browse::fetch::recently_added_load_failed(player, report)
        }
        Message::RecentlyPlayedLoadFailed(report) => {
            handlers::browse::fetch::recently_played_load_failed(player, report)
        }
        Message::PlaylistsLoadFailed(report) => {
            handlers::browse::fetch::playlists_load_failed(player, report)
        }
        Message::BrowseReply {
            issued,
            session,
            reply,
        } => handlers::browse::fetch::browse_reply(player, issued, session, reply),
        Message::TrackPlayed {
            generation,
            committed,
        } => handlers::playback::track_played(player, generation, committed),
        Message::ReplayResolved {
            track_id,
            generation,
            lookup,
        } => handlers::playback::resolve::replay_resolved(player, &track_id, generation, lookup),
        Message::WindowIdResolved(id) => handlers::window::window_id_resolved(player, id),
        Message::MainWindowPositionResolved { epoch, point } => {
            handlers::window::main_window_position_resolved(player, epoch, point)
        }
        Message::WindowOpened(id) => handlers::window::window_opened(player, id),
        Message::VisualizationWindowOpened(id) => {
            handlers::window::visualization_window_opened(player, id)
        }
        Message::WindowClosed(id) => handlers::window::window_closed(player, id),
        Message::WindowDragged => handlers::window::window_dragged(player),
        Message::PlaylistWindowDragged => handlers::window::playlist_window_dragged(player),
        Message::ClosePlaylistWindow => handlers::window::close_playlist_window(player),
        Message::TogglePlaylistWindowShade => {
            handlers::window::toggle_playlist_window_shade(player)
        }
        Message::SetPlaylistWindowShade(shaded) => {
            handlers::window::set_playlist_window_shade(player, shaded)
        }
        Message::PlaylistWindowResizeDragged => {
            handlers::window::playlist_window_resize_dragged(player)
        }
        Message::VisualizationWindowDragged => {
            handlers::window::visualization_window_dragged(player)
        }
        Message::VisualizationWindowResizeDragged => {
            handlers::window::visualization_window_resize_dragged(player)
        }
        Message::CloseVisualizationWindow => handlers::window::close_visualization_window(player),
        Message::ToggleVisualizationFullscreen => {
            handlers::window::toggle_visualization_fullscreen(player)
        }
        Message::SetVisualizationFullscreen(fullscreen) => {
            handlers::window::set_visualization_fullscreen(player, fullscreen)
        }
        Message::ExitVisualizationFullscreen => {
            handlers::window::exit_visualization_fullscreen(player)
        }
        Message::MinimizeWindow => handlers::window::minimize_window(player),
        Message::CloseWindow => handlers::window::close_window(player),
        Message::WindowCloseRequested(id) => handlers::window::window_close_requested(player, id),
        Message::ToggleWindowShade => handlers::window::toggle_window_shade(player),
        Message::SetWindowShade(shaded) => handlers::window::set_window_shade(player, shaded),
        Message::WindowShadeMeasured(size) => handlers::window::window_shade_measured(player, size),
        Message::WindowMoved(id, point) => handlers::window::window_moved(player, id, point),
        Message::WindowMoveChecked(id, point, minimized) => {
            handlers::window::window_move_checked(player, id, point, minimized)
        }
        Message::WindowResized(id, size) => handlers::window::window_resized(player, id, size),
        Message::ToggleAbout => handlers::window::toggle_about(player),
        Message::ToggleOptions => handlers::window::toggle_options(player),
        Message::OptionsSelectionUp => handlers::window::options_selection_up(player),
        Message::OptionsSelectionDown => handlers::window::options_selection_down(player),
        Message::OptionsActivate => handlers::window::options_activate(player),
        Message::OptionsChoice(choice) => handlers::window::options_choice(player, choice),
        Message::EscapePressed => handlers::window::escape_pressed(player),
        Message::ToggleFileInfo => handlers::window::toggle_file_info(player),
        Message::ArtworkLoaded { url, result } => {
            handlers::file_info::artwork_loaded(player, url, result)
        }
        Message::ToggleNoteEdit => handlers::file_info::toggle_note_edit(player),
        Message::NoteEditChanged(text) => handlers::file_info::note_edit_changed(player, text),
        Message::NoteEditSubmitted => handlers::file_info::note_edit_submitted(player),
        Message::SaveNote { id, text } => handlers::file_info::save_note(player, id, text),
        Message::SetNoteRemote(text) => handlers::file_info::set_note_remote(player, &text),
        Message::ClearNoteRemote => handlers::file_info::clear_note_remote(player),
        Message::SetTitleFormatRemote(text) => {
            handlers::preferences::set_title_format_remote(player, &text)
        }
        Message::ClearTitleFormatRemote => handlers::preferences::clear_title_format_remote(player),
        Message::SetSkinRemote(path) => handlers::preferences::set_skin_remote(player, &path),
        Message::ClearSkinRemote => handlers::preferences::clear_skin_remote(player),
        Message::SetOutputDeviceRemote(name) => {
            handlers::preferences::set_output_device_remote(player, &name)
        }
        Message::ToggleJumpTime => handlers::jump::toggle_jump_time(player),
        Message::JumpTimeChanged(text) => handlers::jump::jump_time_changed(player, text),
        Message::JumpTimeSubmitted => handlers::jump::jump_time_submitted(player),
        Message::ToggleSaveList => handlers::save_list::toggle_save_list(player),
        Message::SaveListNameChanged(text) => {
            handlers::save_list::save_list_name_changed(player, text)
        }
        Message::SaveListSubmitted => handlers::save_list::save_list_submitted(player),
        Message::ToggleExportList => handlers::save_list::toggle_export_list(player),
        Message::ExportListChanged(text) => {
            handlers::save_list::export_list_path_changed(player, text)
        }
        Message::ExportListSubmitted => handlers::save_list::export_list_submitted(player),
        Message::ToggleImportList => handlers::save_list::toggle_import_list(player),
        Message::ImportListChanged(text) => {
            handlers::save_list::import_list_path_changed(player, text)
        }
        Message::ImportListSubmitted => handlers::save_list::import_list_submitted(player),
        Message::SaveListAsRemote(name) => handlers::save_list::save_showing_list_as(player, &name),
        Message::ExportListRemote(path) => handlers::save_list::export_list_remote(player, &path),
        Message::ImportListRemote(path) => handlers::save_list::import_list_remote(player, &path),
        Message::RenameListSubmitted => handlers::save_list::rename_list_submitted(player),
        Message::AddToListSelected => handlers::save_list::open_add_to_list(player),
        Message::AddAllToListSelected => handlers::save_list::open_add_all_to_list(player),
        Message::AddListToListSelected => handlers::save_list::open_add_list_to_list(player),
        Message::AddToListNameChanged(text) => {
            handlers::save_list::add_to_list_name_changed(player, text)
        }
        Message::AddToListSubmitted => handlers::save_list::add_to_list_submitted(player),
        Message::AddToListSelectionUp => handlers::save_list::add_to_list_selection_up(player),
        Message::AddToListSelectionDown => handlers::save_list::add_to_list_selection_down(player),
        Message::AddSelectedToList(name) => {
            handlers::save_list::add_selected_to_list(player, &name)
        }
        Message::AddAllToListRemote(name) => handlers::save_list::add_all_to_list(player, &name),
        Message::AddListToListRemote(name) => handlers::save_list::add_list_to_list(player, &name),
        Message::AddCurrentToListRemote(name) => {
            handlers::save_list::add_current_to_list(player, &name)
        }
        Message::AddAlbumToListRemote(name) => {
            handlers::browse::selection::add_selected_album_to_list_remote(player, &name)
        }
        Message::AddArtistToListRemote(name) => {
            handlers::browse::selection::add_selected_artist_to_list_remote(player, &name)
        }
        Message::AddGroupToListRemote(name) => {
            handlers::save_list::add_group_to_list(player, &name)
        }
        Message::CloseAddToList => handlers::save_list::close_add_to_list(player),
        Message::SaveListSynced {
            epoch,
            name,
            result,
        } => handlers::save_list::save_list_synced(player, epoch, &name, result),
        Message::SaveListOldCopyRemoved {
            name,
            old_id,
            result,
        } => handlers::save_list::save_list_old_copy_removed(&name, &old_id, result),
        Message::SavedListAppendSynced {
            name,
            song_id,
            result,
        } => handlers::save_list::saved_list_append_synced(player, &name, &song_id, result),
        Message::SavedListBulkAppendSynced {
            name,
            appended,
            result,
        } => handlers::save_list::saved_list_bulk_append_synced(player, &name, appended, result),
        Message::SavedListCopyResynced {
            name,
            ids,
            old_id,
            result,
        } => handlers::save_list::saved_list_copy_resynced(player, &name, &ids, &old_id, result),
        Message::SavedListRenamed {
            name,
            playlist_id,
            result,
        } => handlers::save_list::saved_list_renamed(player, &name, &playlist_id, result),
        Message::DeleteListSubmitted => handlers::save_list::delete_list_submitted(player),
        Message::DeleteSelectedSavedList => handlers::save_list::delete_selected_saved_list(player),
        Message::RenameSelectedSavedList => handlers::save_list::rename_list_selected(player),
        Message::RenameSelectedSavedListTo(name) => {
            handlers::save_list::rename_selected_saved_list(player, &name)
        }
        Message::MoveSelectedSavedListUp => handlers::save_list::move_selected_saved_list(
            player,
            handlers::save_list::SavedListMove::Up,
        ),
        Message::MoveSelectedSavedListDown => handlers::save_list::move_selected_saved_list(
            player,
            handlers::save_list::SavedListMove::Down,
        ),
        Message::MoveSelectedSavedListToTop => handlers::save_list::move_selected_saved_list(
            player,
            handlers::save_list::SavedListMove::Top,
        ),
        Message::MoveSelectedSavedListToBottom => handlers::save_list::move_selected_saved_list(
            player,
            handlers::save_list::SavedListMove::Bottom,
        ),
        Message::UserPlaylistLoaded(songs) => {
            handlers::save_list::user_playlist_loaded(player, songs)
        }
        Message::UserPlaylistPlaybackLoaded(songs) => {
            handlers::save_list::user_playlist_playback_loaded(player, songs)
        }
        Message::TogglePlayUrl => handlers::play_url::toggle_play_url(player),
        Message::PlayUrlChanged(text) => handlers::play_url::play_url_changed(player, text),
        Message::PlayUrlSubmitted => handlers::play_url::play_url_submitted(player),
        Message::BookmarkUrl => handlers::play_url::bookmark_url(player),
        Message::BookmarkStreamUrl(url) => handlers::play_url::bookmark_stream_url(player, &url),
        Message::ToggleBookmarks => handlers::bookmarks::toggle_bookmarks(player),
        Message::BookmarksSelectionUp => handlers::bookmarks::bookmarks_selection_up(player),
        Message::BookmarksSelectionDown => handlers::bookmarks::bookmarks_selection_down(player),
        Message::BookmarksSelectionActivate => {
            handlers::bookmarks::bookmarks_selection_activate(player)
        }
        Message::BookmarksSelectionDelete => {
            handlers::bookmarks::bookmarks_selection_delete(player)
        }
        Message::DeleteBookmark(url) => handlers::bookmarks::delete_bookmark(player, url),
        Message::ClearBookmarks => handlers::bookmarks::clear_bookmarks(player),
        Message::ClearBookmarksRemote => handlers::bookmarks::clear_bookmarks_remote(player),
        Message::ResetKeysRemote => handlers::preferences::reset_keys_remote(player),
        Message::SetKeyRemote(text) => handlers::preferences::set_key_remote(player, &text),
        Message::DeleteBookmarkRemote(url) => {
            handlers::bookmarks::delete_bookmark_remote(player, &url)
        }
        Message::PlayUrlSettled {
            submission,
            generation,
            url,
            result,
        } => handlers::play_url::play_url_settled(player, submission, generation, url, result),
        Message::TogglePreferences => handlers::preferences::toggle_preferences(player),
        Message::RefreshPreferencesDevices => {
            handlers::preferences::refresh_preferences_devices(player)
        }
        Message::PreferencesFadeChanged(text) => {
            handlers::preferences::preferences_fade_changed(player, text)
        }
        Message::PreferencesFadeSubmitted => {
            handlers::preferences::preferences_fade_submitted(player)
        }
        Message::PreferencesTitleChanged(text) => {
            handlers::preferences::preferences_title_changed(player, text)
        }
        Message::PreferencesTitleSubmitted => {
            handlers::preferences::preferences_title_submitted(player)
        }
        Message::PreferencesDevicesSettled {
            epoch,
            result,
            cause,
        } => handlers::preferences::preferences_devices_settled(player, epoch, result, cause),
        Message::PreferencesDevicePicked(name) => {
            handlers::preferences::preferences_device_picked(player, name)
        }
        Message::PreferencesDeviceSettled {
            epoch,
            device,
            result,
        } => handlers::preferences::preferences_device_settled(player, epoch, device, result),
        Message::PreferencesSkinChanged(text) => {
            handlers::preferences::preferences_skin_changed(player, text)
        }
        Message::PreferencesSkinSubmitted => {
            handlers::preferences::preferences_skin_submitted(player)
        }
        Message::PreferencesSkinSettled {
            epoch,
            path,
            result,
        } => handlers::preferences::preferences_skin_settled(player, epoch, path, result),
        Message::PreferencesKeyActionPicked(action) => {
            handlers::preferences::preferences_key_action_picked(player, action)
        }
        Message::PreferencesKeyBindingChanged(text) => {
            handlers::preferences::preferences_key_binding_changed(player, text)
        }
        Message::PreferencesKeyBindingSubmitted => {
            handlers::preferences::preferences_key_binding_submitted(player)
        }
        Message::PreferencesKeyBindingCleared => {
            handlers::preferences::preferences_key_binding_cleared(player)
        }
        Message::PreferencesKeyBindingDefaulted => {
            handlers::preferences::preferences_key_binding_defaulted(player)
        }
        Message::PreferencesKeymapReset => handlers::preferences::preferences_keymap_reset(player),
        Message::ToggleSavePreset => handlers::save_preset::toggle_save_preset(player),
        Message::SavePresetAsRemote(name) => {
            handlers::save_preset::save_preset_by_name(player, &name)
        }
        Message::SavePresetNameChanged(text) => {
            handlers::save_preset::save_preset_name_changed(player, text)
        }
        Message::SavePresetSubmitted => handlers::save_preset::save_preset_submitted(player),
        Message::DeletePresetSubmitted => handlers::save_preset::delete_preset_submitted(player),
        Message::DeleteNamedPreset(name) => {
            handlers::save_preset::delete_preset_by_name(player, &name)
        }
        Message::RenamePresetSubmitted => handlers::save_preset::rename_preset_submitted(player),
        Message::RenameAppliedPreset(name) => {
            handlers::save_preset::rename_applied_preset(player, &name)
        }
        Message::ToggleJumpFile => handlers::jump::toggle_jump_file(player),
        Message::JumpFileChanged(text) => handlers::jump::jump_file_changed(player, text),
        Message::JumpFileSubmitted => handlers::jump::jump_file_submitted(player),
        Message::JumpFileEnqueued => handlers::jump::jump_file_enqueued(player),
        Message::JumpFileSelectionUp => handlers::jump::jump_file_selection_up(player),
        Message::JumpFileSelectionDown => handlers::jump::jump_file_selection_down(player),
        Message::JumpFileSelectionPageUp => handlers::jump::jump_file_selection_page_up(player),
        Message::JumpFileSelectionPageDown => handlers::jump::jump_file_selection_page_down(player),
        Message::JumpFileRowSelected { epoch, index } => {
            handlers::jump::jump_file_row_selected(player, epoch, index)
        }
        Message::ToggleAlwaysOnTop => handlers::window::toggle_always_on_top(player),
        Message::Ignored => handlers::browse::fetch::ignored(player),
        Message::TransportSettled => handlers::playback::transport_settled(player),
    };
    // Every message that can change the snapshot goes through this one save
    // point, so a settings change is persisted without a save call in each
    // handler. The snapshot comparison inside the helper keeps an unchanged
    // message from writing.
    if !skips_settings_persist {
        player.persist_settings_if_changed();
    }
    // The Jump to File view and its highlight moves read one cached match
    // list; refresh it here so the update that changed the showing list or the
    // typed query filters once instead of in the view and again on a move.
    handlers::jump::refresh_jump_file_matches(player);
    // The File info panel stays open while the track it names changes under it:
    // the next track commits, or a different song row is selected. Re-checking
    // the cover-art fetch here means the panel asks for the art it now names,
    // not just the art it named when it opened. The cache claim makes this a
    // no-op whenever that URL is already fetched, in flight, or remembered as
    // dead, so it costs one lookup per message while the panel is open.
    if player.file_info_visible {
        match handlers::file_info::request_artwork(player) {
            Some(artwork) => Task::batch([task, artwork]),
            None => task,
        }
    } else {
        task
    }
}

#[cfg(test)]
mod tests;
