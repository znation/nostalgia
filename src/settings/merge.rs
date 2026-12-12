//! The three-way field merge between two players sharing one settings file:
//! field comparison and the merge itself.

use super::*;

impl Settings {
    /// Returns whether every setting except the five player-owned list
    /// fields (`eq_custom_presets`, `saved_playlists`,
    /// `saved_playlist_remotes`, `recently_played` and `bookmarks`) matches
    /// `other`.
    ///
    /// The caller compares those lists by reference first, so a message that
    /// changes no scalar and no list decides without cloning any of them. The
    /// destructuring below is exhaustive on purpose: a field added to
    /// [`Settings`] fails to compile here until it is named, so no scalar can
    /// slip out of the comparison. The five lists are the one deliberate
    /// exception — they are bound to `_` here — so a new player-owned list
    /// field must also gain a clause in `persist_settings_if_changed`'s
    /// `lists_match` and its `set_*` call on the snapshot, or a change to it
    /// would never save.
    #[must_use]
    pub fn scalars_match(&self, other: &Self) -> bool {
        self.scalars_match_with_state_maps(other, true)
    }

    /// [`Self::scalars_match`] without the two state-owned maps, for the
    /// persist path's comparison snapshot built by
    /// [`Self::from_state_without_state_maps`]: the caller has already compared
    /// `resume_positions` and `notes` by reference, so leaving them out here
    /// avoids cloning them for a message that changes nothing.
    #[must_use]
    pub(crate) fn scalars_match_without_state_maps(&self, other: &Self) -> bool {
        self.scalars_match_with_state_maps(other, false)
    }

    fn scalars_match_with_state_maps(&self, other: &Self, compare_state_maps: bool) -> bool {
        let Self {
            volume,
            balance,
            current_track,
            repeat,
            shuffle,
            manual_advance,
            eq_enabled,
            eq_auto,
            eq_preamp,
            eq_bands,
            eq_preset,
            eq_custom_presets: _,
            saved_playlists: _,
            saved_playlist_remotes: _,
            recently_played: _,
            bookmarks: _,
            time_display_remaining,
            visualizer_mode,
            autoscroll,
            eq_panel_visible,
            library_panel_visible,
            playlist_window_visible,
            playlist_window_shaded,
            visualization_window_visible,
            always_on_top,
            shade,
            window_position,
            playlist_window_position,
            playlist_window_size,
            visualization_window_position,
            visualization_window_size,
            library_view,
            resume_positions,
            notes,
            title_format,
            keymap,
            fade_out_secs,
            audio_device,
            skin,
            last_play_url,
            music_kit_user_token,
        } = self;
        *volume == other.volume
            && *balance == other.balance
            && *current_track == other.current_track
            && *repeat == other.repeat
            && *shuffle == other.shuffle
            && *manual_advance == other.manual_advance
            && *eq_enabled == other.eq_enabled
            && *eq_auto == other.eq_auto
            && *eq_preamp == other.eq_preamp
            && *eq_bands == other.eq_bands
            && *eq_preset == other.eq_preset
            && *time_display_remaining == other.time_display_remaining
            && *visualizer_mode == other.visualizer_mode
            && *autoscroll == other.autoscroll
            && *eq_panel_visible == other.eq_panel_visible
            && *library_panel_visible == other.library_panel_visible
            && *playlist_window_visible == other.playlist_window_visible
            && *playlist_window_shaded == other.playlist_window_shaded
            && *visualization_window_visible == other.visualization_window_visible
            && *always_on_top == other.always_on_top
            && *shade == other.shade
            && *window_position == other.window_position
            && *playlist_window_position == other.playlist_window_position
            && *playlist_window_size == other.playlist_window_size
            && *visualization_window_position == other.visualization_window_position
            && *visualization_window_size == other.visualization_window_size
            && *library_view == other.library_view
            && (!compare_state_maps || *resume_positions == other.resume_positions)
            && (!compare_state_maps || *notes == other.notes)
            && *title_format == other.title_format
            && *keymap == other.keymap
            && *fade_out_secs == other.fade_out_secs
            && *audio_device == other.audio_device
            && *skin == other.skin
            && *last_play_url == other.last_play_url
            && *music_kit_user_token == other.music_kit_user_token
    }

    /// This process's snapshot with every field it has not changed since
    /// `base` replaced by `theirs`, so one player's save keeps the values
    /// another player wrote to the same settings file while both ran.
    ///
    /// A field whose current value differs from its load-time `base` value
    /// was changed here and keeps this snapshot's value; a field this process
    /// left alone takes `theirs`'s value, which may be the other player's
    /// newer one. Lists and maps merge as whole fields, so a list both players
    /// edited keeps this process's version. A field changed and then changed
    /// back to its load-time value cannot be told from one never changed, so
    /// it takes the other file's value; the player saves whole snapshots, not
    /// a per-field edit log.
    #[must_use]
    pub(super) fn merged_with(&self, base: &Self, theirs: &Self) -> Self {
        Self {
            volume: merged_field(&self.volume, &base.volume, &theirs.volume),
            balance: merged_field(&self.balance, &base.balance, &theirs.balance),
            current_track: merged_field(
                &self.current_track,
                &base.current_track,
                &theirs.current_track,
            ),
            repeat: merged_field(&self.repeat, &base.repeat, &theirs.repeat),
            shuffle: merged_field(&self.shuffle, &base.shuffle, &theirs.shuffle),
            manual_advance: merged_field(
                &self.manual_advance,
                &base.manual_advance,
                &theirs.manual_advance,
            ),
            eq_enabled: merged_field(&self.eq_enabled, &base.eq_enabled, &theirs.eq_enabled),
            eq_auto: merged_field(&self.eq_auto, &base.eq_auto, &theirs.eq_auto),
            eq_preamp: merged_field(&self.eq_preamp, &base.eq_preamp, &theirs.eq_preamp),
            eq_bands: merged_field(&self.eq_bands, &base.eq_bands, &theirs.eq_bands),
            eq_preset: merged_field(&self.eq_preset, &base.eq_preset, &theirs.eq_preset),
            eq_custom_presets: merged_field(
                &self.eq_custom_presets,
                &base.eq_custom_presets,
                &theirs.eq_custom_presets,
            ),
            saved_playlists: merged_field(
                &self.saved_playlists,
                &base.saved_playlists,
                &theirs.saved_playlists,
            ),
            saved_playlist_remotes: merged_field(
                &self.saved_playlist_remotes,
                &base.saved_playlist_remotes,
                &theirs.saved_playlist_remotes,
            ),
            recently_played: merged_field(
                &self.recently_played,
                &base.recently_played,
                &theirs.recently_played,
            ),
            bookmarks: merged_field(&self.bookmarks, &base.bookmarks, &theirs.bookmarks),
            time_display_remaining: merged_field(
                &self.time_display_remaining,
                &base.time_display_remaining,
                &theirs.time_display_remaining,
            ),
            visualizer_mode: merged_field(
                &self.visualizer_mode,
                &base.visualizer_mode,
                &theirs.visualizer_mode,
            ),
            autoscroll: merged_field(&self.autoscroll, &base.autoscroll, &theirs.autoscroll),
            eq_panel_visible: merged_field(
                &self.eq_panel_visible,
                &base.eq_panel_visible,
                &theirs.eq_panel_visible,
            ),
            library_panel_visible: merged_field(
                &self.library_panel_visible,
                &base.library_panel_visible,
                &theirs.library_panel_visible,
            ),
            playlist_window_visible: merged_field(
                &self.playlist_window_visible,
                &base.playlist_window_visible,
                &theirs.playlist_window_visible,
            ),
            playlist_window_shaded: merged_field(
                &self.playlist_window_shaded,
                &base.playlist_window_shaded,
                &theirs.playlist_window_shaded,
            ),
            visualization_window_visible: merged_field(
                &self.visualization_window_visible,
                &base.visualization_window_visible,
                &theirs.visualization_window_visible,
            ),
            always_on_top: merged_field(
                &self.always_on_top,
                &base.always_on_top,
                &theirs.always_on_top,
            ),
            shade: merged_field(&self.shade, &base.shade, &theirs.shade),
            window_position: merged_field(
                &self.window_position,
                &base.window_position,
                &theirs.window_position,
            ),
            playlist_window_position: merged_field(
                &self.playlist_window_position,
                &base.playlist_window_position,
                &theirs.playlist_window_position,
            ),
            playlist_window_size: merged_field(
                &self.playlist_window_size,
                &base.playlist_window_size,
                &theirs.playlist_window_size,
            ),
            visualization_window_position: merged_field(
                &self.visualization_window_position,
                &base.visualization_window_position,
                &theirs.visualization_window_position,
            ),
            visualization_window_size: merged_field(
                &self.visualization_window_size,
                &base.visualization_window_size,
                &theirs.visualization_window_size,
            ),
            library_view: merged_field(
                &self.library_view,
                &base.library_view,
                &theirs.library_view,
            ),
            resume_positions: merged_field(
                &self.resume_positions,
                &base.resume_positions,
                &theirs.resume_positions,
            ),
            notes: merged_field(&self.notes, &base.notes, &theirs.notes),
            title_format: merged_field(
                &self.title_format,
                &base.title_format,
                &theirs.title_format,
            ),
            keymap: merged_field(&self.keymap, &base.keymap, &theirs.keymap),
            fade_out_secs: merged_field(
                &self.fade_out_secs,
                &base.fade_out_secs,
                &theirs.fade_out_secs,
            ),
            audio_device: merged_field(
                &self.audio_device,
                &base.audio_device,
                &theirs.audio_device,
            ),
            skin: merged_field(&self.skin, &base.skin, &theirs.skin),
            last_play_url: merged_field(
                &self.last_play_url,
                &base.last_play_url,
                &theirs.last_play_url,
            ),
            music_kit_user_token: merged_field(
                &self.music_kit_user_token,
                &base.music_kit_user_token,
                &theirs.music_kit_user_token,
            ),
        }
    }
}

/// The value a three-way settings merge keeps for one field: `mine` when this
/// process changed it since `base`, otherwise `theirs`, the value another
/// player wrote. See [`Settings::merged_with`].
fn merged_field<T: Clone + PartialEq>(mine: &T, base: &T, theirs: &T) -> T {
    if mine == base {
        theirs.clone()
    } else {
        mine.clone()
    }
}
