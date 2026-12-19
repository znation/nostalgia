//! The UI's app model: `WinampPlayer`, the state the iced loop reads and
//! mutates, and its construction. It owns the shared `AppState` handle and the
//! loaded browse lists; `persist` writes and adopts the settings snapshot,
//! `timers` decides which subscription timers must run, and `presentation`
//! resolves the model into the Now Playing strings and readout the views draw.
//! The root screen assembly lives in `screen`.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, atomic::AtomicU64};
use std::time::Duration;

use tokio::sync::Mutex;

/// The browse row id the Playlists view's sentinel rows for the player's
/// saved song lists carry. A pressed row whose id is this opens the saved
/// list; the real library rows never carry it, so the ordinary playlist
/// paths step aside on it.
pub(in crate::ui) const SAVED_PLAYLIST_ROW_ID: &str = "nostalgia-saved-playlist";

use crate::apple_music::AppleMusicService;
use crate::audio::{PlaybackFormat, Spectrum};
use crate::equalizer::CustomPreset;
use crate::library::{Album, Artist, Playlist, Song};
use crate::settings::SavedPlaylist;
use crate::settings::Settings;
use crate::settings::VisualizerMode;
use crate::settings::cache::BrowseCache;
use crate::settings::seam::SettingsWriter;
use crate::state::AppState;

use super::browse::BrowseList;
use super::composers::Composer;
use super::genres::Genre;
use super::handlers::window::{PLAYLIST_WINDOW_SIZE, VISUALIZATION_WINDOW_SIZE};
use super::years::Year;
use super::{Message, transport, views};

mod persist;
#[cfg(test)]
pub(in crate::ui) use persist::persist_run_count;
mod presentation;
mod timers;

/// How many LCD ticks a key or wheel nudge of a mixer level shows its readout:
/// one second at `MARQUEE_TICK`.
pub(in crate::ui) const MIXER_FLASH_TICKS: u8 = 4;

/// The app model the iced loop owns: the shared playback state, the Apple
/// Music service, the browse lists and their view state, the Now Playing
/// readouts and drag state, and the window flags and settings writer.
/// Handlers mutate it and the views read it; `update` dispatches each
/// `Message` to one of them.
pub(in crate::ui) struct WinampPlayer {
    /// The shared playback state the handlers mutate and the views read.
    pub(in crate::ui) state: Arc<Mutex<AppState>>,
    /// The Apple Music service the browse, sign-in, and playback handlers
    /// share.
    pub(in crate::ui) apple_music_service: AppleMusicService,
    /// The app window's id, resolved at boot by the main window's
    /// `iced::window::open` task. The custom title bar's window messages —
    /// drag, minimize, shade, and always-on-top — act on this window; a `None`
    /// (before the task resolves, or if it fails) makes their window calls
    /// no-ops. Close exits the daemon instead of acting on the window, so it
    /// needs no id.
    pub(in crate::ui) window_id: Option<iced::window::Id>,
    /// Whether the playlist editor window's open request has not resolved
    /// yet, holding the id that request will confirm. A quit that arrives now
    /// waits for `Message::WindowOpened` so it cannot exit inside iced's
    /// window-creation handler, which panics.
    pub(in crate::ui) playlist_window_opening: Option<iced::window::Id>,
    /// The visualization window's open request that has not resolved yet,
    /// held for the same deferred quit.
    pub(in crate::ui) visualization_window_opening: Option<iced::window::Id>,
    /// Whether a quit arrived while a secondary window was still opening and
    /// is waiting for that open to settle before exiting.
    pub(in crate::ui) quit_pending: bool,
    /// The playlist editor window's id while it is open, `None` while it is
    /// closed. `Message::TogglePlaylistWindow` opens one with
    /// `iced::window::open` and stores the returned id; `Message::WindowClosed`
    /// clears it when the window manager closes the window.
    pub(in crate::ui) playlist_window: Option<iced::window::Id>,
    /// Whether the playlist editor window is open. The PL button is sunken
    /// while it holds and a second press closes the window. The flag is set
    /// and cleared with [`Self::playlist_window`], saved with the settings,
    /// and restored at boot so a relaunch reopens the window.
    pub(in crate::ui) playlist_window_visible: bool,
    /// Whether the playlist editor window is rolled up into its 14px shade
    /// strip. Saved with the settings like the separate window's open state
    /// and position, so a relaunch and a close then reopen keep the strip.
    pub(in crate::ui) playlist_window_shaded: bool,
    /// The playlist editor window's unshaded size, initialized to
    /// [`PLAYLIST_WINDOW_SIZE`]. A window-system resize of the unshaded
    /// playlist window refreshes it, so a close and reopen in the same run
    /// keeps the size and shading keeps the width. Part 2 persists it.
    pub(in crate::ui) playlist_window_size: iced::Size,
    /// The visualization window's windowed size, initialized to
    /// [`VISUALIZATION_WINDOW_SIZE`]. A window-system resize of the windowed
    /// visualization window refreshes it, so closing and reopening it in the
    /// same run keeps the size, and the saved `visualization_window_size=`
    /// line restores it at the next launch.
    pub(in crate::ui) visualization_window_size: iced::Size,
    /// The visualization window's id while it is open, `None` while it is
    /// closed. `Message::ToggleVisualizationWindow` opens one with
    /// `iced::window::open` and stores the returned id;
    /// `Message::WindowClosed` clears it when the window manager closes the
    /// window. Its open state and screen position are saved with the settings
    /// and restored at boot, so a relaunch reopens the window where it was
    /// left.
    pub(in crate::ui) visualization_window: Option<iced::window::Id>,
    /// Whether the visualization window is in fullscreen mode. A double click
    /// on the field flips it and asks the window system to follow; Escape and
    /// every close path clear it, so the next open starts windowed.
    pub(in crate::ui) visualization_fullscreen: bool,
    /// Whether the window is rolled up into shade mode: `view` then renders
    /// only the title bar's single 14px shade bar, and the window is resized
    /// to [`views::SHADED_HEIGHT`]. The choice is saved and restored by
    /// `persist_settings_if_changed` and `adopt_saved_settings`, so a launch
    /// whose settings say shaded draws the rolled-up tree from the first view.
    pub(in crate::ui) shaded: bool,
    /// The window's last screen position reported by the window system, saved
    /// with the settings so the next launch opens there. `None` until a move
    /// event arrives (none do on Wayland).
    pub(in crate::ui) window_position: Option<(f32, f32)>,
    /// The generation of the main window's remembered position. The boot
    /// position query carries the epoch current when it was issued, and a
    /// main-window move bumps it; a query reply is applied only while its
    /// epoch still matches, so a late boot answer cannot replace a newer
    /// point. Not saved in settings.
    pub(in crate::ui) window_position_epoch: u64,
    /// The playlist editor window's last screen position reported by the
    /// window system, saved and restored independently of the main window's
    /// position. `None` until a move event arrives (none do on Wayland).
    pub(in crate::ui) playlist_window_position: Option<(f32, f32)>,
    /// The visualization window's last screen position reported by the window
    /// system, saved and restored independently of the main and playlist
    /// windows' positions. `None` until a move event arrives (none do on
    /// Wayland).
    pub(in crate::ui) visualization_window_position: Option<(f32, f32)>,
    /// Whether Control is held, tracked from modifier events so a click on Previous or Next can
    /// jump to the list's edge instead of stepping. Not saved in settings.
    pub(in crate::ui) control_held: bool,
    /// Whether Shift is held, tracked from modifier events so a Shift-click on Stop fades out.
    /// Not saved in settings.
    pub(in crate::ui) shift_held: bool,
    /// Whether the window is pinned above other windows. The LCD strip's `A`
    /// toggle and the `A` key flip it, and `update` schedules
    /// `iced::window::set_level` to match; `view` renders the strip's control
    /// sunken while it holds. It lives here rather than in `AppState` so the
    /// shaded frame can read it without the state lock.
    pub(in crate::ui) always_on_top: bool,
    /// The window's inner size captured just before the first shade, so
    /// unshading can restore it. `None` until the measurement lands.
    pub(in crate::ui) unshaded_size: Option<iced::Size>,
    /// The remote-control listener's message channel, or `None` when the
    /// socket could not be opened (no path resolved, another player owns it,
    /// or the platform has no Unix-domain sockets). `subscriptions` delivers
    /// its messages into iced; the lock is only held by that subscription's
    /// bridge thread while it waits for the next command.
    pub(in crate::ui) remote_commands:
        Option<Arc<std::sync::Mutex<std::sync::mpsc::Receiver<Message>>>>,
    /// Which browse level the library view is showing.
    pub(in crate::ui) current_view: CurrentView,
    /// The browse levels. Each `BrowseList` owns its rows, epoch, loading
    /// flag, error report, and request counter (see `browse`).
    pub(in crate::ui) artists: BrowseList<Artist>,
    /// The Albums level opened from an artist row.
    pub(in crate::ui) albums: BrowseList<Album>,
    /// The Songs level for the selected album, artist, group, flat list, or
    /// saved list.
    pub(in crate::ui) songs: BrowseList<Song>,
    /// The flat whole-library list behind the Artists view's All Songs button.
    pub(in crate::ui) all_songs: BrowseList<Song>,
    /// The flat whole-library album list behind the Artists view's All Albums
    /// button.
    pub(in crate::ui) all_albums: BrowseList<Album>,
    /// The library's recently added albums behind the Artists view's Recently
    /// Added button, newest first.
    pub(in crate::ui) recently_added: BrowseList<Album>,
    /// The user's recently played songs behind the Artists view's Recently
    /// Played button, most recent first.
    pub(in crate::ui) recently_played: BrowseList<Song>,
    /// The library's playlists behind the Artists view's Playlists button.
    pub(in crate::ui) playlists: BrowseList<Playlist>,
    /// The library's songs grouped by genre behind the Artists view's Genres button.
    pub(in crate::ui) genres: BrowseList<Genre>,
    /// The library's songs grouped by release year behind the Artists view's Years button.
    pub(in crate::ui) years: BrowseList<Year>,
    /// The library's songs grouped by composer behind the Artists view's Composers button.
    pub(in crate::ui) composers: BrowseList<Composer>,
    /// Which list the Songs view was opened from. `Album` returns to the per-artist Albums view on
    /// Back; `AllAlbums` returns to the flat All Albums view;
    /// `RecentlyAdded` returns to the Recently Added view;
    /// `Playlist` returns to the Playlists view. Set by the
    /// selection arm from the view that rendered the pressed row, so Back
    /// always steps to the level the row came from.
    pub(in crate::ui) songs_origin: SongsOrigin,
    /// The saved song list whose ids the loading shared songs list is
    /// resolving, with the request generation that resolution was issued
    /// under, when `songs_origin` is [`SongsOrigin::UserPlaylist`]. Set when a
    /// sentinel row opens and cleared when the resolution lands, so a
    /// deletion can invalidate exactly the reply for the list it removes
    /// instead of letting a late answer reopen a row that no longer exists.
    /// The generation keeps a superseded resolution from matching.
    pub(in crate::ui) resolving_saved_list: Option<(String, u64)>,
    /// The library search box's text, as typed. `Message::SearchChanged`
    /// stores each keystroke here and the search box renders it back; a submit
    /// trims it into the fetch's query.
    pub(in crate::ui) search_query: String,
    /// Whether the Songs view is showing the results of a library search
    /// rather than a browsed album. `Message::SearchSubmitted` sets it, and a
    /// browse step or `Back` clears it, so Back leaves the search for the
    /// artists list instead of the album the search was issued from.
    pub(in crate::ui) search_active: bool,
    /// Each played song's id mapped to its [`views::KnownTrack`] (playlist
    /// number prefix, title, artist, and formatted length), so the Now Playing
    /// bar can still name and time the playing track after the user browses to
    /// a different list (whose load replaces the visible song buffer). The
    /// `TrackSelected` arm records a track's number, title, artist, and
    /// formatted length when it is played, and `now_playing_label` /
    /// `now_playing_artist` / `now_playing_number` / `now_playing_time`
    /// resolve the per-frame bar with a single get instead
    /// of scanning a growing list on every frame. Recording on play — rather
    /// than folding every song of every loaded list into the map — keeps the
    /// map proportional to songs actually played and takes the per-list fold
    /// off the browse path. Only the current track's entry is ever read, so
    /// the latest play's completion prunes the map back to that entry (or
    /// clears it when nothing committed): without the prune the map would grow
    /// by one entry for every distinct track ever played. A completion whose
    /// play a newer selection superseded leaves the map alone — the newer
    /// selection's entry is still pending, and pruning to the older committed
    /// track would drop it.
    pub(in crate::ui) known_tracks: HashMap<String, views::KnownTrack>,
    /// The cover-art handles fetched for the File info panel, keyed by URL,
    /// including the URLs whose fetch failed so they are not retried on every
    /// open. `presentation::file_info_artwork` reads it for the open panel.
    pub(in crate::ui) artwork: crate::artwork::ArtworkCache,
    /// The tracks actually played, in play order, backing Previous while
    /// Shuffle is on. A committed `TrackPlayed` records the track; a shuffled
    /// Previous retraces it, and a list that no longer shows the previous
    /// entry falls back to sequential stepping.
    pub(in crate::ui) play_history: transport::PlayHistory,
    /// The songs whose plays committed while no session was stored, for the
    /// signed-out Recently Played list. A committed `TrackPlayed` records the
    /// song only while the session it was issued under is still current and no
    /// session is stored; a play under a session belongs to that account's own
    /// Recently Played reply, so the previous account's history cannot surface
    /// here after a sign-out — even one that lands between the play's issue and
    /// its completion. The
    /// list saves back through `persist_settings_if_changed` (the
    /// `recently_played=` line) and a launch's saved rows restore through
    /// the boot's `ResolveRecentlyPlayed`. Between the boot and the restore's
    /// answer this holds only the boot's mid-flight plays, and the
    /// `recently_played_restore_pending` flag makes a pre-answer persist
    /// compose the seed underneath them, so no persist before the answer
    /// erases the saved line.
    pub(in crate::ui) played_songs: transport::PlayedSongs,
    /// The saved signed-out Recently Played list's ids, newest first, the
    /// launch parsed and `adopt_saved_settings` seeded. They hold the
    /// snapshot for `persist_settings_if_changed` until the rows exist:
    /// with them saved, the first launch persist re-writes nothing, and an
    /// unanswerable id drops out when the answer shortens the list — the
    /// same class of guard that keeps a no-session run from erasing
    /// `music_kit_user_token=`. Not touched by `apply_to`.
    pub(in crate::ui) recently_played_seeded: Vec<String>,
    /// Whether the boot's restore of the saved signed-out Recently Played
    /// list is still in flight: `resolve_recently_played` sets it when it
    /// issues the resolve task, and `recently_played_resolved` clears it
    /// whatever the reply holds. While it stands, a play committed since the
    /// boot joins the seed in `persist_settings_if_changed`'s snapshot (the
    /// play's ids on top of the seed's) — without that, the pre-answer save
    /// would carry the play's rows alone and erase the seed's rows from the
    /// file until the reply lands.
    pub(in crate::ui) recently_played_restore_pending: bool,
    /// The songs played this Shuffle round, so a shuffled forward step
    /// plays each song of the showing list once before any repeats.
    pub(in crate::ui) shuffle_round: transport::ShuffleRound,
    /// How far an overlong Now Playing title has scrolled: the character
    /// offset `views::view_now_playing` windows the combined number, artist,
    /// and title line by.
    /// `Message::MarqueeTick` advances it unless a volume flash is counting
    /// down, and a `TrackSelected` resets it so a new song starts at the
    /// beginning of its title. The view ignores it whenever the line fits the
    /// LCD's character budget.
    pub(in crate::ui) marquee_offset: usize,
    /// The hand-scroll drag of an overlong Now Playing title while the left button is held, or
    /// `None`. The marquee timer pauses for its duration, and a new selection clears it.
    pub(in crate::ui) title_drag: Option<crate::ui::handlers::playback::title_drag::TitleDrag>,
    /// A song-list row drag in progress while the left button is held, or `None`. The press
    /// that starts it lives in `handlers::browse::selection::select_row`, and only on song-level
    /// lists; hover, drop, and cancel are handled in `handlers::browse::row_drag`, and the
    /// window-level pointer listener joins only while this is `Some`.
    pub(in crate::ui) row_drag: Option<crate::ui::handlers::browse::row_drag::RowDrag>,
    /// The loaded preview's last reported playback position, or `None` when no
    /// preview is loaded or the backend cannot answer. `Message::PlaybackPosition`
    /// stores it; the Now Playing bar reads it for the LCD time readout.
    /// Pause leaves it alone, so the bar keeps showing the paused player's
    /// frozen position.
    pub(in crate::ui) playback_position: Option<Duration>,
    /// The loaded preview's backend-reported sample rate and channel mode, or
    /// `None` when no preview is loaded or the backend cannot answer.
    /// `Message::PlaybackFormat` stores it; the LCD's small status row reads
    /// it, and a missing value omits the prefix and leaves both channel labels
    /// dim. Pause keeps it, while Stop and a new selection clear it through
    /// `reset_position_readout`.
    pub(in crate::ui) playback_format: Option<PlaybackFormat>,
    /// The loaded preview's own backend-reported length, or `None` when no
    /// preview is loaded or the backend cannot answer. `Message::PlaybackDuration`
    /// stores it; the seek bar spans this length, while the LCD's right edge
    /// keeps the catalog track's total. Stop and a new selection clear it
    /// through `reset_position_readout`.
    pub(in crate::ui) playback_duration: Option<Duration>,
    /// The paused elapsed readout's blink phase. `position_tick` toggles it on
    /// each poll while the transport is paused and holds it true whenever the
    /// transport is not paused. The view reads it only in the paused mode and
    /// draws the text transparent when it is false, keeping the row's bounds;
    /// while stopped, the view clears a current track's time readout regardless
    /// of this flag, keeping only the `--:--` placeholder.
    pub(in crate::ui) blink_visible: bool,
    /// The visualizer's bar levels: each band jumps to a louder reported level
    /// at once and otherwise falls at most 0.25 per spectrum reply, advanced by
    /// `views::next_spectrum_bars`; `None` when no preview is loaded or the
    /// backend cannot answer. The LCD's visualizer row reads it, and a missing value draws
    /// zero-height bars without changing the row's height. Pause keeps it, so
    /// the bars freeze at their last levels, while Stop and a new selection
    /// clear it through `reset_position_readout`.
    pub(in crate::ui) spectrum: Option<Spectrum>,
    /// The levels of the visualizer's peak markers: each band holds its
    /// highest recent level and drops back on each spectrum reply. It follows
    /// [`Self::spectrum`] (same reply guards, Pause freeze, Stop and selection
    /// clear), is not persisted, and starts as `None`.
    pub(in crate::ui) spectrum_peaks: Option<Spectrum>,
    /// Whether the LCD's indicator strip's V control lets the visualizer row
    /// draw the stored spectrum. `Message::ToggleVisualizer` flips it; hiding
    /// leaves [`Self::spectrum`] and the spectrum poll untouched, so showing
    /// the bars again draws the current ones. The choice is saved and restored
    /// by `persist_settings_if_changed` and `adopt_saved_settings`.
    pub(in crate::ui) visualizer_visible: bool,
    /// Whether the visible visualizer draws the oscilloscope instead of the
    /// spectrum's bars. Only meaningful while [`Self::visualizer_visible`]
    /// holds; hiding keeps the choice, so V shows the same drawing again.
    /// `Message::CycleVisualizerMode` (the row's click) walks
    /// spectrum → scope → hidden → spectrum; the saved mode is derived from
    /// the two flags and restored by `adopt_saved_settings`.
    pub(in crate::ui) visualizer_scope: bool,
    /// Whether the Now Playing title scrolls on its own while it is too long
    /// for the LCD's character budget. `Message::ToggleAutoscroll` (the
    /// OPTIONS menu's Autoscroll song name row) flips it; while false,
    /// [`Self::needs_marquee`] returns false so the marquee subscription
    /// stays out and `MarqueeTick` leaves [`Self::marquee_offset`] where it
    /// stopped — it does not reset — so turning autoscroll back on resumes
    /// the scroll from the stopped offset. The hand-scroll
    /// [`Self::title_drag`] and the LCD tick's mixer-flash and fade-out
    /// duties are untouched. The choice is saved and restored by
    /// `persist_settings_if_changed` and `adopt_saved_settings`, like
    /// [`Self::visualizer_visible`].
    pub(in crate::ui) marquee_autoscroll: bool,
    /// The user's track-name format the launch adopted from the saved
    /// settings file's `title_format=` line (`None` for the built-in
    /// `<number><artist> - <title>` naming). `window_title` and the Now
    /// Playing bar's label path resolve every current-track name through
    /// `presentation::format_track_text` with it, so the two cannot drift
    /// apart. The Preferences panel's title-format box edits it; it is saved
    /// and restored by `persist_settings_if_changed` and
    /// `adopt_saved_settings`, like [`Self::marquee_autoscroll`].
    pub(in crate::ui) title_format: Option<String>,
    /// The user's `key-<action>=<keysym>` overrides of the classic keyboard
    /// table, adopted from the saved snapshot at boot and handed to the
    /// keyboard subscription's mapper. There is no menu editor, so the
    /// settings file is its only editor; it is saved and restored by
    /// [`Self::persist_settings_if_changed`] and
    /// [`Self::adopt_saved_settings`], like [`Self::title_format`].
    pub(in crate::ui) keymap: crate::settings::keymap::Keymap,
    /// How many seconds Shift+V's fade-out takes, adopted from the settings
    /// file's `fade_out_secs=` line and edited by the Preferences panel. Each
    /// tick is `MARQUEE_TICK` (250 ms), so a fade takes `fade_out_secs * 4`
    /// ticks; it is saved and restored by `persist_settings_if_changed` and
    /// `adopt_saved_settings`, like [`Self::title_format`].
    pub(in crate::ui) fade_out_secs: u8,
    /// The output device the launch adopted from the settings file's
    /// `audio_device=` line (`None` for the host default), and the device the
    /// Preferences pick sets. It is saved and restored by
    /// [`Self::persist_settings_if_changed`] and [`Self::adopt_saved_settings`],
    /// like [`Self::fade_out_secs`].
    pub(in crate::ui) audio_device: Option<String>,
    /// The transient "Stop after current" one-shot: `Message::ToggleStopAfterCurrent`
    /// (Ctrl+V) flips it, and a natural preview end that finds it set stops
    /// playback instead of advancing and clears it. False at launch and never
    /// persisted; manual transports neither read nor clear it.
    pub(in crate::ui) stop_after_current: bool,
    /// Whether a re-authentication sign-in (the browse panel's `Sign in
    /// again` button after an auth-kind browse failure) is in flight.
    /// `Message::SignInAgain` sets it and issues the blocking flow as a task;
    /// `Message::SignInAgainFinished` clears it whatever the outcome, so a
    /// failed flow never leaves the button dead. While it holds, a second
    /// `SignInAgain` press is a no-op — the browser flow must not run twice
    /// concurrently. Never persisted and false at launch.
    pub(in crate::ui) sign_in_pending: bool,
    /// Whether the Preferences panel's `Sign out` row has cleared the saved
    /// session this run. The save path reads it to write no
    /// `music_kit_user_token=` line even while `saved_settings` still holds
    /// the token the launch adopted; a finished `Sign in again` clears it so
    /// a fresh session is always saved. False at launch and never persisted.
    pub(in crate::ui) signed_out: bool,
    /// Whether the save carrying the sign-out's token removal has been
    /// confirmed written. The persist path flushes that one save before the
    /// update returns, because the writer otherwise coalesces a burst for up
    /// to 500 ms and a process killed in that window would leave the token in
    /// the file. A failed flush leaves it false so the next changed save
    /// retries; a finished `Sign in again` resets it. False at launch and
    /// never persisted.
    pub(in crate::ui) sign_out_saved: bool,
    /// Whether the normal-mode `NOSTALGIA EQUALIZER` band and equalizer panel
    /// are drawn. `Message::ToggleEqualizerPanel` flips it; it is open on a
    /// first launch and is saved and restored by `persist_settings_if_changed`
    /// and `adopt_saved_settings`. It is a layout flag only: the EQ's on/off
    /// state, curve, and preset, and the audio they forward, are untouched, and
    /// hiding the section hands its height to the browse list without resizing
    /// the window.
    pub(in crate::ui) eq_panel_visible: bool,
    /// Whether the normal-mode library section — its `NOSTALGIA LIBRARY` band,
    /// browse buttons, search row, list, and footer — is drawn.
    /// `Message::ToggleLibraryPanel` flips it; it is open on a first launch and
    /// is saved and restored like [`Self::eq_panel_visible`]. It is a
    /// layout flag only: no playback, equalizer, browse, search, or selection
    /// state changes, and hiding the section does not resize the window.
    pub(in crate::ui) library_panel_visible: bool,
    /// Whether the transient About panel is drawn over the normal-mode tree.
    /// `Message::ToggleAbout` flips it; it is closed at launch and deliberately
    /// not persisted. Opening it while [`Self::shaded`] holds restores the
    /// window first, and `view` never draws it in shade mode. Opening it closes
    /// every other transient panel (see [`Self::close_transient_panels`]).
    pub(in crate::ui) about_visible: bool,
    /// Whether the transient options menu is drawn over the normal-mode tree.
    /// `Message::ToggleOptions` flips it; it is closed at launch and
    /// deliberately not persisted, because the menu only lists existing
    /// choices. Opening it while [`Self::shaded`] holds restores the window
    /// first, and `view` never draws it in shade mode. Opening it closes every
    /// other transient panel (see [`Self::close_transient_panels`]).
    pub(in crate::ui) options_visible: bool,
    /// Layout-only index into `OptionsRow::ALL`, reset when the menu opens.
    pub(in crate::ui) options_selected: usize,
    /// Layout-only index into the Sort panel's drawn rows — the
    /// `sort_rows_for` field rows plus the trailing `Close` row — reset when
    /// the panel opens, like `options_selected`.
    pub(in crate::ui) sort_menu_selected: usize,
    /// Layout-only index into the BOOKMARKS panel's saved URL rows, reset when
    /// the panel opens, like `sort_menu_selected`. A list that shrinks while
    /// the panel is open can leave it past the drawn rows; navigation clamps
    /// it back.
    pub(in crate::ui) bookmarks_selected: usize,
    /// Layout-only index into the BROWSE context menu's drawn rows — its
    /// `context_rows_for` action rows plus the trailing `Close` row — reset
    /// when the menu opens, like `options_selected`.
    pub(in crate::ui) browse_context_selected: usize,
    /// Whether the transient File info panel is drawn over the normal-mode
    /// tree. `Message::ToggleFileInfo` flips it; it is closed at launch and
    /// deliberately not persisted. Opening it closes every other transient
    /// panel (see [`Self::close_transient_panels`]).
    pub(in crate::ui) file_info_visible: bool,
    /// Whether the transient Edit note naming panel is drawn over the File
    /// info panel. `Message::ToggleNoteEdit` — the File info panel's `Edit
    /// note` button — flips it; the File info flag stays up underneath, so
    /// closing the box lands back on the panel. It is closed at launch and
    /// deliberately not persisted, like the panel it serves.
    pub(in crate::ui) note_edit_open: bool,
    /// The Edit note box's typed text, prefilled with the named track's saved
    /// note (an empty box when none is saved) each time it opens. Cleared
    /// when the File info panel closes; not persisted.
    pub(in crate::ui) note_edit_text: String,
    /// Why the Edit note box kept itself open on its last submit — the
    /// one-line note text a line break is refused with — or `None`. Set on a
    /// refusal and cleared on opening, on each keystroke, and on every close,
    /// like the other naming panels' refusal notes.
    pub(in crate::ui) note_edit_note: Option<&'static str>,
    /// The song id the Edit note box was opened for: [`Self::file_info_track_id`]
    /// resolved once when `Message::ToggleNoteEdit` opened it, and the id its
    /// submit saves the typed text under. Binding the id at open keeps a track
    /// advance (or a list refetch that drops the selection) from moving the
    /// note to another song while the box holds. Cleared with the box; not
    /// persisted.
    pub(in crate::ui) note_edit_track_id: Option<String>,
    /// The saved-note map's revision, bumped by every note write — the Edit
    /// note box's submit and the `--set-note` / `--clear-note` remotes, both
    /// through `save_note` — so the song lists' row cache rebuilds and the
    /// trailing ` N` note marker follows a save without navigating away and
    /// back. Transient: it starts at 0 each launch and is not persisted; the
    /// settings file format is unchanged.
    pub(in crate::ui) note_revision: u64,
    /// Whether the transient Jump to time panel is drawn over the normal-mode
    /// tree. `Message::ToggleJumpTime` flips it; it is closed at launch and
    /// deliberately not persisted. Opening it closes every other transient
    /// panel (see [`Self::close_transient_panels`]).
    pub(in crate::ui) jump_time_visible: bool,
    /// The Jump to time panel's typed text, cleared each time it opens.
    pub(in crate::ui) jump_time_query: String,
    /// The Jump to time panel's inline note after a refused seek (`Type a
    /// time` for an empty box, `Use a time like 95 or 1:35` for an unparsable
    /// one), cleared when the panel opens or the text changes. Layout-only and
    /// not persisted, like [`Self::save_list_note`].
    pub(in crate::ui) jump_time_note: Option<&'static str>,
    /// Whether the transient Jump to File panel is drawn over the normal-mode
    /// showing song list. `Message::ToggleJumpFile` flips it; it is closed at
    /// launch and deliberately not persisted. Opening it closes every other
    /// transient panel (see [`Self::close_transient_panels`]). Navigation that
    /// changes the showing list clears it, so a panel left open cannot reappear
    /// over the next list.
    pub(in crate::ui) jump_file_visible: bool,
    /// The Jump to File panel's typed filter text, cleared each time it opens.
    pub(in crate::ui) jump_file_query: String,
    /// Whether the naming panel for saving the showing song list is drawn
    /// over the normal-mode screen. The browse button row's `Save list` button
    /// (`Message::ToggleSaveList`) opens and closes it; the Playlists row's
    /// `Rename list` opens it in rename mode. It is closed at launch and
    /// deliberately not persisted. Opening it closes every other transient
    /// panel (see [`Self::close_transient_panels`]).
    pub(in crate::ui) save_list_open: bool,
    /// The stored name of the saved list the open naming panel is renaming,
    /// or `None` while that panel saves a new list. Rename mode shares
    /// [`Self::save_list_open`], [`Self::save_list_name`], and
    /// [`Self::save_list_note`] with save mode, so only one naming panel
    /// exists at a time; [`Self::close_transient_panels`] and the Save list
    /// button's close clear it, and opening the button always leaves it
    /// `None` (save mode). Layout-only and not persisted.
    pub(in crate::ui) rename_list_target: Option<String>,
    /// The save-list panel's typed name, cleared each time it opens.
    pub(in crate::ui) save_list_name: String,
    /// Whether the transient Save preset naming panel is drawn over the
    /// normal-mode tree. The pick list's `Save preset…` row
    /// (`Message::ToggleSavePreset`) opens and closes it, while its
    /// `Rename preset…` and `Delete preset…` rows open it in their modes. It is
    /// closed at launch and deliberately not persisted. Opening it closes every
    /// other transient panel (see [`Self::close_transient_panels`]).
    pub(in crate::ui) save_preset_open: bool,
    /// The Save preset panel's typed name, cleared each time it opens.
    pub(in crate::ui) save_preset_name: String,
    /// The Save preset panel's inline note after a refused save (`Type a
    /// name`, `Already a preset`, or `Use it without a colon`), cleared when
    /// the panel opens or the name changes. Layout-only and not persisted.
    pub(in crate::ui) save_preset_note: Option<&'static str>,
    /// Whether the transient Sort panel is drawn over the normal-mode screen.
    /// `Message::ToggleSortMenu` — the browse button row's `Sort` button —
    /// flips it; it is closed at launch and deliberately not persisted, since
    /// the panel lists per-level sort choices and reorders nothing itself.
    /// Opening it closes every other transient panel (see
    /// [`Self::close_transient_panels`]).
    pub(in crate::ui) sort_menu_open: bool,
    /// Whether the transient equalizer preset menu is drawn over the
    /// normal-mode screen. A press on the equalizer's preset field or the
    /// Alt+P chord — `Message::ToggleEqPresetMenu` — flips it; it is closed at
    /// launch and deliberately not persisted, since it lists the current
    /// preset choices. Opening it closes every other transient panel (see
    /// [`Self::close_transient_panels`]).
    pub(in crate::ui) eq_preset_menu_open: bool,
    /// Layout-only index into the preset menu's drawn rows — the
    /// `crate::ui::views::equalizer::preset_choices` list the overlay draws —
    /// reset when the menu opens to the applied preset's row. The menu's rows
    /// rebuild every refresh (an AUTO song change can add or remove the
    /// Rename/Delete rows), so a list that changes while the menu is open can
    /// leave the index past the drawn rows; navigation and activation clamp it
    /// back.
    pub(in crate::ui) eq_preset_menu_selected: usize,
    /// Whether the transient browse context menu is drawn over the
    /// normal-mode screen. A row's right press (`Message::BrowseRowContext`) or
    /// `Message::OpenBrowseContext` (the Shift+F10 chord and the remote
    /// `--open-browse-context` command) opens it, and
    /// `Message::CloseBrowseContext` or any of its rows close it; it is closed
    /// at launch and deliberately not persisted, since it lists per-level
    /// actions and runs nothing itself. Opening it closes every other
    /// transient panel (see [`Self::close_transient_panels`]).
    pub(in crate::ui) browse_context_open: bool,
    /// The one row queued by the browse context menu's `Play next` row, or
    /// `None` when no row is queued. It binds the row to the song list
    /// revision that queued it — its view, that list's epoch, the row's
    /// index, and its song id — so a later step plays it only while all four
    /// still name the same row, and drops it otherwise. The next forward step
    /// consumes it; Previous never does. Layout-only and deliberately not
    /// persisted, so a relaunch has no pending row.
    pub(in crate::ui) play_next: Option<PlayNext>,
    /// The equalizer curves saved through the Save preset panel, in saved
    /// order. `SavePresetSubmitted` pushes one (replacing an existing save of
    /// the same name); the settings file carries them through the snapshot's
    /// `eq_custom_preset` lines, reloaded by [`Self::adopt_saved_settings`]
    /// and re-saved by [`Self::persist_settings_if_changed`]. Not held in
    /// [`AppState`]: an applied custom keeps the shared selection `None`, so
    /// the closed pick-list label reads `Custom` exactly as a hand-tuned
    /// curve does.
    pub(in crate::ui) custom_eq_presets: Vec<CustomPreset>,
    /// The stored name of the saved custom the pick list last applied, or
    /// `None` when a built-in or hand-tuned curve is live. It is layout state,
    /// not persisted, and only controls whether the pick list offers the
    /// `Rename preset…` and `Delete preset…` rows. A built-in pick or an AUTO
    /// preset clears it; a custom pick sets it; deleting or renaming that
    /// saved custom keeps it in step with the new name (or clears it when the
    /// preset is gone).
    pub(in crate::ui) applied_custom_preset: Option<String>,
    /// The stored name the `RENAME PRESET` panel is renaming, or `None` while
    /// the naming panel saves a new preset, deletes one, or is closed. Layout
    /// state, not persisted; closing any transient panel clears it.
    pub(in crate::ui) rename_preset_target: Option<String>,
    /// Whether the naming panel is drawn in delete mode (`DELETE PRESET`)
    /// for the saved custom named by [`Self::applied_custom_preset`]. Layout
    /// state, not persisted; opening the panel plain or in rename mode, and
    /// closing any transient panel, clears it.
    pub(in crate::ui) delete_preset_open: bool,
    /// The save-list naming panel's inline note after a refused save (`Type
    /// a name` or `Use it without a colon`), cleared when the panel opens or
    /// the name changes. Layout-only and not persisted.
    pub(in crate::ui) save_list_note: Option<&'static str>,
    /// Whether the transient Export list naming panel is drawn over the
    /// normal-mode screen. The OPTIONS menu's `Export list...` row
    /// (`Message::ToggleExportList`) opens and closes it. It is closed at
    /// launch and deliberately not persisted. Opening it closes every other
    /// transient panel (see [`Self::close_transient_panels`]).
    pub(in crate::ui) export_list_open: bool,
    /// The Export list panel's typed file path, cleared each time it opens.
    pub(in crate::ui) export_list_path: String,
    /// The Export list panel's inline note after a refused export (`Type a
    /// path` for an empty or whitespace-only path, `Export failed` for a
    /// write failure), cleared when the panel opens or the path changes.
    /// Layout-only and not persisted.
    pub(in crate::ui) export_list_note: Option<String>,
    /// Whether the transient Import list naming panel is drawn over the
    /// normal-mode screen. The OPTIONS menu's `Import list...` row
    /// (`Message::ToggleImportList`) opens and closes it. It is closed at
    /// launch and deliberately not persisted. Opening it closes every other
    /// transient panel (see [`Self::close_transient_panels`]).
    pub(in crate::ui) import_list_open: bool,
    /// The Import list panel's typed file path, cleared each time it opens.
    pub(in crate::ui) import_list_path: String,
    /// The Import list panel's inline note after a refused import (`Type a
    /// path` for an empty or whitespace-only path, `Import failed` for an
    /// unreadable file, `The file holds no song ids` for a file without ids,
    /// `One of the song ids is not plain text` for a padded, comma-bearing,
    /// or control-character-bearing id, or a `naming::checked_name` refusal
    /// note for the stem), cleared when the panel opens or the path changes.
    /// Layout-only and not persisted.
    pub(in crate::ui) import_list_note: Option<String>,
    /// The Save list panel's Apple Music sync session id. Opening the panel and
    /// each accepted save bump it; a settled create request carries the id its
    /// submit captured, so a reply from a panel that was closed and reopened,
    /// or from an older save still in flight, changes no panel state.
    pub(in crate::ui) save_list_sync_epoch: u64,
    /// Whether the transient `ADD TO LIST` naming panel is drawn over the
    /// normal-mode screen. Its openers live in `handlers::save_list::append`:
    /// the browse context menu's song, saved-list, album, artist, and group
    /// append rows, plus the OPTIONS menu's `Add to list` row for the current
    /// track. It is closed at launch and deliberately not persisted. Opening it
    /// closes every other transient panel (see
    /// [`Self::close_transient_panels`]).
    pub(in crate::ui) add_to_list_open: bool,
    /// The song ids the open `ADD TO LIST` panel appends, as its opener
    /// captured them: one selected row's `Song::id`, a showing song list's ids
    /// in showing order, a saved list's ids in stored order, or a fetched
    /// album's or artist's songs in album order and a group's in stored order.
    /// Empty while the panel is closed. Layout-only and not persisted.
    pub(in crate::ui) add_to_list_songs: Vec<String>,
    /// The `ADD TO LIST` panel's typed list name, cleared each time it opens.
    pub(in crate::ui) add_to_list_name: String,
    /// The `ADD TO LIST` panel's inline note after a refused append (`Type a
    /// name`, `Use it without a colon`, `Use one line`, or `No such
    /// playlist`), cleared when the panel opens or the name changes.
    /// Layout-only and not persisted.
    pub(in crate::ui) add_to_list_note: Option<&'static str>,
    /// The pick-list row the open `ADD TO LIST` panel's keyboard highlight
    /// sits on: the stored index of the saved list whose full name fills the
    /// box, or `None` for no highlight. The panel opens with no highlight, a
    /// keystroke in the box clears it, and closing the panel clears it; a
    /// submit leaves it alone. Layout-only and not persisted.
    pub(in crate::ui) add_to_list_selected: Option<usize>,
    /// Whether the transient Play URL panel is drawn over the normal-mode
    /// screen. `Message::TogglePlayUrl` — the OPTIONS menu's `Play URL...`
    /// row — flips it, and the remote `--play-url` command opens it to submit a
    /// URL through the panel's path; it is closed at launch and deliberately
    /// not persisted. Opening it closes every other transient panel (see
    /// [`Self::close_transient_panels`]).
    pub(in crate::ui) play_url_open: bool,
    /// Whether the transient `BOOKMARKS` panel is drawn over the normal-mode
    /// screen. `Message::ToggleBookmarks` — the OPTIONS menu's `Bookmarks...`
    /// row — flips it; it is closed at launch and deliberately not persisted.
    /// Opening it closes every other transient panel (see
    /// [`Self::close_transient_panels`]).
    pub(in crate::ui) bookmarks_open: bool,
    /// The Play URL panel's typed URL, seeded from
    /// [`Self::last_play_url`] each time it opens.
    pub(in crate::ui) play_url_url: String,
    /// The last URL a `play_url` call played, stored by a matching successful
    /// [`Message::PlayUrlSettled`] and persisted as `last_play_url=`. Seeded
    /// from the settings file at boot and used to seed the panel; `None`
    /// before any URL succeeds.
    pub(in crate::ui) last_play_url: Option<String>,
    /// The stream URLs saved from the Play URL panel, in saved order, oldest
    /// first. The panel's `Bookmark` button appends one; the list seeds from
    /// the settings file at boot and is persisted as one `bookmark=<url>` line
    /// per entry. Layout-only state is not stored here: part 2/2 owns the
    /// panel that opens and manages these URLs.
    pub(in crate::ui) bookmarks: Vec<String>,
    /// The Play URL panel's inline message after a refused submit (`Type a
    /// URL` for a blank box, the service's `play_url` error text otherwise),
    /// cleared when the panel opens or the text changes. Layout-only and not
    /// persisted. A `String`, unlike [`Self::save_list_note`], because a
    /// `play_url` error's wording is not a fixed constant.
    pub(in crate::ui) play_url_note: Option<String>,
    /// The Play URL panel's current session id. Opening the panel and each
    /// accepted submit bump it; a settled call carries the id its submit
    /// captured, so a result from a panel that was closed and reopened, or
    /// from an older submit in the same panel, changes no panel state.
    pub(in crate::ui) play_url_epoch: u64,
    /// Whether the transient Preferences panel is drawn over the normal-mode
    /// screen. `Message::TogglePreferences` — the OPTIONS menu's
    /// `Preferences...` row — flips it; it is closed at launch and
    /// deliberately not persisted, like the values it edits. Opening it closes
    /// every other transient panel (see [`Self::close_transient_panels`]).
    pub(in crate::ui) preferences_open: bool,
    /// The Preferences panel's inline message after a refused submit
    /// (`Enter a whole number of seconds (1-10)`), cleared when the panel
    /// opens or the text changes. Layout-only and not persisted.
    pub(in crate::ui) preferences_note: Option<String>,
    /// The Preferences panel's fade-length box text, seeded from
    /// [`Self::fade_out_secs`] each time the panel opens.
    pub(in crate::ui) preferences_fade_text: String,
    /// The Preferences panel's title-format box text, seeded from
    /// [`Self::title_format`] each time the panel opens (empty for the
    /// built-in naming).
    pub(in crate::ui) preferences_title_text: String,
    /// The output device names the panel's device row draws, filled when the
    /// panel opens from [`crate::apple_music::AppleMusicService::output_devices`]
    /// through a task. Layout-only and not persisted.
    pub(in crate::ui) preferences_devices: Vec<String>,
    /// Counts the device enumerations requested by opening the Preferences
    /// panel. The reply carries the count it was requested at and applies only
    /// while that open is still the newest one and the panel is open, so a
    /// slow earlier list cannot replace a newer list or a pick's note. Each
    /// open and close bumps it; a pick leaves the open that is listing the
    /// devices current, so its reply is not thrown away. Layout-only and not
    /// persisted.
    pub(in crate::ui) preferences_devices_epoch: u64,
    /// The Preferences panel's device-row note after a failed enumeration or
    /// a refused pick, or while a pick is waiting for the backend's answer,
    /// cleared when the panel opens. Layout-only and not persisted.
    pub(in crate::ui) preferences_device_note: Option<String>,
    /// Counts the device picks issued from the Preferences row. Each pick's
    /// reply carries the count it was issued at and applies only while it is
    /// still the newest pick, so a slow earlier switch cannot overwrite the
    /// device or note a later pick sets. Layout-only and not persisted.
    pub(in crate::ui) preferences_device_epoch: u64,
    /// The Preferences panel's skin-file box text, seeded from
    /// [`Self::skin_path`] each time the panel opens.
    pub(in crate::ui) preferences_skin_text: String,
    /// The Preferences panel's skin-row note after a submit: the pending note
    /// while a submitted pack is checked, the restart note for an accepted or
    /// cleared path, the load failure otherwise. Cleared when the panel opens
    /// or the text changes. Layout-only and not persisted.
    pub(in crate::ui) preferences_skin_note: Option<String>,
    /// Counts the skin checks issued from the Preferences row. Each check's
    /// reply carries the count it was issued at and applies only while it is
    /// still the newest check, so a slow earlier check cannot overwrite the
    /// path or note a later check sets. Layout-only and not persisted.
    pub(in crate::ui) preferences_skin_epoch: u64,
    /// The Preferences key row's selected action: always one name from the
    /// settings keymap's `ACTIONS` table. Opening the panel seeds the first
    /// entry, and picking another action clears the box and note. Layout-only
    /// and not persisted.
    pub(in crate::ui) preferences_key_action: &'static str,
    /// The Preferences key row's new-binding box text, cleared when the panel
    /// opens, when the selected action changes, and after an accepted submit.
    /// Layout-only and not persisted.
    pub(in crate::ui) preferences_key_text: String,
    /// The Preferences key row's inline note after a refused submit (an empty
    /// box, a malformed keysym, or a chord another override claims), cleared
    /// when the panel opens, the action changes, the text changes, or a
    /// binding is accepted, cleared, defaulted, or reset. Layout-only and not
    /// persisted.
    pub(in crate::ui) preferences_key_note: Option<String>,
    /// The `.wsz` skin pack path the settings file carries as `skin=`, or
    /// `None` for the base skin. The palette was installed before the first
    /// view, so a pick made in Preferences applies at the next launch; the
    /// player owns this value and [`Self::persist_settings_if_changed`] saves
    /// it.
    pub(in crate::ui) skin_path: Option<String>,
    /// The song lists saved through the browse `Save list` button, in saved
    /// order. `SaveListSubmitted` pushes one (or replaces an existing save of
    /// the same name in place); the settings file carries them through the
    /// snapshot's `user_playlist=` lines, reloaded by
    /// [`Self::adopt_saved_settings`] and re-saved by
    /// [`Self::persist_settings_if_changed`]. Not held in [`AppState`].
    pub(in crate::ui) saved_playlists: Vec<SavedPlaylist>,
    /// The Apple Music playlist id each saved list's signed-in save created,
    /// keyed by the list's current stored name. A create reply that lands
    /// while its panel sync session is still current records the id here;
    /// renaming a list moves its entry and deleting it removes the entry. The
    /// settings file carries the map through its `user_playlist_remote=`
    /// lines, reloaded by [`Self::adopt_saved_settings`] and re-saved by
    /// [`Self::persist_settings_if_changed`]. Not held in [`AppState`].
    pub(in crate::ui) saved_playlist_remotes: BTreeMap<String, String>,
    /// The remote ids the `Sign in again` press took out of
    /// [`Self::saved_playlist_remotes`] while the browser flow runs. A failed
    /// flow leaves the previous session stored and restores this snapshot, so
    /// a failed re-authentication does not cost the local lists their
    /// recorded Apple Music copies; a successful flow drops it because the
    /// fresh session may name another account. Layout-only and never persisted
    /// itself: while the flow is pending, [`Self::persist_settings_if_changed`]
    /// writes its map (merged under any copy a mid-flow save recorded) instead
    /// of the cleared one, so a process killed during the browser flow keeps
    /// the ids a failed flow would restore.
    pub(in crate::ui) saved_playlist_remotes_before_sign_in: Option<BTreeMap<String, String>>,
    /// The Jump to File panel's highlighted match, as the source index of the
    /// showing list. `None` means the first match, as on opening or after
    /// typing a new filter; Up and Down move it within the filtered matches.
    /// Layout-only and not persisted.
    pub(in crate::ui) jump_file_selected: Option<usize>,
    /// The Jump to File panel's filtered match list, cached in the player by
    /// the list revision and query it was filtered from. `handlers::jump`
    /// refreshes it after every update while the panel is open, and the view
    /// and the highlight moves read it, so a moved highlight reuses the
    /// filter result instead of rescanning the whole showing list.
    /// Layout-only and not persisted.
    pub(in crate::ui) jump_file_matches: views::MatchCache,
    /// The showing browse list's selected row, shared with the cached browse
    /// rows so a selection move restyles the rows in place instead of
    /// rebuilding the whole list wrapper (see [`views::SelectionCell`]). Every
    /// browse level's list view sets it to that list's selection. Layout-only
    /// and not persisted.
    pub(in crate::ui) browse_selection: views::SelectionCell,
    /// The seek bar's in-progress drag, or `None` while the thumb follows the
    /// reported position. `Message::SeekPreviewChanged` stores the drag and
    /// `Message::SeekPreviewReleased` seeks to and clears it, so only a release
    /// touches the backend. The held drag also previews in the LCD time
    /// readout through [`Self::readout_position`], and clearing it falls back
    /// to the reported position. Stop and a new selection clear it too.
    pub(in crate::ui) seek_preview: Option<Duration>,
    /// Which time the LCD's time readout shows: elapsed by default,
    /// or the track's remaining time after a click. Presentation-only: it
    /// changes no playback state, and the mode survives Pause, Stop,
    /// Next/Previous, and a new selection until clicked again.
    pub(in crate::ui) time_display: views::TimeDisplay,
    /// The mixer slider being dragged, whose live level the LCD shows in place
    /// of the title; transient, never saved to settings.
    pub(in crate::ui) mixer_drag: Option<views::MixerDrag>,
    /// The LCD ticks the readout still has after a key or wheel nudge of a
    /// mixer level, shown in place of the title like a drag's; 0 when none
    /// shows. Counted down by `marquee_tick`; transient, never saved to
    /// settings.
    pub(in crate::ui) mixer_flash_ticks: u8,
    /// The LCD ticks Shift+V's fade-out has left before it stops; 0 when no
    /// fade runs. Counted down by `marquee_tick`; transient, never saved to
    /// settings.
    pub(in crate::ui) fade_out_ticks: u8,
    /// The tick count the running fade started from: `fade_out_secs * 4` at
    /// the press, kept so a preference change mid-fade cannot retune the
    /// running steps. Means nothing while `fade_out_ticks` is 0.
    pub(in crate::ui) fade_out_total: u8,
    /// The slider whose readout the flash shows; means nothing while
    /// `mixer_flash_ticks` is 0, and is never saved to settings.
    pub(in crate::ui) mixer_flash: views::MixerDrag,
    /// The last unsnapped balance value the current drag requested, so the
    /// center detent compares each move with the cursor's previous position
    /// rather than the (possibly snapped) stored balance. Cleared on release.
    pub(in crate::ui) balance_drag_raw: Option<f32>,
    /// The playback transition counter. Each backend query carries its value;
    /// `reset_position_readout` bumps it on a Stop, a new selection, or a Play
    /// URL submit, so a reply that was already in flight is dropped rather
    /// than restoring the previous track's values.
    pub(in crate::ui) position_epoch: u64,
    /// Backend transport transitions whose call has not yet completed. Every
    /// handler that schedules one — Play, Pause, Play/Play-Pause, Stop, a
    /// selected track's play, and a Play URL submit — increments it before
    /// scheduling its async work, and the completion that reports that same
    /// transition (`TransportSettled` for the transports, `TrackPlayed` for
    /// the play, `PlayUrlSettled` for the URL play) decrements it. The
    /// position poll waits for the count to reach zero, so
    /// it cannot query a backend that still holds the previous player, and a
    /// completion belonging to some other transition cannot close that window
    /// early.
    pub(in crate::ui) pending_position_transitions: u64,
    /// The playback-request counter. Each `TrackSelected` bumps it and
    /// carries its value into the async play as a guard: `play_track`
    /// evaluates the guard while holding the state lock and commits the
    /// track only if no newer play has been issued. Without it, two rapid
    /// selections whose plays complete out of order let the older play
    /// overwrite the newer one, so the Now Playing bar names the wrong
    /// track.
    pub(in crate::ui) plays_generation: Arc<AtomicU64>,
    /// The session generation the latest play was issued under, captured by
    /// `begin_play` before the async play starts. A completion records the
    /// play in the signed-out Recently Played list only while this generation
    /// is still current and no session is stored, so a sign-in or sign-out
    /// that lands while the play is in flight cannot move it across the
    /// session boundary in either direction.
    pub(in crate::ui) play_session_generation: u64,
    /// The settings file writer, attached by `init_ui` from the store `main`
    /// resolved. `None` in tests and before boot attaches it, which makes
    /// [`Self::persist_settings_if_changed`] a no-op.
    pub(in crate::ui) settings_store: Option<Box<dyn SettingsWriter>>,
    /// The offline browse cache, attached by `init_ui` beside the settings
    /// store's path. A `disabled` cache until then (and always in tests):
    /// every `*Loaded` write and every `*LoadFailed` cached serve becomes a
    /// no-op, so the failure report the fetch would otherwise show is
    /// unchanged. See `crate::settings::cache`.
    pub(in crate::ui) browse_cache: BrowseCache,
    /// The mixer and equalizer snapshot last loaded or saved. `update` compares
    /// the state's current snapshot against it after every message, so only a
    /// message that actually changed one of those values writes the file.
    pub(in crate::ui) saved_settings: Settings,
}

/// A song row queued to play next from the browse context menu's `Play next`
/// row. The view, epoch, index, and song id together identify the exact row
/// the user queued, so the queue survives a step only while that row still
/// exists unchanged; [`WinampPlayer::play_next`] is the pending queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::ui) struct PlayNext {
    /// The browse view the queued row belongs to.
    pub(in crate::ui) view: CurrentView,
    /// The epoch of that view's song list when the row was queued.
    pub(in crate::ui) epoch: u64,
    /// The row's index in that list.
    pub(in crate::ui) index: usize,
    /// The queued row's song id, so an index that now names another song is
    /// not mistaken for the queued one.
    pub(in crate::ui) song_id: String,
}

impl PlayNext {
    /// The queued row's index in `items`, but only while this queue still
    /// names a row there: `view` is the showing view, `epoch` is that list's
    /// current epoch, and the row at the stored index still carries the
    /// stored song id. This is the one definition of "the queued row still
    /// exists here": the list marker, the menu's `Cancel play next` label,
    /// and the forward step all ask it, and any mismatch means the queue is
    /// stale.
    pub(in crate::ui) fn current_index(
        &self,
        view: CurrentView,
        items: &[Song],
        epoch: u64,
    ) -> Option<usize> {
        if self.view != view || self.epoch != epoch {
            return None;
        }
        items
            .get(self.index)
            .is_some_and(|song| song.id == self.song_id)
            .then_some(self.index)
    }
}

/// Which browse screen is showing. Payload-free: the albums and songs the
/// view renders come from the loaded `albums`/`songs` lists, so carrying
/// the selected ids here would only duplicate state that nothing reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui) enum CurrentView {
    Artists,
    Albums,
    Songs,
    AllSongs,
    AllAlbums,
    RecentlyAdded,
    RecentlyPlayed,
    Playlists,
    Genres,
    Years,
    Composers,
}

/// Which browse list a Songs view was opened from, so `Back` can step to it.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::ui) enum SongsOrigin {
    /// The per-artist Albums view: Back returns to `CurrentView::Albums`.
    Album,
    /// Every song of one artist's albums, loaded by `Play artist`: Back
    /// returns to `CurrentView::Artists`.
    Artist,
    /// The flat whole-library All Albums view: Back returns to
    /// `CurrentView::AllAlbums`.
    AllAlbums,
    /// The Recently Added view: Back returns to `CurrentView::RecentlyAdded`.
    RecentlyAdded,
    /// The Playlists view: Back returns to `CurrentView::Playlists`.
    Playlist,
    /// The Genres view: Back returns to `CurrentView::Genres`.
    Genre,
    /// The Years view: Back returns to `CurrentView::Years`.
    Year,
    /// The Composers view: Back returns to `CurrentView::Composers`.
    Composer,
    /// A saved song list opened from its row in the Playlists view:
    /// Back returns to `CurrentView::Playlists`, like the library's own
    /// playlists do. The payload is the saved list's stored name, the list
    /// Delete removes from.
    UserPlaylist(String),
}

impl WinampPlayer {
    /// The persisted visualizer mode the two display flags hold: hidden wins,
    /// then the oscilloscope choice, otherwise the spectrum's bars.
    pub(in crate::ui) fn visualizer_mode(&self) -> VisualizerMode {
        if !self.visualizer_visible {
            VisualizerMode::Off
        } else if self.visualizer_scope {
            VisualizerMode::Scope
        } else {
            VisualizerMode::Spectrum
        }
    }

    /// The initial player over the given shared state and Apple Music service:
    /// nothing selected, no lists loaded. Both `boot` and the tests start a
    /// player this way, so the starting shape lives here instead of being
    /// repeated at each site — a new field has only one spot to get its startup
    /// value. The service is passed in rather than built here so the UI shares
    /// the instance `main` ran the startup sign-in on.
    pub(in crate::ui) fn new(state: Arc<Mutex<AppState>>, service: AppleMusicService) -> Self {
        Self {
            state,
            apple_music_service: service,
            window_id: None,
            playlist_window_opening: None,
            visualization_window_opening: None,
            quit_pending: false,
            playlist_window: None,
            playlist_window_visible: false,
            playlist_window_shaded: false,
            playlist_window_size: PLAYLIST_WINDOW_SIZE,
            visualization_window_size: VISUALIZATION_WINDOW_SIZE,
            visualization_window: None,
            visualization_fullscreen: false,
            shaded: false,
            window_position: None,
            window_position_epoch: 0,
            playlist_window_position: None,
            visualization_window_position: None,
            remote_commands: None,
            control_held: false,
            shift_held: false,
            always_on_top: false,
            unshaded_size: None,
            current_view: CurrentView::Artists,
            artists: BrowseList::new(true),
            albums: BrowseList::new(false),
            songs: BrowseList::new(false),
            all_songs: BrowseList::new(false),
            all_albums: BrowseList::new(false),
            recently_added: BrowseList::new(false),
            recently_played: BrowseList::new(false),
            playlists: BrowseList::new(false),
            genres: BrowseList::new(false),
            years: BrowseList::new(false),
            composers: BrowseList::new(false),
            songs_origin: SongsOrigin::Album,
            resolving_saved_list: None,
            search_query: String::new(),
            search_active: false,
            known_tracks: HashMap::new(),
            artwork: crate::artwork::ArtworkCache::new(),
            play_history: transport::PlayHistory::default(),
            played_songs: transport::PlayedSongs::default(),
            shuffle_round: transport::ShuffleRound::default(),
            marquee_offset: 0,
            title_drag: None,
            row_drag: None,
            playback_position: None,
            playback_format: None,
            playback_duration: None,
            blink_visible: true,
            spectrum: None,
            spectrum_peaks: None,
            visualizer_visible: true,
            visualizer_scope: false,
            marquee_autoscroll: true,
            title_format: None,
            keymap: crate::settings::keymap::Keymap::default(),
            fade_out_secs: crate::settings::DEFAULT_FADE_OUT_SECS,
            audio_device: None,
            stop_after_current: false,
            sign_in_pending: false,
            signed_out: false,
            sign_out_saved: false,
            eq_panel_visible: true,
            library_panel_visible: true,
            about_visible: false,
            options_visible: false,
            options_selected: 0,
            sort_menu_selected: 0,
            bookmarks_selected: 0,
            browse_context_selected: 0,
            file_info_visible: false,
            note_edit_open: false,
            note_edit_text: String::new(),
            note_edit_note: None,
            note_edit_track_id: None,
            note_revision: 0,
            jump_time_visible: false,
            jump_time_query: String::new(),
            jump_time_note: None,
            save_preset_open: false,
            save_preset_name: String::new(),
            save_preset_note: None,
            sort_menu_open: false,
            eq_preset_menu_open: false,
            eq_preset_menu_selected: 0,
            browse_context_open: false,
            play_next: None,
            custom_eq_presets: Vec::new(),
            applied_custom_preset: None,
            rename_preset_target: None,
            delete_preset_open: false,
            save_list_open: false,
            export_list_open: false,
            export_list_path: String::new(),
            export_list_note: None,
            import_list_open: false,
            import_list_path: String::new(),
            import_list_note: None,
            rename_list_target: None,
            save_list_name: String::new(),
            save_list_note: None,
            save_list_sync_epoch: 0,
            add_to_list_open: false,
            add_to_list_songs: Vec::new(),
            add_to_list_name: String::new(),
            add_to_list_note: None,
            add_to_list_selected: None,
            play_url_open: false,
            bookmarks_open: false,
            play_url_url: String::new(),
            last_play_url: None,
            bookmarks: Vec::new(),
            play_url_note: None,
            play_url_epoch: 0,
            preferences_open: false,
            preferences_note: None,
            preferences_fade_text: String::new(),
            preferences_title_text: String::new(),
            preferences_devices: Vec::new(),
            preferences_devices_epoch: 0,
            preferences_device_note: None,
            preferences_device_epoch: 0,
            preferences_skin_text: String::new(),
            preferences_skin_note: None,
            preferences_skin_epoch: 0,
            preferences_key_action: crate::settings::keymap::ACTIONS[0].name,
            preferences_key_text: String::new(),
            preferences_key_note: None,
            skin_path: None,
            saved_playlists: Vec::new(),
            saved_playlist_remotes: BTreeMap::new(),
            saved_playlist_remotes_before_sign_in: None,
            jump_file_visible: false,
            jump_file_query: String::new(),
            jump_file_selected: None,
            jump_file_matches: views::MatchCache::default(),
            browse_selection: views::SelectionCell::default(),
            seek_preview: None,
            time_display: views::TimeDisplay::Elapsed,
            mixer_drag: None,
            mixer_flash_ticks: 0,
            fade_out_ticks: 0,
            fade_out_total: 0,
            mixer_flash: views::MixerDrag::Volume,
            balance_drag_raw: None,
            position_epoch: 0,
            pending_position_transitions: 0,
            plays_generation: Arc::new(AtomicU64::new(0)),
            play_session_generation: 0,
            recently_played_seeded: Vec::new(),
            recently_played_restore_pending: false,
            settings_store: None,
            browse_cache: BrowseCache::disabled(),
            saved_settings: Settings::default(),
        }
    }

    /// Close every transient panel — About, Options, File info, Jump to
    /// time, Save preset, Save list, Export list, Import list, Add to list, Play URL,
    /// Bookmarks, Preferences, Sort, Jump to File, and the browse context
    /// menu — and the File info panel's Edit note box, so that at most one
    /// top-level panel is open (the invariant the `*_visible`/`*_open` fields
    /// document); the Edit note box is File info's nested naming panel, so its
    /// flag stays up over File info's. A toggle handler that opens its panel
    /// calls this first, then sets its own flag, so the full set of panels
    /// lives here instead of being listed again in each opener.
    pub(in crate::ui) fn close_transient_panels(&mut self) {
        self.about_visible = false;
        self.options_visible = false;
        self.file_info_visible = false;
        self.note_edit_open = false;
        self.note_edit_text.clear();
        self.note_edit_note = None;
        self.note_edit_track_id = None;
        self.jump_time_visible = false;
        self.save_preset_open = false;
        self.rename_preset_target = None;
        self.delete_preset_open = false;
        self.save_list_open = false;
        self.export_list_open = false;
        self.import_list_open = false;
        self.rename_list_target = None;
        self.add_to_list_open = false;
        self.add_to_list_songs.clear();
        self.add_to_list_name.clear();
        self.add_to_list_note = None;
        self.add_to_list_selected = None;
        self.play_url_open = false;
        self.bookmarks_open = false;
        self.preferences_open = false;
        self.jump_file_visible = false;
        self.sort_menu_open = false;
        self.eq_preset_menu_open = false;
        self.browse_context_open = false;
    }

    /// Whether any transient panel — About, Options, File info, Jump to
    /// time, Save preset, Save list, Export list, Import list, Add to list, Play URL,
    /// Bookmarks, Preferences, Sort, the equalizer preset menu, Jump to File, or
    /// the browse context menu — or the File info panel's Edit note box is open. The read side of the
    /// same visibility flags [`Self::close_transient_panels`] clears, so the
    /// subscription gate and the closer cannot drift.
    pub(in crate::ui) fn transient_panel_open(&self) -> bool {
        self.about_visible
            || self.options_visible
            || self.file_info_visible
            || self.note_edit_open
            || self.jump_time_visible
            || self.save_preset_open
            || self.save_list_open
            || self.export_list_open
            || self.import_list_open
            || self.add_to_list_open
            || self.play_url_open
            || self.bookmarks_open
            || self.preferences_open
            || self.jump_file_visible
            || self.sort_menu_open
            || self.eq_preset_menu_open
            || self.browse_context_open
    }
}
