//! The app model's settings snapshot: what `WinampPlayer` writes to the
//! settings file when it changes, the browse list it records, and the
//! snapshot it adopts at launch. The fields those methods read and write stay
//! on the model in [`super`]; the file format itself lives in
//! [`crate::settings`].

use std::sync::Arc;
use std::time::Duration;

use crate::settings::Settings;
use crate::settings::library_view::LibraryView;

use super::{CurrentView, SongsOrigin, WinampPlayer};
use crate::ui::handlers::window::{PLAYLIST_WINDOW_SIZE, VISUALIZATION_WINDOW_SIZE};
use crate::ui::views;

// Counts the save-point entries the current test thread performs, so a test
// can prove a poll that changes no persisted value does not rebuild and
// compare the snapshot.
#[cfg(test)]
thread_local! {
    static PERSIST_RUNS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times the current test thread entered the save point. Test-only.
#[cfg(test)]
pub(in crate::ui) fn persist_run_count() -> usize {
    PERSIST_RUNS.with(std::cell::Cell::get)
}

impl WinampPlayer {
    /// Save the mixer and equalizer values when the current state differs from
    /// the last saved snapshot. `update` calls this after every message that can
    /// change the snapshot,
    /// so a changed volume, balance, toggle, or equalizer value is written
    /// without a save call in each handler; an unchanged snapshot writes
    /// nothing, which keeps timer and backend poll messages from touching the
    /// file. The snapshot also carries the player-owned readout mode,
    /// visualizer choice, autoscroll choice, panel choices, the playlist and
    /// visualization windows' open state, always-on-top flag, shade mode,
    /// window position, playlist window position and size, and the saved `MusicKit`
    /// sign-in's user token — read from the
    /// service's session, so a browser sign-in's first persist after it lands
    /// records the token with no dedicated save call, while a no-session run
    /// keeps the token the launch adopted from the settings file (so a
    /// persist before the sign-in lands, or after it fails or is skipped,
    /// cannot erase the saved line) and a seeded launch's snapshot equals the
    /// saved one and rewrites nothing — so
    /// a click on the LCD time, the strip's `V`, the LCD strip's `A`, or a shade
    /// toggle saves exactly one new snapshot. The one exception is a press on
    /// the Preferences panel's `Sign out`: [`Self::signed_out`] makes the
    /// snapshot carry no token, even over the adopted saved one, until a
    /// finished `Sign in again` clears the latch. Each save also carries the
    /// current track's whole-second resume position (see the recording below),
    /// so the poll's per-second replies rewrite the line as the song plays.
    /// With no store attached (tests, and before `init_ui` attaches the
    /// production one) this returns before taking the state lock.
    pub(in crate::ui) fn persist_settings_if_changed(&mut self) {
        #[cfg(test)]
        PERSIST_RUNS.with(|count| count.set(count.get() + 1));
        if self.settings_store.is_none() {
            return;
        }
        // The signed-out Recently Played rows while they are non-empty, or
        // the launch's seed while they are not: the seed holds snapshot
        // parity with the saved file until the boot restore answers, so the
        // first persist writes nothing; a fully-answered restore then
        // matches the seed again (no save), and partly-answered one
        // shortens the file's list to what the library could still name.
        // While the boot restore is in flight, the rows standing are the
        // boot's own mid-flight plays — the save's newest rows next — so the
        // true composition once the answer lands (the walk's answered rows
        // under the re-recorded plays) is unknown only in which of the seed
        // ids will still answer. Keep them all until then, with the play's
        // ids on top: no pre-answer save erases a row the file already held,
        // and an id the answer drops falls out at the next save, like a
        // stale saved-playlist id does.
        let recently_played = if self.played_songs.is_empty() {
            self.recently_played_seeded.clone()
        } else if self.recently_played_restore_pending {
            // The eventual reply composes exactly this list when every seed
            // id still answers (a replay of a seeded row keeps that row's
            // newest-first slot, so the seed must not stand twice): the
            // mid-flight plays newest first, then the seed rows the plays do
            // not already name. An id the answer drops falls out at the next
            // save, like a stale saved-playlist id does.
            let plays = self.played_songs.newest_first_ids();
            let mut ids = plays.clone();
            ids.extend(
                self.recently_played_seeded
                    .iter()
                    .filter(|id| !plays.contains(id))
                    .cloned(),
            );
            ids
        } else {
            self.played_songs.newest_first_ids()
        };
        // The five player-owned list fields are compared against the last
        // saved snapshot by reference, so an unchanged message decides without
        // copying the lists. A saved list's id vector grows with every row of
        // the browse page it was saved from, and `update` calls this after every
        // message that can change the snapshot. A player-owned list field
        // added to `Settings` needs a clause here and its `set_*` call below:
        // `Settings::scalars_match` ignores the lists by name, so nothing else
        // catches the omission and that field's changes would never save.
        // While a re-sign-in flow runs, the press has moved the recorded
        // remote ids out of `saved_playlist_remotes` and can still restore
        // them if the flow fails. Persist the press-time snapshot (with any id
        // a save recorded during the flow on top) in place of the cleared map,
        // so a process killed or closed before the flow's reply cannot leave
        // the file without ids a failed flow would bring back. This merged map
        // is exactly what the failure restore produces, so memory and file
        // agree at every point of the flow; the success path drops the
        // snapshot first, so its save writes the fresh session's map instead.
        let remote_playlists = if self.sign_in_pending {
            let mut merged = self
                .saved_playlist_remotes_before_sign_in
                .clone()
                .unwrap_or_default();
            merged.extend(
                self.saved_playlist_remotes
                    .iter()
                    .map(|(name, id)| (name.clone(), id.clone())),
            );
            merged
        } else {
            self.saved_playlist_remotes.clone()
        };
        let lists_match = self.saved_settings.eq_custom_presets() == self.custom_eq_presets
            && self.saved_settings.saved_playlists() == self.saved_playlists
            && self.saved_settings.saved_playlist_remotes() == &remote_playlists
            && self.saved_settings.recently_played() == recently_played.as_slice()
            && self.saved_settings.bookmarks() == self.bookmarks.as_slice();
        let mut snapshot = {
            let mut state = self.state.blocking_lock();
            // The current track's resume position, recorded each persist so
            // the file's `resume-<song-id>=<seconds>` line follows the play:
            // the poll's reported position while a preview is loaded, skipped
            // under one second (the opening of a fresh play carries no
            // position worth resuming) and after a natural end (the ended
            // song's entry was removed, and the readout cleared with it). A
            // position at or past one second replaces the map's contents with
            // the current track's entry, so the file carries the current
            // track's line alone: an id the play moved away from falls out at
            // the next recorded position, like a stale saved-playlist id.
            if let (Some(id), Some(position)) =
                (state.current_track.clone(), self.playback_position)
                && position >= Duration::from_secs(1)
            {
                let seconds = position.as_secs();
                if state.resume_positions.get(&id) != Some(&seconds) {
                    state.resume_positions.retain(|song, _| song == &id);
                    state.resume_positions.insert(id, seconds);
                }
            }
            // Compare the state-owned maps by reference before cloning them:
            // the notes map grows with the library, and an unchanged message
            // must not copy it. The two are tracked independently so a resume
            // position that changes every second does not deep-copy a note map
            // that did not change. The snapshot below leaves both maps empty;
            // they are filled in only when a save is due.
            let resume_positions_match =
                self.saved_settings.resume_positions() == &state.resume_positions;
            let notes_match = self.saved_settings.notes() == &state.notes;
            let mut snapshot = Settings::from_state_without_state_maps(&state);
            snapshot.set_time_display_remaining(self.time_display == views::TimeDisplay::Remaining);
            snapshot.set_visualizer_mode(self.visualizer_mode());
            snapshot.set_autoscroll(self.marquee_autoscroll);
            snapshot.set_eq_panel_visible(self.eq_panel_visible);
            snapshot.set_library_panel_visible(self.library_panel_visible);
            snapshot.set_playlist_window_visible(self.playlist_window_visible);
            snapshot.set_playlist_window_shaded(self.playlist_window_shaded);
            snapshot.set_visualization_window_visible(self.visualization_window.is_some());
            snapshot.set_always_on_top(self.always_on_top);
            snapshot.set_shaded(self.shaded);
            snapshot.set_window_position(self.window_position);
            snapshot.set_playlist_window_position(self.playlist_window_position);
            // Only a resized window writes the line: an untouched playlist
            // window keeps the default, so its absence in the file means
            // 550×320.
            if self.playlist_window_size != PLAYLIST_WINDOW_SIZE {
                snapshot.set_playlist_window_size(Some((
                    self.playlist_window_size.width,
                    self.playlist_window_size.height,
                )));
            }
            snapshot.set_visualization_window_position(self.visualization_window_position);
            // Like the playlist size: only a window resized away from its
            // default writes the line, so its absence means 480×270.
            if self.visualization_window_size != VISUALIZATION_WINDOW_SIZE {
                snapshot.set_visualization_window_size(Some((
                    self.visualization_window_size.width,
                    self.visualization_window_size.height,
                )));
            }
            let token = if self.signed_out {
                None
            } else {
                self.apple_music_service.session_user_token().or_else(|| {
                    self.saved_settings
                        .music_kit_user_token()
                        .map(str::to_string)
                })
            };
            snapshot.set_music_kit_user_token(token);
            snapshot.set_library_view(self.library_view());
            snapshot.set_title_format(self.title_format.clone());
            snapshot.set_keymap(self.keymap.clone());
            snapshot.set_fade_out_secs(self.fade_out_secs);
            snapshot.set_audio_device(self.audio_device.clone());
            // Carry the player-owned skin path onto the snapshot. Without this
            // the first save drops the `skin=` line, and `scalars_match` sees a
            // mismatch on the boot's first message and rewrites the file even
            // when nothing changed. `skin_path` is seeded from the saved
            // settings at boot and updated by the Preferences skin row.
            snapshot.set_skin(self.skin_path.clone());
            // Carry the player-owned last-played URL onto the snapshot, the
            // same rule as the skin path above: without it the first save
            // drops the `last_play_url=` line and a later boot cannot seed
            // the panel.
            snapshot.set_last_play_url(self.last_play_url.clone());
            if lists_match
                && resume_positions_match
                && notes_match
                && self
                    .saved_settings
                    .scalars_match_without_state_maps(&snapshot)
            {
                return;
            }
            // A due save needs the maps on the snapshot. Each matching map is
            // moved or shared from the saved snapshot instead of copied from
            // the state: the notes map is behind an `Arc`, so a resume-position
            // save that leaves notes alone clones only the handle.
            let resume_positions = if resume_positions_match {
                self.saved_settings.take_resume_positions()
            } else {
                state.resume_positions.clone()
            };
            let notes = if notes_match {
                self.saved_settings.take_notes()
            } else {
                Arc::new(state.notes.clone())
            };
            snapshot.set_resume_positions(resume_positions);
            snapshot.set_notes(notes);
            snapshot
        };
        // The same move for the player-owned lists: a scalar-only save keeps
        // matching saved lists without cloning their id vectors, which can
        // grow to a whole library page each. A list that changed is copied
        // from the player, as before.
        if lists_match {
            let (presets, playlists, remotes, bookmarks) = self.saved_settings.take_player_lists();
            snapshot.set_eq_custom_presets(presets);
            snapshot.set_saved_playlists(playlists);
            snapshot.set_saved_playlist_remotes(remotes);
            snapshot.set_bookmarks(bookmarks);
        } else {
            snapshot.set_eq_custom_presets(self.custom_eq_presets.clone());
            snapshot.set_saved_playlists(Arc::new(self.saved_playlists.clone()));
            snapshot.set_saved_playlist_remotes(remote_playlists);
            snapshot.set_bookmarks(self.bookmarks.clone());
        }
        snapshot.set_recently_played(recently_played);
        if let Some(store) = self.settings_store.as_deref() {
            store.save(&snapshot);
            // A sign-out must not wait out the writer's coalescing window: a
            // process killed before that write leaves the old token in the
            // file, and the next launch signs the user back in. Flush just
            // this one save, bounded; a failure is reported by the writer and
            // leaves the latch false so a later changed save retries.
            if self.signed_out && !self.sign_out_saved {
                self.sign_out_saved = store.flush();
            }
        }
        self.saved_settings = snapshot;
    }

    /// The top-level browse list the current view belongs to, which the
    /// settings file saves. An active search counts as Artists, because Back
    /// from a search goes there; a Songs view counts as the list it was
    /// opened from.
    pub(in crate::ui) fn library_view(&self) -> LibraryView {
        if self.search_active {
            return LibraryView::Artists;
        }
        match self.current_view {
            CurrentView::Artists | CurrentView::Albums => LibraryView::Artists,
            CurrentView::AllSongs => LibraryView::AllSongs,
            CurrentView::AllAlbums => LibraryView::AllAlbums,
            CurrentView::RecentlyAdded => LibraryView::RecentlyAdded,
            CurrentView::RecentlyPlayed => LibraryView::RecentlyPlayed,
            CurrentView::Playlists => LibraryView::Playlists,
            CurrentView::Genres => LibraryView::Genres,
            CurrentView::Years => LibraryView::Years,
            CurrentView::Composers => LibraryView::Composers,
            CurrentView::Songs => match self.songs_origin {
                SongsOrigin::Album => LibraryView::Artists,
                SongsOrigin::Artist => LibraryView::Artists,
                SongsOrigin::AllAlbums => LibraryView::AllAlbums,
                SongsOrigin::RecentlyAdded => LibraryView::RecentlyAdded,
                SongsOrigin::Playlist => LibraryView::Playlists,
                SongsOrigin::Genre => LibraryView::Genres,
                SongsOrigin::Year => LibraryView::Years,
                SongsOrigin::Composer => LibraryView::Composers,
                SongsOrigin::UserPlaylist(_) => LibraryView::Playlists,
            },
        }
    }

    /// Adopt the snapshot `main` loaded before the first view: restore the
    /// player-owned readout mode, visualizer choice, autoscroll choice,
    /// panel choices, playlist window open state, always-on-top flag, shade
    /// mode, window position, playlist window position and size, track-name
    /// format, and remember the snapshot so the update loop's first comparison
    /// does not re-save it. The
    /// state-backed values were already applied to `AppState` by `main`, so
    /// this restores its own UI-owned values plus the saved custom presets,
    /// user playlists, and recently played ids. The saved
    /// browse list is left alone:
    /// `handlers::browse::lists::restore_view` opens it as a task, and the saved
    /// sign-in token is left alone too: `main` passed it to `init_service` for
    /// the seed, and the save path refreshes it from the service's session —
    /// a session-less persist keeps the adopted value until a session lands.
    /// The saved remote playlist ids are kept only when the stored session
    /// names the same saved token `init_service` reseeded from; a browser
    /// flow that replaced the session, or a launch with no session, leaves no
    /// proof the ids belong to the current account, so they are dropped.
    pub(in crate::ui) fn adopt_saved_settings(&mut self, saved: Settings) {
        self.time_display = if saved.time_display_remaining() {
            views::TimeDisplay::Remaining
        } else {
            views::TimeDisplay::Elapsed
        };
        self.visualizer_visible = saved.visualizer_mode().visible();
        self.visualizer_scope = saved.visualizer_mode() == crate::settings::VisualizerMode::Scope;
        self.marquee_autoscroll = saved.autoscroll();
        self.eq_panel_visible = saved.eq_panel_visible();
        self.library_panel_visible = saved.library_panel_visible();
        self.playlist_window_visible = saved.playlist_window_visible();
        self.playlist_window_shaded = saved.playlist_window_shaded();
        self.always_on_top = saved.always_on_top();
        self.shaded = saved.shaded();
        self.window_position = saved.window_position();
        self.playlist_window_position = saved.playlist_window_position();
        self.playlist_window_size = saved
            .playlist_window_size()
            .map_or(PLAYLIST_WINDOW_SIZE, |(width, height)| {
                iced::Size::new(width, height)
            });
        self.visualization_window_position = saved.visualization_window_position();
        self.visualization_window_size = saved
            .visualization_window_size()
            .map_or(VISUALIZATION_WINDOW_SIZE, |(width, height)| {
                iced::Size::new(width, height)
            });
        self.title_format = saved.title_format().map(str::to_string);
        self.keymap = saved.keymap().clone();
        self.fade_out_secs = saved.fade_out_secs();
        self.audio_device = saved.audio_device().map(str::to_string);
        self.skin_path = saved.skin().map(str::to_string);
        self.last_play_url = saved.last_play_url().map(str::to_string);
        if let Some(name) = self.audio_device.clone()
            && let Err(error) = self.apple_music_service.set_output_device(&name)
        {
            eprintln!(
                "{}",
                crate::audio::set_device_failure_report(Some(name.as_str()), &error)
            );
        }
        self.custom_eq_presets = saved.eq_custom_presets().to_vec();
        self.saved_playlists = saved.saved_playlists().to_vec();
        // A recorded remote id belongs to the account that created it. Through
        // a saved-token reseed the stored session carries exactly that token,
        // which names the same account the ids came from; a browser sign-in,
        // a sign-out, or a launch that stored no session cannot prove it, so
        // start with no remote ids rather than let a later append, rename, or
        // delete target the previous account's playlist.
        let seeded_saved_token = saved.music_kit_user_token().is_some()
            && self.apple_music_service.session_user_token().as_deref()
                == saved.music_kit_user_token();
        self.saved_playlist_remotes = if seeded_saved_token {
            saved.saved_playlist_remotes().clone()
        } else {
            std::collections::BTreeMap::new()
        };
        self.recently_played_seeded = saved.recently_played().to_vec();
        self.bookmarks = saved.bookmarks().to_vec();
        self.saved_settings = saved;
    }
}
