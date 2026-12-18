//! The plain field accessors and setters on [`Settings`].

use super::*;

/// The player-owned list fields [`Settings::take_player_lists`] moves out:
/// the equalizer presets, saved playlists, their remote ids, and the stream
/// bookmarks.
pub(crate) type PlayerLists = (
    Vec<CustomPreset>,
    Arc<Vec<SavedPlaylist>>,
    BTreeMap<String, String>,
    Vec<String>,
);

impl Settings {
    /// Whether the Now Playing readout shows the track's remaining time
    /// rather than its elapsed time. The player owns this value, so it reads
    /// it back when saving and restores it from the loaded snapshot at boot.
    #[must_use]
    pub fn time_display_remaining(&self) -> bool {
        self.time_display_remaining
    }

    /// Set whether the Now Playing readout shows remaining time. The player
    /// calls this on its fresh snapshot before saving; [`Self::apply_to`]
    /// deliberately leaves the UI-owned mode alone.
    pub fn set_time_display_remaining(&mut self, remaining: bool) {
        self.time_display_remaining = remaining;
    }

    /// What the LCD's visualizer draws: the spectrum's bars, the
    /// oscilloscope, or nothing. The player owns this value, so it reads it
    /// back when saving and restores it from the loaded snapshot at boot. The
    /// stored spectrum and its poll are separate and are not persisted.
    #[must_use]
    pub fn visualizer_mode(&self) -> VisualizerMode {
        self.visualizer_mode
    }

    /// Set what the LCD's visualizer draws. The player calls this on its fresh
    /// snapshot before saving; [`Self::apply_to`] deliberately leaves the
    /// UI-owned mode alone.
    pub fn set_visualizer_mode(&mut self, mode: VisualizerMode) {
        self.visualizer_mode = mode;
    }

    /// Whether the Now Playing title scrolls on its own while it is too long
    /// for the LCD. The player owns this value, so it reads it back when
    /// saving and restores it from the loaded snapshot at boot.
    #[must_use]
    pub fn autoscroll(&self) -> bool {
        self.autoscroll
    }

    /// Set whether the Now Playing title autoscrolls. The player calls this
    /// on its fresh snapshot before saving; [`Self::apply_to`] deliberately
    /// leaves the UI-owned flag alone.
    pub fn set_autoscroll(&mut self, autoscroll: bool) {
        self.autoscroll = autoscroll;
    }

    /// Whether the normal-mode equalizer panel is shown. The player owns this
    /// value, so it reads it back when saving and restores it from the loaded
    /// snapshot at boot. It is a layout choice only; the EQ's own state is
    /// separate.
    #[must_use]
    pub fn eq_panel_visible(&self) -> bool {
        self.eq_panel_visible
    }

    /// Set whether the equalizer panel is shown. The player calls this on its
    /// fresh snapshot before saving; [`Self::apply_to`] deliberately leaves
    /// the UI-owned flag alone.
    pub fn set_eq_panel_visible(&mut self, visible: bool) {
        self.eq_panel_visible = visible;
    }

    /// Whether the normal-mode library section is shown. The player owns this
    /// value; the player reads it back at save time and restores it from the
    /// loaded snapshot after boot.
    #[must_use]
    pub fn library_panel_visible(&self) -> bool {
        self.library_panel_visible
    }

    /// Set whether the library section is shown. The player calls this on its
    /// fresh snapshot before saving; [`Self::apply_to`] deliberately leaves
    /// the UI-owned flag alone.
    pub fn set_library_panel_visible(&mut self, visible: bool) {
        self.library_panel_visible = visible;
    }

    /// Whether the separate playlist editor window is open. The player owns
    /// this value, so it reads it back when saving and restores it from the
    /// loaded snapshot at boot.
    #[must_use]
    pub fn playlist_window_visible(&self) -> bool {
        self.playlist_window_visible
    }

    /// Set whether the playlist editor window is open. The player calls this
    /// on its fresh snapshot before saving; [`Self::apply_to`] deliberately
    /// leaves the UI-owned flag alone.
    pub fn set_playlist_window_visible(&mut self, visible: bool) {
        self.playlist_window_visible = visible;
    }

    /// Whether the separate playlist editor window was rolled up when the
    /// snapshot was saved. The player owns this value, so it reads it back
    /// when saving and restores it from the loaded snapshot at boot.
    #[must_use]
    pub fn playlist_window_shaded(&self) -> bool {
        self.playlist_window_shaded
    }

    /// Set whether the separate playlist editor window is rolled up. The
    /// player calls this on its fresh snapshot before saving; [`Self::apply_to`]
    /// deliberately leaves the UI-owned flag alone.
    pub fn set_playlist_window_shaded(&mut self, shaded: bool) {
        self.playlist_window_shaded = shaded;
    }

    /// Whether the separate visualization window was open at the last save.
    /// The player owns this value, so it reads it back when saving and the
    /// boot restore reopens the window from the loaded snapshot.
    #[must_use]
    pub fn visualization_window_visible(&self) -> bool {
        self.visualization_window_visible
    }

    /// Set whether the separate visualization window is open. The player
    /// calls this on its fresh snapshot before saving; [`Self::apply_to`]
    /// deliberately leaves the UI-owned flag alone.
    pub fn set_visualization_window_visible(&mut self, visible: bool) {
        self.visualization_window_visible = visible;
    }

    /// Whether the window is pinned above other windows. The player owns this
    /// value, so it reads it back when saving and restores it from the loaded
    /// snapshot at boot.
    #[must_use]
    pub fn always_on_top(&self) -> bool {
        self.always_on_top
    }

    /// Set whether the window is pinned above other windows. The player calls
    /// this on its fresh snapshot before saving; [`Self::apply_to`]
    /// deliberately leaves the UI-owned flag alone.
    pub fn set_always_on_top(&mut self, always_on_top: bool) {
        self.always_on_top = always_on_top;
    }

    /// Whether the window is rolled up into shade mode. The player owns this
    /// value, so it reads it back when saving and restores it from the loaded
    /// snapshot at boot. The window's position is separate, and its size is not
    /// persisted.
    #[must_use]
    pub fn shaded(&self) -> bool {
        self.shade
    }

    /// Set whether the window is rolled up into shade mode. The player calls
    /// this on its fresh snapshot before saving; [`Self::apply_to`]
    /// deliberately leaves the UI-owned flag alone.
    pub fn set_shaded(&mut self, shaded: bool) {
        self.shade = shaded;
    }

    /// The window's last reported screen position, if one was saved. The
    /// player owns this value, so it reads it back when saving and restores
    /// it from the loaded snapshot at boot.
    #[must_use]
    pub fn window_position(&self) -> Option<(f32, f32)> {
        self.window_position
    }

    /// Set the window's screen position. The player calls this on its fresh
    /// snapshot before saving; [`Self::apply_to`] deliberately leaves the
    /// UI-owned value alone.
    pub fn set_window_position(&mut self, position: Option<(f32, f32)>) {
        self.window_position = position;
    }

    /// The playlist editor window's last reported screen position, if one was
    /// saved. The player owns this value, so it reads it back when saving and
    /// restores it from the loaded snapshot at boot.
    #[must_use]
    pub fn playlist_window_position(&self) -> Option<(f32, f32)> {
        self.playlist_window_position
    }

    /// Set the playlist editor window's screen position. The player calls this
    /// on its fresh snapshot before saving; [`Self::apply_to`] deliberately
    /// leaves the UI-owned value alone.
    pub fn set_playlist_window_position(&mut self, position: Option<(f32, f32)>) {
        self.playlist_window_position = position;
    }

    /// The playlist editor window's saved unshaded size, if a resize left it
    /// different from the default. The player owns this value, so it reads it
    /// back when saving and restores it from the loaded snapshot at boot.
    #[must_use]
    pub fn playlist_window_size(&self) -> Option<(f32, f32)> {
        self.playlist_window_size
    }

    /// Set the playlist editor window's saved size on a fresh snapshot. The
    /// value is UI-owned, so `apply_to` leaves it alone.
    pub fn set_playlist_window_size(&mut self, size: Option<(f32, f32)>) {
        self.playlist_window_size = size;
    }

    /// The visualization window's saved screen position, if a move has
    /// reported one. It is independent of the main and playlist windows'
    /// points: `persist_settings_if_changed` writes it and
    /// `adopt_saved_settings` restores it at boot.
    #[must_use]
    pub fn visualization_window_position(&self) -> Option<(f32, f32)> {
        self.visualization_window_position
    }

    /// Set the visualization window's saved screen position on a fresh
    /// snapshot. The value is UI-owned, so `apply_to` leaves it alone and the
    /// window keeps it current through `Message::WindowMoved`.
    pub fn set_visualization_window_position(&mut self, position: Option<(f32, f32)>) {
        self.visualization_window_position = position;
    }

    /// The visualization window's saved windowed size, if a resize left it
    /// different from the 480×270 default. The player owns this value, so it
    /// reads it back when saving and restores it from the loaded snapshot at
    /// boot, like [`Self::playlist_window_size`] for the playlist window.
    #[must_use]
    pub fn visualization_window_size(&self) -> Option<(f32, f32)> {
        self.visualization_window_size
    }

    /// Set the visualization window's saved size on a fresh snapshot. The
    /// value is UI-owned, so `apply_to` leaves it alone.
    pub fn set_visualization_window_size(&mut self, size: Option<(f32, f32)>) {
        self.visualization_window_size = size;
    }

    /// The saved `MusicKit` sign-in's user token, if the settings file carries
    /// one. The player owns this value — it reads it back through its
    /// [`crate::apple_music::AppleMusicService`] when saving and [`apply_to`](Self::apply_to)
    /// deliberately leaves it alone — so the launch that follows can reseed the
    /// session instead of re-running the browser flow.
    #[must_use]
    pub fn music_kit_user_token(&self) -> Option<&str> {
        self.music_kit_user_token.as_deref()
    }

    /// Set the saved `MusicKit` sign-in's user token. The player calls this on
    /// its fresh snapshot before saving; [`Self::apply_to`] deliberately
    /// leaves the UI-owned value alone.
    pub fn set_music_kit_user_token(&mut self, token: Option<String>) {
        self.music_kit_user_token.set(token);
    }

    /// The last-played track's id, if the settings file carries a
    /// `current_track=` line. The player owns this value, so it reads it back
    /// when saving; [`Self::apply_to`] restores it at boot, so the next launch
    /// resumes the track the player last played.
    #[must_use]
    pub fn current_track(&self) -> Option<&str> {
        self.current_track.as_deref()
    }

    /// The user's track-name format, if the settings file carries a
    /// `title_format=` line. The player owns this value, so it reads it back
    /// when saving; it comes back from the loaded snapshot at boot.
    /// [`Self::apply_to`] never touches this UI-owned value.
    #[must_use]
    pub fn title_format(&self) -> Option<&str> {
        self.title_format.as_deref()
    }

    /// Set the user's track-name format. The player calls this on its fresh
    /// snapshot before saving; [`Self::apply_to`] deliberately leaves the
    /// UI-owned value alone.
    pub fn set_title_format(&mut self, format: Option<String>) {
        self.title_format = format;
    }

    /// The user's keyboard overrides from the file's `key-<action>=<keysym>`
    /// lines. The player owns this value, so it reads it back when saving and
    /// restores it from the loaded snapshot at boot.
    #[must_use]
    pub(crate) fn keymap(&self) -> &Keymap {
        &self.keymap
    }

    /// Set the keyboard overrides. The player calls this on its fresh snapshot
    /// before saving; [`Self::apply_to`] deliberately leaves them alone.
    pub(crate) fn set_keymap(&mut self, keymap: Keymap) {
        self.keymap = keymap;
    }

    /// How many seconds the Shift+V fade-out takes. The player owns this
    /// value, so it reads it back when saving and restores it from the loaded
    /// snapshot at boot; [`Self::apply_to`] deliberately leaves the UI-owned
    /// value alone.
    #[must_use]
    pub fn fade_out_secs(&self) -> u8 {
        self.fade_out_secs
    }

    /// Set the Shift+V fade-out length in seconds. The player calls this on
    /// its fresh snapshot before saving; [`Self::apply_to`] deliberately
    /// leaves the UI-owned value alone.
    pub fn set_fade_out_secs(&mut self, seconds: u8) {
        self.fade_out_secs = seconds;
    }

    /// Whether Manual playlist advance is on — the flag `--manual-advance`
    /// and the OPTIONS menu's Manual playlist advance row toggle, so a
    /// finished track stops instead of advancing the queue. The player owns
    /// this value, so it reads it back when saving and restores it from the
    /// loaded snapshot at boot.
    #[must_use]
    pub fn manual_advance(&self) -> bool {
        self.manual_advance
    }

    /// The saved mixer volume as a 0.0–1.0 fraction — the file's `volume=`
    /// line, defaulting to half volume. The player owns this value, so it
    /// reads it back when saving and [`Self::apply_to`] restores it through
    /// `AppState::set_volume`'s clamp at boot.
    #[must_use]
    pub fn volume(&self) -> f32 {
        self.volume
    }

    /// The saved stereo balance as a -1.0 (left) to 1.0 (right) fraction —
    /// the file's `balance=` line, defaulting to center. The player owns this
    /// value, so it reads it back when saving and [`Self::apply_to`] restores
    /// it through `AppState::set_balance`'s clamp at boot.
    #[must_use]
    pub fn balance(&self) -> f32 {
        self.balance
    }

    /// The saved repeat toggle — the file's `repeat=` line, defaulting to
    /// off. The Repeat button and `--repeat` flip it; the player owns the
    /// value, so it reads back when saving and [`Self::apply_to`] restores
    /// it at boot.
    #[must_use]
    pub fn repeat(&self) -> bool {
        self.repeat
    }

    /// The saved shuffle toggle — the file's `shuffle=` line, defaulting to
    /// off. The Shuffle button and `--shuffle` flip it; the player owns it,
    /// so saving reads it back and [`Self::apply_to`] restores it at boot.
    #[must_use]
    pub fn shuffle(&self) -> bool {
        self.shuffle
    }

    /// The output device the user picked, if the settings file carries an
    /// `audio_device=` line. `None` means the host default. The player owns
    /// this value, so it reads it back when saving and restores it from the
    /// loaded snapshot at boot; [`Self::apply_to`] deliberately leaves the
    /// audio worker's device alone.
    #[must_use]
    pub fn audio_device(&self) -> Option<&str> {
        self.audio_device.as_deref()
    }

    /// Set the picked output device, or `None` for the host default. The
    /// player calls this on its fresh snapshot before saving; [`Self::apply_to`]
    /// deliberately leaves the audio worker's device alone.
    pub fn set_audio_device(&mut self, device: Option<String>) {
        self.audio_device = device;
    }

    /// The `.wsz` skin pack path from the file's `skin=` line, or `None` for
    /// the base skin. The launch reads it before the first view; the player
    /// owns this value, so [`Self::apply_to`] deliberately leaves it alone.
    #[must_use]
    pub fn skin(&self) -> Option<&str> {
        self.skin.as_deref()
    }

    /// Set the `.wsz` skin pack path, or `None` for the base skin. The player
    /// calls this on its fresh snapshot before saving; [`Self::apply_to`]
    /// deliberately leaves the value alone.
    pub fn set_skin(&mut self, skin: Option<String>) {
        self.skin = skin;
    }

    /// The last URL a `play_url` call played, if the settings file carries a
    /// `last_play_url=` line. The player owns this value, so it reads it back
    /// when saving and restores it from the loaded snapshot at boot;
    /// [`Self::apply_to`] deliberately leaves the UI-owned value alone.
    #[must_use]
    pub fn last_play_url(&self) -> Option<&str> {
        self.last_play_url.as_deref()
    }

    /// Set the last played URL, or `None` when no URL has played. The player
    /// calls this on its fresh snapshot before saving; [`Self::apply_to`]
    /// deliberately leaves the UI-owned value alone.
    pub fn set_last_play_url(&mut self, url: Option<String>) {
        self.last_play_url = url;
    }

    /// The top-level browse list the library reopens on. The player owns this
    /// value; the player writes it on save and restores it from the loaded
    /// snapshot at boot.
    #[must_use]
    pub fn library_view(&self) -> LibraryView {
        self.library_view
    }

    /// Set the top-level browse list. The player calls this on its fresh
    /// snapshot before saving; [`Self::apply_to`] deliberately leaves the
    /// UI-owned value alone.
    pub fn set_library_view(&mut self, view: LibraryView) {
        self.library_view = view;
    }

    /// Whether the saved equalizer state has the equalizer processing on. The
    /// snapshot carries it straight from the player's state, and `apply_to`
    /// restores it.
    #[must_use]
    pub fn eq_enabled(&self) -> bool {
        self.eq_enabled
    }

    /// Whether the saved equalizer state has AUTO on. The snapshot carries it
    /// straight from the player's state, and `apply_to` restores it.
    #[must_use]
    pub fn eq_auto(&self) -> bool {
        self.eq_auto
    }

    /// The saved equalizer preamp gain in decibels. The snapshot carries it
    /// straight from the player's state, and `apply_to` restores it.
    #[must_use]
    pub fn eq_preamp(&self) -> f32 {
        self.eq_preamp
    }

    /// The saved equalizer band gains in decibels, low frequency to high, in
    /// the file's 0-based `eq_band_0`..`eq_band_9` order. The snapshot carries
    /// them straight from the player's state, and `apply_to` restores them.
    #[must_use]
    pub fn eq_bands(&self) -> &[f32; equalizer::BAND_COUNT] {
        &self.eq_bands
    }

    /// The built-in equalizer preset whose name the saved state persists, or
    /// `None` when no preset name is saved — a saved custom curve stores an
    /// empty `eq_preset=` value, and the bands still show that curve's gains.
    /// The snapshot carries it straight from the player's state, and
    /// `apply_to` restores it through `apply_eq_preset`.
    #[must_use]
    pub fn eq_preset(&self) -> Option<Preset> {
        self.eq_preset
    }

    /// The player's saved custom equalizer curves, in stored order. The
    /// player owns this value, so it overwrites it on its fresh snapshot
    /// before saving and restores it from the loaded snapshot at boot.
    #[must_use]
    pub fn eq_custom_presets(&self) -> &[CustomPreset] {
        &self.eq_custom_presets
    }

    /// Set the saved custom equalizer curves. The player calls this on its
    /// fresh snapshot before saving; [`Self::apply_to`] deliberately leaves
    /// the list alone.
    pub fn set_eq_custom_presets(&mut self, presets: Vec<CustomPreset>) {
        self.eq_custom_presets = presets;
    }

    /// The song lists the player saved through the browse `Save list`
    /// button, in saved order. The player owns this value, so it overwrites
    /// it on its fresh snapshot before saving and restores it from the loaded
    /// snapshot at boot.
    #[must_use]
    pub fn saved_playlists(&self) -> &[SavedPlaylist] {
        &self.saved_playlists
    }

    /// The Apple Music playlist id each saved list's signed-in save created,
    /// keyed by the list's current stored name. The player owns this value,
    /// so it overwrites it on its fresh snapshot before saving and restores
    /// it from the loaded snapshot at boot; [`Self::apply_to`] deliberately
    /// leaves it alone.
    #[must_use]
    pub fn saved_playlist_remotes(&self) -> &BTreeMap<String, String> {
        &self.saved_playlist_remotes
    }

    /// Set the saved song lists. The player calls this on its fresh snapshot
    /// before saving; [`Self::apply_to`] deliberately leaves the list alone.
    /// Accepts a fresh vector or an already-shared one, so a save that did not
    /// change the lists can hand over the previous snapshot's handle.
    pub fn set_saved_playlists(&mut self, playlists: impl Into<Arc<Vec<SavedPlaylist>>>) {
        self.saved_playlists = playlists.into();
    }

    /// Set the saved lists' remote Apple Music playlist ids. The player calls
    /// this on its fresh snapshot before saving; [`Self::apply_to`]
    /// deliberately leaves the map alone.
    pub fn set_saved_playlist_remotes(&mut self, remotes: BTreeMap<String, String>) {
        self.saved_playlist_remotes = remotes;
    }

    /// Move the four player-owned list fields out of this snapshot.
    ///
    /// The persist path calls this when the saved lists already equal the
    /// player's, so the new snapshot can share the values instead of cloning
    /// the player's — a saved list's id vector can grow to a whole library
    /// page, and a save triggered by an unrelated value (a volume step, a
    /// resume position) must not copy every such vector. The saved-playlist
    /// vector is behind an [`Arc`], so it is cloned by handle, not contents.
    /// A later save replaces this snapshot wholesale, so leaving the curves
    /// and remotes empty here is not observable; `recently_played` and
    /// `bookmarks` are rebuilt by the caller.
    pub(crate) fn take_player_lists(&mut self) -> PlayerLists {
        (
            std::mem::take(&mut self.eq_custom_presets),
            Arc::clone(&self.saved_playlists),
            std::mem::take(&mut self.saved_playlist_remotes),
            std::mem::take(&mut self.bookmarks),
        )
    }

    /// The signed-out Recently Played list's song ids, newest first — the
    /// order the list is shown in. Ids arrived with by the player (an id the
    /// library no longer answers is dropped at restore time) are kept
    /// verbatim here, like a saved list's ids are. The player owns this
    /// value, so it overwrites it on its fresh snapshot before saving and
    /// restores it at boot like the other player-owned values;
    /// [`Self::apply_to`] deliberately leaves it alone.
    #[must_use]
    pub fn recently_played(&self) -> &[String] {
        &self.recently_played
    }

    /// Set the signed-out Recently Played list's ids, newest first. The
    /// player calls this on its fresh snapshot before saving;
    /// [`Self::apply_to`] deliberately leaves the list alone.
    pub fn set_recently_played(&mut self, ids: Vec<String>) {
        self.recently_played = ids;
    }

    /// The Play URL panel's saved stream URLs, in saved order, oldest first,
    /// including URLs never played. Saved and restored by the player on its
    /// snapshot like the other player-owned values; [`Self::apply_to`] leaves
    /// it alone.
    #[must_use]
    pub fn bookmarks(&self) -> &[String] {
        &self.bookmarks
    }

    /// Set the saved stream URLs, oldest first. The player calls this on its
    /// fresh snapshot before saving; [`Self::apply_to`] deliberately leaves
    /// the list alone.
    pub fn set_bookmarks(&mut self, bookmarks: Vec<String>) {
        self.bookmarks = bookmarks;
    }

    /// The user's per-song notes, keyed by song id in the map's order — the
    /// file's `note-<song-id>=<one line>` rows, held verbatim as loaded: the
    /// loader skips and reports an empty-id or empty-value row, and a
    /// repeated id is the later row.
    #[must_use]
    pub fn saved_notes(&self) -> &BTreeMap<String, String> {
        &self.notes
    }
}
