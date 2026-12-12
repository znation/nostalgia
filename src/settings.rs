//! The user's mixer and equalizer settings, persisted across launches.
//!
//! [`Settings`] is a small snapshot of the values the player keeps while it runs: the mixer and
//! equalizer values held in [`AppState`] (volume, balance, the Repeat, Shuffle, and Manual
//! playlist advance flags, the equalizer's on/off and AUTO states, preamp, band gains, and
//! selected preset), the last-played track id, its whole-second resume position, and the user's
//! per-song notes, plus the UI-owned values the player restores from the file: the equalizer's
//! saved custom presets, the Now Playing readout's elapsed/remaining mode, the visualizer's
//! spectrum/scope/off mode, the title's autoscroll choice and format, the equalizer and library
//! panels' shown/hidden choices, the playlist and visualization windows' open states and last
//! positions, the always-on-top flag, the window-shade mode, the main window's last screen
//! position, the library's top-level browse list, the player's saved playlists and recently-played
//! track ids, the fade-out length, the keyboard overrides, the chosen output device and `.wsz`
//! skin path, and the saved `MusicKit` sign-in's user token. The mixer and equalizer values, the
//! last-played track id, its resume position, and the per-song notes live in [`AppState`]; every
//! other value except the `MusicKit` token lives on the UI's `WinampPlayer` (the token lives
//! behind its [`crate::apple_music::AppleMusicService`] session), so the player sets it on its
//! snapshot before saving and restores it after loading. The file-backed store lives in
//! [`file_store`], the text format in the private `text` module, the writer seam in [`seam`], and
//! [`writer::BackgroundWriter`] runs the blocking write on a worker thread in production.
//!
//! [`file_store::FileStore`] loads the snapshot from a line-based text file
//! at startup and rewrites it whenever the UI changes one of those values.
//! The playback position is persisted only as the current track's whole-second
//! `resume-<song-id>=<seconds>` line, so a relaunch can seek a fresh preview
//! there; any browse level below the top-level list, the search box, and the
//! window's size are deliberately not persisted.

pub mod atomic_write;
pub mod cache;
pub mod file_store;
pub mod keymap;
pub mod library_view;
pub mod seam;
mod secret;
mod text;
pub mod visualizer_mode;
pub mod writer;

use std::collections::BTreeMap;

use crate::equalizer::{self, CustomPreset, Preset};
use crate::state::AppState;
use keymap::Keymap;
use library_view::LibraryView;
use secret::Secret;
pub use visualizer_mode::VisualizerMode;

/// The default length, in seconds, of the Shift+V fade-out: the value used
/// when the settings file carries no `fade_out_secs=` line and by
/// [`Settings::default`].
pub const DEFAULT_FADE_OUT_SECS: u8 = 2;

/// The shortest fade-out a saved `fade_out_secs=` line may name and the
/// Preferences panel may submit.
pub const MIN_FADE_OUT_SECS: u8 = 1;

/// The longest fade-out a saved `fade_out_secs=` line may name and the
/// Preferences panel may submit.
pub const MAX_FADE_OUT_SECS: u8 = 10;

/// A song list the user saved from the browse view's `Save list` button, by
/// name, through the naming panel. It stores only the song ids in showing
/// order — the same ids a row press resolves to `play_track` — because the
/// song rows come back through `resolve_song` at open time, and a saved list
/// opened after a relaunch shows whatever the library still answers.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedPlaylist {
    /// The display name the Playlists view renders it under.
    pub name: String,
    /// The showing list's song ids, in showing order.
    pub song_ids: Vec<String>,
}

/// The persisted values the next launch restores: the mixer and equalizer
/// subset of [`AppState`], the last-played track id, its resume position, and
/// the user's per-song notes, plus the UI-owned values the player copies onto
/// the snapshot and restores from it at boot.
///
/// The fields are private; build a state-backed snapshot with [`Settings::from_state`] and restore
/// it with [`Settings::apply_to`]. The player also owns the custom presets, saved playlists,
/// recently-played ids, the `MusicKit` token, the readout and visualizer modes, autoscroll, the
/// title format, keyboard overrides and fade length, panel visibility, the extra windows' open
/// states, positions and playlist shade, always-on-top, shade, `library_view`, the audio device,
/// and the skin:
/// `from_state` leaves them at their defaults — empty lists, elapsed, the spectrum visualizer, an
/// autoscrolling title with the built-in naming, the classic keyboard table, the default fade
/// length, both panels shown, both extra windows closed, an unpinned, unshaded window with no
/// known position, Artists, the host's default output device, the base skin, and no token — and
/// the player overwrites them from its own values (the token through its
/// [`crate::apple_music::AppleMusicService`]) before saving. `current_track` is the last-played
/// track id, held in [`AppState`]: the snapshot carries it straight from the state, and `apply_to`
/// restores the track stopped with a blank elapsed readout, the state Stop leaves, and carries the
/// whole-second resume position ([`AppState::resume_positions`]) as the file's
/// `resume-<id>=<seconds>` line, replayed into the next launch's state; [`AppState::notes`]
/// likewise rides straight through. `Default` mirrors [`AppState::default`] plus that UI-owned
/// group's starting values, so if one starting value changes the other must change with it.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    volume: f32,
    balance: f32,
    current_track: Option<String>,
    repeat: bool,
    shuffle: bool,
    manual_advance: bool,
    eq_enabled: bool,
    eq_auto: bool,
    eq_preamp: f32,
    eq_bands: [f32; equalizer::BAND_COUNT],
    eq_preset: Option<Preset>,
    eq_custom_presets: Vec<CustomPreset>,
    saved_playlists: Vec<SavedPlaylist>,
    /// The Apple Music playlist id each saved list's signed-in save created,
    /// keyed by the list's current stored name. A list with no successful
    /// signed-in create has no entry; renaming a list moves its entry and
    /// deleting it removes the entry. The player owns this map, so it
    /// overwrites it on its fresh snapshot before saving and restores it from
    /// the loaded snapshot at boot, like [`Self::saved_playlists`].
    saved_playlist_remotes: BTreeMap<String, String>,
    /// The signed-out Recently Played list's song ids in play order, newest
    /// first — the order the Recently Played view shows — so a relaunch
    /// picks the list up where the last signed-out run left it.
    recently_played: Vec<String>,
    time_display_remaining: bool,
    visualizer_mode: VisualizerMode,
    autoscroll: bool,
    eq_panel_visible: bool,
    library_panel_visible: bool,
    /// Whether the separate playlist editor window is open. The player owns
    /// this value, so it reads it back when saving and restores it from the
    /// loaded snapshot at boot, reopening the window when it holds.
    playlist_window_visible: bool,
    /// Whether the separate playlist editor window was rolled up when the
    /// snapshot was saved. The player owns this value, so it reads it back
    /// when saving and restores it from the loaded snapshot at boot, opening
    /// the window as the shade strip when it holds.
    playlist_window_shaded: bool,
    /// Whether the separate visualization window was open when the snapshot
    /// was saved. The player owns this value: it copies its open-window
    /// state onto the snapshot before saving, and the boot restore reopens
    /// the window from the loaded snapshot.
    visualization_window_visible: bool,
    always_on_top: bool,
    shade: bool,
    window_position: Option<(f32, f32)>,
    /// The playlist editor window's last reported screen position, if one
    /// was saved. The player owns this value, so it reads it back when saving
    /// and restores it from the loaded snapshot at boot, like
    /// [`Self::window_position`] for the main window.
    playlist_window_position: Option<(f32, f32)>,
    /// The playlist editor window's last reported unshaded size, if it differs
    /// from the 550×320 default. The player owns this value, so it reads it
    /// back when saving and restores it from the loaded snapshot at boot; the
    /// target-size clamp keeps a saved size below the minimum on screen.
    playlist_window_size: Option<(f32, f32)>,
    /// The visualization window's last reported screen position, if one was
    /// saved. The player owns this value, so it reads it back when saving
    /// and restores it from the loaded snapshot at boot, like
    /// [`Self::playlist_window_position`] for the playlist editor window.
    visualization_window_position: Option<(f32, f32)>,
    /// The visualization window's last reported windowed size, if it differs
    /// from the 480×270 default. The player owns this value, so it reads it
    /// back when saving and restores it from the loaded snapshot at boot; the
    /// open path raises a saved size to the 240×135 minimum.
    visualization_window_size: Option<(f32, f32)>,
    library_view: LibraryView,
    /// The resume position, in whole seconds, the current track reached,
    /// keyed by song id — the state's [`AppState::resume_positions`] carried
    /// straight through, so the file keeps the `resume-<song-id>=<seconds>`
    /// line and the boot `apply_to` replays it into the next launch's state.
    resume_positions: BTreeMap<String, u64>,
    /// The user's per-song notes, keyed by song id — the file's
    /// `note-<song-id>=<one line>` rows, shown by the File info panel and
    /// written by its `Edit note` box. Held in [`AppState`] like
    /// [`AppState::resume_positions`], so the snapshot carries the whole map
    /// straight through and `apply_to` restores it into the next launch's
    /// state.
    notes: BTreeMap<String, String>,
    /// The user's track-name format from the file's `title_format=` line, or
    /// `None` for the built-in `<number><artist> - <title>` naming. Free
    /// text; the tokens (`%a`, `%t`, `%n`, `%l`, `%b`, `%y`, `%g`, `%c`, `%d`,
    /// `%r`, `%%`) are
    /// the presentation layer's job, so the codec stores the value verbatim. The player owns
    /// this value, so it reads it back when saving and restores it from the
    /// loaded snapshot at boot.
    title_format: Option<String>,
    /// The user's `key-<action>=<keysym>` overrides of the classic keyboard
    /// table, keyed by action name. Empty keeps every classic binding. The
    /// player owns this value (there is no menu editor, so the settings file
    /// is its only editor), so it reads it back when saving and restores it
    /// from the loaded snapshot at boot, like [`Self::title_format`].
    keymap: Keymap,
    /// How many seconds the Shift+V fade-out takes, from the file's
    /// `fade_out_secs=` line. The player owns this value, so it reads it back
    /// when saving and restores it from the loaded snapshot at boot;
    /// [`Self::apply_to`] deliberately leaves the UI-owned value alone. A
    /// value outside [`MIN_FADE_OUT_SECS`]..=[`MAX_FADE_OUT_SECS`] is
    /// unusable, so the parser keeps the default instead.
    fade_out_secs: u8,
    /// The output device the user picked, from the file's `audio_device=`
    /// line, or `None` for the host default. A free-text device name, stored
    /// verbatim like [`Self::title_format`]; the player owns this value, so
    /// it reads it back when saving and restores it from the loaded snapshot
    /// at boot. The audio worker matches it against the host's enumerated
    /// names, and a name no device answers is reported while the default
    /// keeps playing.
    audio_device: Option<String>,
    /// The `.wsz` skin pack path from the file's `skin=` line, or `None` for
    /// the base skin. A hand-edit: the launch palette loader reads it before
    /// the first view, and the player writes it back verbatim. The UI owns
    /// this value, so [`Self::apply_to`] leaves it alone.
    skin: Option<String>,
    /// The last URL a `play_url` call played, from the file's
    /// `last_play_url=` line, or `None` before any URL succeeds. Free text,
    /// stored verbatim; the player owns this value, so it reads it back when
    /// saving and restores it from the loaded snapshot at boot, and
    /// [`Self::apply_to`] deliberately leaves it alone.
    last_play_url: Option<String>,
    /// Wrapped in [`Secret`] so printing a `Settings` snapshot — an
    /// `assert_eq!` failure, a log line, a panic payload — cannot leak the
    /// sign-in credential. The accessors below still hand out the value.
    music_kit_user_token: Secret,
}

impl Default for Settings {
    /// The same starting values as [`AppState::default`]: half volume, a
    /// centered balance, no track loaded, the toggles off, and the equalizer
    /// off with AUTO off, a flat curve, and no preset, plus the UI-owned
    /// group's defaults — elapsed, the spectrum visualizer, an autoscrolling
    /// title with the built-in naming, the classic keyboard table, the default
    /// fade length, both panels shown, both extra windows closed, an unpinned,
    /// unshaded window with no known position, Artists, the host's default
    /// output device, the base skin, and no token. A missing or unreadable
    /// settings file starts here.
    fn default() -> Self {
        Self {
            volume: 0.5,
            balance: 0.0,
            current_track: None,
            repeat: false,
            shuffle: false,
            manual_advance: false,
            eq_enabled: false,
            eq_auto: false,
            eq_preamp: 0.0,
            eq_bands: [0.0; equalizer::BAND_COUNT],
            eq_preset: None,
            eq_custom_presets: Vec::new(),
            saved_playlists: Vec::new(),
            saved_playlist_remotes: BTreeMap::new(),
            recently_played: Vec::new(),
            time_display_remaining: false,
            visualizer_mode: VisualizerMode::Spectrum,
            autoscroll: true,
            eq_panel_visible: true,
            library_panel_visible: true,
            playlist_window_visible: false,
            playlist_window_shaded: false,
            visualization_window_visible: false,
            always_on_top: false,
            shade: false,
            window_position: None,
            playlist_window_position: None,
            playlist_window_size: None,
            visualization_window_position: None,
            visualization_window_size: None,
            library_view: LibraryView::Artists,
            resume_positions: BTreeMap::new(),
            notes: BTreeMap::new(),
            title_format: None,
            keymap: Keymap::default(),
            fade_out_secs: DEFAULT_FADE_OUT_SECS,
            audio_device: None,
            skin: None,
            last_play_url: None,
            music_kit_user_token: Secret::none(),
        }
    }
}

impl Settings {
    /// Build the persisted snapshot of `state`, reading its public flags and
    /// its getters for the private clamped values.
    #[must_use]
    pub fn from_state(state: &AppState) -> Self {
        Self::from_state_with_maps(state, state.resume_positions.clone(), state.notes.clone())
    }

    /// Build the same snapshot as [`Self::from_state`] but leave the two
    /// state-owned maps, [`Self::resume_positions`] and [`Self::notes`], empty.
    /// The persist path compares those maps by reference against the state and
    /// clones them onto the snapshot only when a save is actually due, so a
    /// message that changes nothing does not copy a note map that grows with
    /// the library. A caller that does save must fill them in.
    #[must_use]
    pub(crate) fn from_state_without_state_maps(state: &AppState) -> Self {
        Self::from_state_with_maps(state, BTreeMap::new(), BTreeMap::new())
    }

    fn from_state_with_maps(
        state: &AppState,
        resume_positions: BTreeMap<String, u64>,
        notes: BTreeMap<String, String>,
    ) -> Self {
        Self {
            volume: state.volume(),
            balance: state.balance(),
            current_track: state.current_track.clone(),
            repeat: state.repeat,
            shuffle: state.shuffle,
            manual_advance: state.manual_advance,
            eq_enabled: state.eq_enabled,
            eq_auto: state.eq_auto,
            eq_preamp: state.eq_preamp(),
            eq_bands: state.eq_bands(),
            eq_preset: state.eq_preset(),
            // The player's own saved list: `AppState` does not hold it, so the
            // player overwrites it before saving, like the UI-owned flags
            // below.
            eq_custom_presets: Vec::new(),
            // The player's saved song lists and played ids: same UI-owned
            // rule as the saved curves above.
            saved_playlists: Vec::new(),
            saved_playlist_remotes: BTreeMap::new(),
            recently_played: Vec::new(),
            time_display_remaining: false,
            visualizer_mode: VisualizerMode::Spectrum,
            autoscroll: true,
            eq_panel_visible: true,
            library_panel_visible: true,
            playlist_window_visible: false,
            playlist_window_shaded: false,
            visualization_window_visible: false,
            always_on_top: false,
            shade: false,
            window_position: None,
            playlist_window_position: None,
            playlist_window_size: None,
            visualization_window_position: None,
            visualization_window_size: None,
            library_view: LibraryView::Artists,
            resume_positions,
            notes,
            // The player's title format, keyboard overrides, and fade length:
            // same UI-owned rule as the flags below, `apply_to` deliberately
            // leaves them alone.
            title_format: None,
            keymap: Keymap::default(),
            fade_out_secs: DEFAULT_FADE_OUT_SECS,
            audio_device: None,
            skin: None,
            last_play_url: None,
            music_kit_user_token: Secret::none(),
        }
    }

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
    /// value, so it reads it back when saving and restores it from the loaded
    /// snapshot at boot.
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

    /// The user's track-name format, if the settings file carries a
    /// `title_format=` line. The player owns this value, so it reads it back
    /// when saving and restores it from the loaded snapshot at boot;
    /// [`Self::apply_to`] deliberately leaves the UI-owned value alone.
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
    /// value, so it reads it back when saving and restores it from the loaded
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

    /// Restore this snapshot into `state`.
    ///
    /// The private values go through the state's clamped setters
    /// (`set_volume`, `set_balance`, `set_eq_preamp`, and `set_eq_band`), so a
    /// hand-edited file cannot push the state out of range. An applied preset
    /// is restored last through `apply_eq_preset`, after the per-band writes
    /// have cleared the selection. The AUTO flag and the last-played track id
    /// (`current_track`, held in [`AppState`]) are plain restored fields: the
    /// track comes back stopped with a blank elapsed readout.
    /// The UI-owned readout mode, visualizer
    /// choice, panel choices, always-on-top flag, shade mode, window
    /// position, and browse list are deliberately left alone.
    pub fn apply_to(&self, state: &mut AppState) {
        state.set_volume(self.volume);
        state.set_balance(self.balance);
        state.current_track = self.current_track.clone();
        state.resume_positions = self.resume_positions.clone();
        state.notes = self.notes.clone();
        state.repeat = self.repeat;
        state.shuffle = self.shuffle;
        state.manual_advance = self.manual_advance;
        state.eq_enabled = self.eq_enabled;
        state.eq_auto = self.eq_auto;
        state.set_eq_preamp(self.eq_preamp);
        for (band, gain) in self.eq_bands.iter().enumerate() {
            state.set_eq_band(band, *gain);
        }
        if let Some(preset) = self.eq_preset {
            state.apply_eq_preset(preset);
        }
        // The saved customs deliberately apply nothing: the applied curve
        // comes back through the `eq_preamp`/`eq_band_*` lines above, and the
        // list only re-feeds the pick list through the player's restored
        // value (`adopt_saved_settings`), exactly like the UI-owned flags
        // `apply_to` leaves alone.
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

    /// The saved resume positions, keyed by song id, in id order. Held in
    /// [`AppState`] like the last-played track, so the snapshot carries it
    /// straight through [`Self::from_state`] and [`Self::apply_to`] restores
    /// it into the next launch's state; the player reads it back to assert
    /// what the save wrote.
    #[must_use]
    pub fn resume_positions(&self) -> &BTreeMap<String, u64> {
        &self.resume_positions
    }

    /// The user's per-song notes, keyed by song id, in id order. Held in
    /// [`AppState`] like the resume positions, so the snapshot carries the
    /// whole map straight through [`Self::from_state`] and [`Self::apply_to`]
    /// restores it into the next launch's state; the File info panel reads it
    /// for its `Notes:` line and its `Edit note` box.
    #[must_use]
    pub fn notes(&self) -> &BTreeMap<String, String> {
        &self.notes
    }

    /// Set the state-owned resume positions on a snapshot built by
    /// [`Self::from_state_without_state_maps`], which leaves them empty until
    /// a save is due.
    pub(crate) fn set_resume_positions(&mut self, positions: BTreeMap<String, u64>) {
        self.resume_positions = positions;
    }

    /// Set the state-owned notes on a snapshot built by
    /// [`Self::from_state_without_state_maps`], which leaves them empty until
    /// a save is due.
    pub(crate) fn set_notes(&mut self, notes: BTreeMap<String, String>) {
        self.notes = notes;
    }

    /// Move the two state-owned maps out of this snapshot.
    ///
    /// The persist path calls this when the saved maps already equal the
    /// state's, so the new snapshot can take the values instead of cloning
    /// the state's maps. A later save replaces this snapshot wholesale, so
    /// leaving the fields empty here is not observable.
    pub(crate) fn take_state_maps(&mut self) -> (BTreeMap<String, u64>, BTreeMap<String, String>) {
        (
            std::mem::take(&mut self.resume_positions),
            std::mem::take(&mut self.notes),
        )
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

    /// Returns whether every setting except the four player-owned list
    /// fields (`eq_custom_presets`, `saved_playlists`,
    /// `saved_playlist_remotes` and `recently_played`) matches `other`.
    ///
    /// The caller compares those lists by reference first, so a message that
    /// changes no scalar and no list decides without cloning any of them. The
    /// destructuring below is exhaustive on purpose: a field added to
    /// [`Settings`] fails to compile here until it is compared.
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
    fn merged_with(&self, base: &Self, theirs: &Self) -> Self {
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

    /// Set the saved song lists. The player calls this on its fresh snapshot
    /// before saving; [`Self::apply_to`] deliberately leaves the list alone.
    pub fn set_saved_playlists(&mut self, playlists: Vec<SavedPlaylist>) {
        self.saved_playlists = playlists;
    }

    /// Set the saved lists' remote Apple Music playlist ids. The player calls
    /// this on its fresh snapshot before saving; [`Self::apply_to`]
    /// deliberately leaves the map alone.
    pub fn set_saved_playlist_remotes(&mut self, remotes: BTreeMap<String, String>) {
        self.saved_playlist_remotes = remotes;
    }

    /// Move the three player-owned list fields out of this snapshot.
    ///
    /// The persist path calls this when the saved lists already equal the
    /// player's, so the new snapshot can take the values instead of cloning
    /// the player's — a saved list's id vector can grow to a whole library
    /// page, and a save triggered by an unrelated value (a volume step, a
    /// resume position) must not copy every such vector. A later save
    /// replaces this snapshot wholesale, so leaving the fields empty here is
    /// not observable; `recently_played` is rebuilt by the caller.
    pub(crate) fn take_player_lists(
        &mut self,
    ) -> (
        Vec<CustomPreset>,
        Vec<SavedPlaylist>,
        BTreeMap<String, String>,
    ) {
        (
            std::mem::take(&mut self.eq_custom_presets),
            std::mem::take(&mut self.saved_playlists),
            std::mem::take(&mut self.saved_playlist_remotes),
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

// This module's tests live in the sibling file `src/settings/tests.rs`.
#[cfg(test)]
mod tests;
