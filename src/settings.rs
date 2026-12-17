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
//! The state-backed snapshot and boot restore live in the private `snapshot` module, the
//! three-way field merge in `merge`, and the plain field accessors in `fields`.
//!
//! [`file_store::FileStore`] loads the snapshot from a line-based text file
//! at startup and rewrites it whenever the UI changes one of those values.
//! The playback position is persisted only as the current track's whole-second
//! `resume-<song-id>=<seconds>` line, so a relaunch can seek a fresh preview
//! there; any browse level below the top-level list, the search box, and the
//! window's size are deliberately not persisted.

pub mod atomic_write;
pub mod cache;
mod fields;
pub mod file_store;
pub mod keymap;
pub mod library_view;
mod merge;
pub mod seam;
mod secret;
mod snapshot;
mod text;
pub mod visualizer_mode;
pub mod writer;

use std::collections::BTreeMap;
use std::sync::Arc;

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

/// The most stream bookmarks the player adds before refusing a fresh one.
///
/// The Play URL panel's `Bookmark` button and the remote `bookmark` command
/// append to this list, and each entry becomes one `bookmark=<url>` line in
/// the settings file. A save over the file store's one-MiB cap is refused, so
/// an unbounded list would eventually make every later save refuse. Refusing
/// a fresh bookmark at this count, with [`MAX_BOOKMARK_URL_BYTES`] bounding
/// each URL, keeps the player's own additions well below that cap; it refuses
/// rather than evicting an older bookmark.
pub(crate) const MAX_BOOKMARKS: usize = 256;

/// The longest stream URL, in bytes, the player saves as a bookmark.
///
/// The URL is free text from the Play URL box or a remote `bookmark` command,
/// and it rides in the settings file as a `bookmark=<url>` line. Bounding each
/// URL, beside the [`MAX_BOOKMARKS`] count, keeps the player's own additions
/// from growing the file toward the loader's one-MiB limit; the bound is far
/// beyond any stream URL the player can fetch.
pub(crate) const MAX_BOOKMARK_URL_BYTES: usize = 2048;

/// The longest note text, in bytes, the player saves for a song.
///
/// A note is free text from the File info panel's `Edit note` box or a
/// remote `set-note` command, and it rides in the settings file as a
/// `note-<song-id>=` line. The file store refuses a save that would carry
/// the file over the loader's one-MiB read cap, so an unbounded note could
/// make every later save refuse; the `Edit note` submit refuses a trimmed
/// note over this bound with an inline note instead. The remote route needs
/// no refusal of its own: its wire line `set-note <text>` must fit the
/// remote-control command cap with the command name and the newline, so the
/// text it can carry is shorter than this bound (pinned by
/// `the_note_cap_sits_above_the_longest_note_the_wire_can_carry` in
/// `src/ipc/tests.rs`).
pub(crate) const MAX_NOTE_BYTES: usize = 4096;

/// The longest track-name format, in bytes, the player saves.
///
/// A format is free text from the Preferences panel's `Title format:` box or
/// a remote `set-title-format` command, and it rides in the settings file as a
/// `title_format=` line. The file store refuses a save that would carry the
/// file over the loader's one-MiB read cap, so an unbounded format could make
/// every later save refuse; the box's submit refuses a trimmed format over
/// this bound with an inline note instead. The remote route needs no refusal
/// of its own: its wire line `set-title-format <format>` must fit the
/// remote-control command cap with the command name and the newline, so the
/// text it can carry is shorter than this bound (pinned by
/// `the_title_format_cap_sits_above_the_longest_format_the_wire_can_carry` in
/// `src/ipc/tests.rs`).
pub(crate) const MAX_TITLE_FORMAT_BYTES: usize = 4096;

/// The longest saved-list and preset name, in bytes, the player saves.
///
/// A name is free text typed into the naming panels — Save list, ADD TO LIST,
/// Save preset, and the rename and delete boxes — or delivered by a remote
/// name-carrying command, and it rides in the settings file as a
/// `user_playlist=` or `eq_custom_preset=` line. The file store refuses a save
/// that would carry the file over the loader's one-MiB read cap, so an
/// unbounded name could make every later save refuse; the shared
/// `ui::naming::checked_name` rule every name-creating route passes through
/// refuses a trimmed name over this bound with an inline note instead. The
/// remote routes need no refusal of their own: a name rides a wire line that
/// must fit the remote-control command cap with the command name, its space,
/// and the newline, so the name it can carry is shorter than this bound
/// (pinned by `the_name_cap_sits_above_the_longest_name_the_wire_can_carry`
/// in `src/ipc/tests.rs`).
pub(crate) const MAX_NAME_BYTES: usize = 4096;

/// The longest stream URL, in bytes, the player plays directly and saves as
/// the last-played URL.
///
/// A URL is free text from the Play URL panel's box or a remote `play-url`
/// command, and a successful play stores it verbatim as a `last_play_url=`
/// line. The file store refuses a save that would carry the file over the
/// loader's one-MiB read cap, so an unbounded URL could make every later save
/// refuse; the panel's submit refuses a trimmed URL over this bound with an
/// inline note instead, before any play machinery runs. The remote route needs
/// no refusal of its own: its wire line `play-url <url>` must fit the
/// remote-control command cap with the command name, its space, and the
/// newline, so the URL it can carry is shorter than this bound (pinned by
/// `the_play_url_cap_sits_above_the_longest_url_the_wire_can_carry` in
/// `src/ipc/tests.rs`).
pub(crate) const MAX_PLAY_URL_BYTES: usize = 4096;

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
    /// Shared so cloning a snapshot for the background writer does not copy
    /// every saved list's id vector; the snapshot is replaced wholesale on a
    /// save, so sharing is unobservable.
    saved_playlists: Arc<Vec<SavedPlaylist>>,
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
    /// The stream URLs saved from the Play URL panel, in saved order, oldest
    /// first. A URL survives a relaunch even when it was never played. The
    /// player owns this list, so it overwrites it on its fresh snapshot before
    /// saving and restores it from the loaded snapshot at boot, like
    /// [`Self::recently_played`].
    bookmarks: Vec<String>,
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
    /// Shared for the same reason as `saved_playlists`: a per-second resume
    /// save clones the whole snapshot into the writer's mailbox, and the note
    /// map grows with the library.
    notes: Arc<BTreeMap<String, String>>,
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
    /// the base skin. Edited through the Preferences panel's `Skin file:` box
    /// or by hand: the launch palette loader reads it before the first view,
    /// and the player writes it back verbatim. The UI owns this value, so
    /// [`Self::apply_to`] leaves it alone.
    skin: Option<String>,
    /// The last URL a `play_url` call played, from the file's
    /// `last_play_url=` line, or `None` before any URL succeeds. Free text,
    /// stored verbatim; the player owns this value, so it reads it back when
    /// saving and restores it from the loaded snapshot at boot, and
    /// [`Self::apply_to`] deliberately leaves it alone. The Play URL panel's
    /// submit bounds what a play can store here at [`MAX_PLAY_URL_BYTES`].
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
            saved_playlists: Arc::new(Vec::new()),
            saved_playlist_remotes: BTreeMap::new(),
            recently_played: Vec::new(),
            bookmarks: Vec::new(),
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
            notes: Arc::new(BTreeMap::new()),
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

// This module's tests live in the sibling file `src/settings/tests.rs`.
#[cfg(test)]
mod tests;
