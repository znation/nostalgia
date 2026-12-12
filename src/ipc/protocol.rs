//! The remote-control wire protocol: the command vocabulary, the canonical
//! line each command sends, and the parser that turns a line back into a
//! command.

use crate::settings::{MAX_FADE_OUT_SECS, MIN_FADE_OUT_SECS, VisualizerMode};
use crate::ui::Message;
/// The longest command line the listener accepts, in bytes. A local client is
/// still an untrusted input: without a cap, one connection could make the
/// player buffer without bound before the line ended. The cap leaves room for
/// a `play-url` line, which carries a whole URL after its name.
pub(crate) const MAX_COMMAND_BYTES: usize = 4096;

/// The longest reply the client reads, in bytes. An acceptance echoes the
/// whole command line (`ok <command>`), so the cap is the command cap plus the
/// `ok ` prefix and newline; a server that never closes the connection still
/// cannot make the client wait on an unbounded read.
pub(crate) const MAX_REPLY_BYTES: u64 = MAX_COMMAND_BYTES as u64 + 16;

/// One remote-control command a second invocation can send to a running
/// player. The set mirrors the transport and window controls Winamp 2.x's
/// `/PLAY`, `/NEXT`, … switches drive; the two window commands toggle their
/// separate window open or closed, the equalizer and library panel commands
/// toggle their docked main-window sections, the options and sort-menu
/// commands open their transient menus, the file-info and preferences
/// commands toggle their transient panels, the jump-time, jump-file, about,
/// and bookmarks commands toggle their transient panels, the save-list and save-preset
/// commands toggle their naming panels, the remove-selected, remove-all, and
/// remove-duplicates commands run the Delete, Ctrl+Shift+Delete, and row menu's
/// `Remove duplicates` row edits, the reverse-browse
/// and randomize-browse commands reorder the showing list like Ctrl+R and
/// Ctrl+Shift+R, the move-row commands move its selected row like Alt+Up,
/// Alt+Down, Alt+Shift+Up, and Alt+Shift+Down, the search and
/// catalog-search commands submit a browse query, the open-list command opens
/// a saved song list by name, the rename-list command renames the selected one
/// by name, the bookmark command appends a stream URL to the
/// saved bookmarks like the Play URL panel's `Bookmark` button, and the
/// repeat, shuffle,
/// stop-after-current, manual-advance, always-on-top, time-display, and
/// autoscroll commands toggle their flags, the eq-processing and eq-auto
/// commands toggle the equalizer's processing and AUTO flags, the fade-stop command runs the
/// player's graceful fade-out and stop, the fade-out command stores a chosen
/// fade length and then runs that same stop, the seek-back and seek-forward
/// commands step the preview by the arrows' five seconds, the back-ten and
/// forward-ten commands jump the playing selection ten songs back or forward,
/// the back and reload-library commands step up one browse level and
/// refetch the artists list, and the view command opens one of the eight root
/// browse lists, exactly as the local controls do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Start or resume playback.
    Play,
    /// Pause a playing preview (or resume a paused one).
    Pause,
    /// Stop playback.
    Stop,
    /// Fade the playing preview out over the saved fade length and then stop,
    /// like Shift+V, a Shift-held Stop click, and the OPTIONS
    /// `Stop with fadeout` row.
    FadeStop,
    /// Exit the running player, through the same path as the title bar's
    /// close button.
    Quit,
    /// Step to the next track in the showing list.
    Next,
    /// Step to the previous track (or restart it, like the Previous button).
    Previous,
    /// Step to the first track of the next album in the showing list.
    NextAlbum,
    /// Step to the first track of the previous album in the showing list.
    PreviousAlbum,
    /// Step to the first track of the showing list, like Ctrl+Z and the
    /// OPTIONS `Start of list` row.
    FirstTrack,
    /// Step to the last track of the showing list, like Ctrl+B and the
    /// OPTIONS `End of list` row.
    LastTrack,
    /// Jump ten songs back in the showing list, like keypad 1 and the
    /// OPTIONS `10 songs back` row.
    BackTen,
    /// Jump ten songs forward in the showing list, like keypad 3 and the
    /// OPTIONS `10 songs forward` row.
    ForwardTen,
    /// Step back one browse level, like the `Back` button and Backspace.
    Back,
    /// Refetch the artists list and return to the Artists view, like the
    /// `Reload` button and F5.
    ReloadLibrary,
    /// Roll the window up into shade mode.
    Shade,
    /// Restore a shaded window.
    Unshade,
    /// Toggle the separate playlist editor window open or closed.
    PlaylistWindow,
    /// Toggle the separate visualization window open or closed.
    VisualizationWindow,
    /// Show or hide the docked equalizer section, like the `EQ` button, the
    /// `E` key, Alt+G, and the OPTIONS row.
    EqualizerPanel,
    /// Show or hide the docked library section, like the OPTIONS row.
    LibraryPanel,
    /// Toggle the transient OPTIONS menu, like the LCD strip's `O`, the
    /// transport row's `≡` button, and a right-press on the player chrome.
    OptionsMenu,
    /// Toggle the transient Sort panel, like the browse button row's `Sort`
    /// button.
    SortMenu,
    /// Toggle the transient File info panel, like Alt+3, the LCD strip's `I`,
    /// and the browse context menu's `File info` row.
    FileInfo,
    /// Toggle the transient Preferences panel, like Ctrl+P and the OPTIONS
    /// `Preferences...` row.
    Preferences,
    /// Toggle the Jump to time panel open or closed, like Ctrl+J.
    JumpTime,
    /// Toggle the Jump to File panel open or closed, like J.
    JumpFile,
    /// Toggle the About panel open or closed, like the title bar's `M` button.
    About,
    /// Toggle the BOOKMARKS panel open or closed, like the OPTIONS menu's
    /// `Bookmarks...` row.
    Bookmarks,
    /// Save a stream URL to the saved bookmarks exactly as the Play URL panel's
    /// `Bookmark` button does: trim it, refuse a blank or a URL the play seam
    /// refuses, and add nothing when the URL is already saved. It opens no
    /// panel, plays nothing, records no last-played URL, and changes no setting
    /// beyond the saved list.
    Bookmark(String),
    /// Remove a saved stream URL from the stream bookmark list without opening
    /// the BOOKMARKS panel, like its row's `Delete` but usable while the panel
    /// is closed.
    DeleteBookmark(String),
    /// Toggle the Repeat flag, like the transport button and its key.
    Repeat,
    /// Toggle the Shuffle flag, like the transport button and its key.
    Shuffle,
    /// Arm or disarm "Stop after current", like Ctrl+V and its OPTIONS row.
    StopAfterCurrent,
    /// Toggle the Manual playlist advance flag, like its OPTIONS row.
    ManualAdvance,
    /// Toggle whether the window stays above other windows.
    AlwaysOnTop,
    /// Toggle the large readout between elapsed and remaining time, like
    /// clicking it or pressing Ctrl+T.
    TimeDisplay,
    /// Toggle whether the Now Playing title scrolls on its own, like the
    /// OPTIONS menu's Autoscroll song name row.
    Autoscroll,
    /// Set the volume, as a percentage from 0 (silent) to 100 (full).
    Volume(u8),
    /// Set the balance, as a percentage from 0 (hard left) through 50 (center)
    /// to 100 (hard right).
    Balance(u8),
    /// Seek the loaded preview to a whole number of seconds from its start.
    Seek(u64),
    /// Seek the loaded preview five seconds back, like the Left arrow, keypad
    /// 7, and the OPTIONS `Back 5 seconds` row.
    SeekBack,
    /// Seek the loaded preview five seconds forward, like the Right arrow,
    /// keypad 9, and the OPTIONS `Fwd 5 seconds` row.
    SeekForward,
    /// Store a fade length from 1 to 10 seconds and then fade the playing
    /// preview out over it and stop, like Shift+V.
    FadeOut(u8),
    /// Select the LCD visualizer's drawing: the spectrum's bars, the
    /// oscilloscope, or hidden.
    Visualizer(VisualizerMode),
    /// Open the Play URL panel seeded with a URL and play it through the same
    /// `AppleMusicService::play_url` path the panel's `Save` uses.
    PlayUrl(String),
    /// Open one of the saved song lists by name, exactly as choosing its
    /// Playlists row does: resolve its ids in saved order under the Songs view
    /// with the saved list's stored name as the origin, so Back returns to
    /// Playlists.
    OpenList(String),
    /// Append the showing song level's selected row to the saved list whose
    /// stored name matches the given name ignoring ASCII case, exactly as the
    /// `ADD TO LIST` panel's `Save` does: the local append plus the mirrored
    /// Apple Music append when signed in. It never opens the panel, and is a
    /// no-op off `Songs`, `All Songs`, and `Recently Played`, with no selected
    /// row, or with an unknown name.
    AddToList(String),
    /// Rename the selected saved song list to the whole remainder after the
    /// command name, like the Playlists context menu's `Rename list` row but
    /// without opening the naming panel.
    RenameList(String),
    /// Search the library for a query and show the matches, like typing into
    /// the `Search library` box and pressing Enter.
    Search(String),
    /// Search the Apple Music catalog for a query and show the matches, like
    /// the `Search catalog` button.
    CatalogSearch(String),
    /// Toggle the Save list naming panel, like Ctrl+S, the browse row's
    /// `Save list` button, and the row context menu's `Save list`.
    SaveList,
    /// Toggle the Save preset naming panel, like the equalizer pick list's
    /// `Save preset…` row.
    SavePreset,
    /// Remove the showing **Songs** list's selected row, like Delete and the
    /// row context menu's `Remove`.
    RemoveSelected,
    /// Queue the showing song list's selected row to play on the next forward
    /// step, like the row context menu's `Play next` and Jump to File's
    /// `Enqueue`: the three song views **Songs**, **All Songs**, and
    /// **Recently Played** only, toggling the queue off when that same row is
    /// already queued, and a no-op with no selection, off those views, or on a
    /// loading or failed list. It changes no selection, view, playback, or
    /// setting and is never persisted.
    PlayNext,
    /// Clear the showing **Songs** list, like Ctrl+Shift+Delete.
    RemoveAll,
    /// Remove every later copy of a repeated song from the showing **Songs**
    /// list, keeping the first, like the row context menu's `Remove duplicates`.
    RemoveDuplicates,
    /// Toggle the equalizer's on/off processing flag, like the equalizer
    /// panel's ON button.
    EqProcessing,
    /// Toggle the equalizer's AUTO flag, like the equalizer panel's AUTO
    /// button.
    EqAuto,
    /// Remove the saved custom equalizer preset whose stored name matches the
    /// trimmed argument ignoring ASCII case, exactly as the Save preset
    /// panel's `Delete` button does after it finds the custom: in stored
    /// order, clearing the applied custom when it named the removed entry. It
    /// never opens the panel, and a built-in, unknown, or unstoreable name
    /// changes nothing.
    DeletePreset(String),
    /// Apply the equalizer preset named after the trimmed argument, ignoring
    /// ASCII case: a built-in name selects that built-in as the pick list
    /// does, a saved custom name applies its curve and labels the pick list
    /// `Custom`, and a name matching neither changes nothing.
    EqPreset(String),
    /// Reverse the showing browse list's loaded rows, like Ctrl+R and the
    /// rebindable `reverse-browse` action: one-shot and local to that list.
    ReverseBrowse,
    /// Shuffle the showing browse list's loaded rows, like Ctrl+Shift+R and
    /// the rebindable `randomize-browse` action: one-shot and local to that
    /// list.
    RandomizeBrowse,
    /// Move the showing list's selected row one place up, like Alt+Up and the
    /// rebindable `move-row-up` action: one-shot and local to that list.
    MoveRowUp,
    /// Move the showing list's selected row one place down, like Alt+Down and
    /// the rebindable `move-row-down` action.
    MoveRowDown,
    /// Move the showing list's selected row to its first row, like
    /// Alt+Shift+Up and the rebindable `move-row-to-top` action.
    MoveRowToTop,
    /// Move the showing list's selected row to its last row, like
    /// Alt+Shift+Down and the rebindable `move-row-to-bottom` action.
    MoveRowToBottom,
    /// Step the showing list's selection one row up, like Ctrl+Up and the
    /// rebindable `move-browse-selection-up` action: one-shot and local to
    /// that list.
    MoveSelectionUp,
    /// Step the showing list's selection one row down, like Ctrl+Down and the
    /// rebindable `move-browse-selection-down` action: one-shot and local to
    /// that list.
    MoveSelectionDown,
    /// Open the showing browse list's selected row, like the `Open` button,
    /// Enter, and the rebindable `open-selected` action: drill into an artist,
    /// album, playlist, genre, year, or composer, or play a song, and a no-op
    /// with no selected row.
    OpenSelected,
    /// Open the context menu for the showing browse list's selected row, like
    /// Shift+F10 and the rebindable `open-browse-context` action: no
    /// navigation, no playback, and a no-op with no selected row.
    OpenBrowseContext,
    /// Snap the showing browse list to its first row, like Home, the `Top`
    /// button, and the rebindable `scroll-top` action: only the scroll offset
    /// moves.
    ScrollTop,
    /// Snap the showing browse list to its last row, like End and the
    /// rebindable `scroll-bottom` action: only the scroll offset moves.
    ScrollBottom,
    /// Scroll the showing browse list back one page, like Page Up and the
    /// rebindable `scroll-page-up` action: only the scroll offset moves.
    ScrollPageUp,
    /// Scroll the showing browse list forward one page, like Page Down and the
    /// rebindable `scroll-page-down` action: only the scroll offset moves.
    ScrollPageDown,
    /// Raise the volume by one slider step, like the Up arrow, keypad 8, the
    /// volume wheel, and the rebindable `volume-up` action.
    VolumeUp,
    /// Lower the volume by one slider step, like the Down arrow, keypad 2, the
    /// volume wheel, and the rebindable `volume-down` action.
    VolumeDown,
    /// Move the balance one slider step left, like Shift+Left and the
    /// rebindable `balance-left` action.
    BalanceLeft,
    /// Move the balance one slider step right, like Shift+Right and the
    /// rebindable `balance-right` action.
    BalanceRight,
    /// Open one of the eight root browse lists, like that list's button on the
    /// Artists view: switch the view, leave an active search, close Jump to
    /// File, and fetch the list at its top.
    View(ViewName),
    /// Move the selected saved list one place up in stored order, like the
    /// Playlists context menu's `Move list up` row: one-shot and local to
    /// that view.
    MoveListUp,
    /// Move the selected saved list one place down in stored order, like the
    /// Playlists context menu's `Move list down` row.
    MoveListDown,
    /// Delete the selected saved list and its Playlists row, like the
    /// Playlists context menu's `Delete list` row: one-shot and local.
    DeleteList,
}

/// One of the browse view's eight root lists, as the remote `view` command
/// names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewName {
    /// The flat All Songs list.
    AllSongs,
    /// The flat All Albums list.
    AllAlbums,
    /// The Recently Added list.
    RecentlyAdded,
    /// The Recently Played list.
    RecentlyPlayed,
    /// The library's playlists.
    Playlists,
    /// The library's songs grouped by genre.
    Genres,
    /// The library's songs grouped by release year.
    Years,
    /// The library's songs grouped by composer.
    Composers,
}

impl ViewName {
    /// Every root view the `view` command accepts, in the order the buttons
    /// show them.
    pub const ALL: [Self; 8] = [
        Self::AllSongs,
        Self::AllAlbums,
        Self::RecentlyAdded,
        Self::RecentlyPlayed,
        Self::Playlists,
        Self::Genres,
        Self::Years,
        Self::Composers,
    ];

    /// The word the `view` command uses for this list.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::AllSongs => "all-songs",
            Self::AllAlbums => "all-albums",
            Self::RecentlyAdded => "recently-added",
            Self::RecentlyPlayed => "recently-played",
            Self::Playlists => "playlists",
            Self::Genres => "genres",
            Self::Years => "years",
            Self::Composers => "composers",
        }
    }

    /// The view a command word names, or `None` for an unknown word; the exact
    /// inverse of [`Self::key`].
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|view| view.key() == key)
    }
}

impl Command {
    /// The canonical wire line for this command: the listener parses exactly
    /// this spelling (such as `first-track`, `last-track`, `back-10`,
    /// `forward-10`, `reverse-browse`, `randomize-browse`, `move-row-up`,
    /// `move-row-down`, `move-row-to-top`, `move-row-to-bottom`,
    /// `move-list-up`, `move-list-down`, `move-selection-up`,
    /// `move-selection-down`, `open-selected`,
    /// `open-browse-context`, `scroll-top`, `scroll-bottom`, `scroll-page-up`,
    /// `scroll-page-down`, `volume-up`, `volume-down`, `balance-left`,
    /// `balance-right`, `open-list <name>`, `add-to-list <name>`, or
    /// `view <name>`), so a client never
    /// sends a form the
    /// listener would reject.
    #[must_use]
    pub fn line(&self) -> String {
        match self {
            Self::Play => "play".to_string(),
            Self::Pause => "pause".to_string(),
            Self::Stop => "stop".to_string(),
            Self::FadeStop => "fade-stop".to_string(),
            Self::Quit => "quit".to_string(),
            Self::Next => "next".to_string(),
            Self::Previous => "prev".to_string(),
            Self::NextAlbum => "next-album".to_string(),
            Self::PreviousAlbum => "prev-album".to_string(),
            Self::FirstTrack => "first-track".to_string(),
            Self::LastTrack => "last-track".to_string(),
            Self::BackTen => "back-10".to_string(),
            Self::ForwardTen => "forward-10".to_string(),
            Self::Back => "back".to_string(),
            Self::ReloadLibrary => "reload-library".to_string(),
            Self::Shade => "shade".to_string(),
            Self::Unshade => "unshade".to_string(),
            Self::PlaylistWindow => "playlist-window".to_string(),
            Self::VisualizationWindow => "visualization-window".to_string(),
            Self::EqualizerPanel => "equalizer".to_string(),
            Self::LibraryPanel => "library".to_string(),
            Self::OptionsMenu => "options".to_string(),
            Self::SortMenu => "sort-menu".to_string(),
            Self::FileInfo => "file-info".to_string(),
            Self::Preferences => "preferences".to_string(),
            Self::JumpTime => "jump-time".to_string(),
            Self::JumpFile => "jump-file".to_string(),
            Self::About => "about".to_string(),
            Self::Bookmarks => "bookmarks".to_string(),
            Self::Bookmark(url) => format!("bookmark {url}"),
            Self::DeleteBookmark(url) => format!("delete-bookmark {url}"),
            Self::Repeat => "repeat".to_string(),
            Self::Shuffle => "shuffle".to_string(),
            Self::StopAfterCurrent => "stop-after-current".to_string(),
            Self::ManualAdvance => "manual-advance".to_string(),
            Self::AlwaysOnTop => "always-on-top".to_string(),
            Self::TimeDisplay => "time-display".to_string(),
            Self::Autoscroll => "autoscroll".to_string(),
            Self::Volume(level) => format!("volume {level}"),
            Self::Balance(level) => format!("balance {level}"),
            Self::Seek(seconds) => format!("seek {seconds}"),
            Self::SeekBack => "seek-back".to_string(),
            Self::SeekForward => "seek-forward".to_string(),
            Self::FadeOut(seconds) => format!("fade-out {seconds}"),
            Self::Visualizer(mode) => format!("visualizer {}", mode.key()),
            Self::PlayUrl(url) => format!("play-url {url}"),
            Self::OpenList(name) => format!("open-list {name}"),
            Self::AddToList(name) => format!("add-to-list {name}"),
            Self::RenameList(name) => format!("rename-list {name}"),
            Self::Search(query) => format!("search {query}"),
            Self::CatalogSearch(query) => format!("catalog-search {query}"),
            Self::SaveList => "save-list".to_string(),
            Self::SavePreset => "save-preset".to_string(),
            Self::RemoveSelected => "remove-selected".to_string(),
            Self::PlayNext => "play-next".to_string(),
            Self::RemoveAll => "remove-all".to_string(),
            Self::RemoveDuplicates => "remove-duplicates".to_string(),
            Self::EqProcessing => "eq-processing".to_string(),
            Self::EqAuto => "eq-auto".to_string(),
            Self::DeletePreset(name) => format!("delete-preset {name}"),
            Self::EqPreset(name) => format!("eq-preset {name}"),
            Self::ReverseBrowse => "reverse-browse".to_string(),
            Self::RandomizeBrowse => "randomize-browse".to_string(),
            Self::MoveRowUp => "move-row-up".to_string(),
            Self::MoveRowDown => "move-row-down".to_string(),
            Self::MoveRowToTop => "move-row-to-top".to_string(),
            Self::MoveRowToBottom => "move-row-to-bottom".to_string(),
            Self::MoveListUp => "move-list-up".to_string(),
            Self::MoveListDown => "move-list-down".to_string(),
            Self::DeleteList => "delete-list".to_string(),
            Self::MoveSelectionUp => "move-selection-up".to_string(),
            Self::MoveSelectionDown => "move-selection-down".to_string(),
            Self::OpenSelected => "open-selected".to_string(),
            Self::OpenBrowseContext => "open-browse-context".to_string(),
            Self::ScrollTop => "scroll-top".to_string(),
            Self::ScrollBottom => "scroll-bottom".to_string(),
            Self::ScrollPageUp => "scroll-page-up".to_string(),
            Self::ScrollPageDown => "scroll-page-down".to_string(),
            Self::VolumeUp => "volume-up".to_string(),
            Self::VolumeDown => "volume-down".to_string(),
            Self::BalanceLeft => "balance-left".to_string(),
            Self::BalanceRight => "balance-right".to_string(),
            Self::View(name) => format!("view {}", name.key()),
        }
    }

    /// The [`Message`] this command delivers to the running player. The
    /// transport, window, panel, transient-panel, list-edit, fade, edge-jump,
    /// and ten-song jump messages are the same ones the on-screen controls and
    /// keyboard send, so a remote command cannot drift from local behavior. The
    /// row-move messages [`Message::MoveSelectedRowUp`],
    /// [`Message::MoveSelectedRowDown`], [`Message::MoveSelectedRowToTop`], and
    /// [`Message::MoveSelectedRowToBottom`] are the Alt chords' own messages,
    /// and the `move-list-up` and `move-list-down` commands map to the
    /// Playlists menu's own [`Message::MoveSelectedSavedListUp`] and
    /// [`Message::MoveSelectedSavedListDown`] messages.
    /// The selection-step messages [`Message::MoveBrowseSelectionUp`] and
    /// [`Message::MoveBrowseSelectionDown`] are the Ctrl chords' own messages,
    /// and the scroll messages [`Message::ScrollBrowseToTop`],
    /// [`Message::ScrollBrowseToBottom`], [`Message::ScrollBrowsePageUp`], and
    /// [`Message::ScrollBrowsePageDown`] are the Home, End, Page Up, Page Down,
    /// and `Top` button's own messages.
    /// The volume-step messages [`Message::VolumeUp`] and
    /// [`Message::VolumeDown`] are the Up/Down arrows' own messages, and the
    /// balance-step messages [`Message::BalanceLeft`] and
    /// [`Message::BalanceRight`] are the Shift chords' own messages. The
    /// `view` command maps to the eight root-view buttons' own
    /// [`Message::ShowAllSongs`], [`Message::ShowAllAlbums`],
    /// [`Message::ShowRecentlyAdded`], [`Message::ShowRecentlyPlayed`],
    /// [`Message::ShowPlaylists`], [`Message::ShowGenres`], [`Message::ShowYears`],
    /// and [`Message::ShowComposers`] messages.
    #[must_use]
    pub(crate) fn message(&self) -> Message {
        match self {
            Self::Play => Message::Play,
            Self::Pause => Message::Pause,
            Self::Stop => Message::Stop,
            Self::FadeStop => Message::FadeOutAndStop,
            // Quit is the title bar's close button: the same `Message::CloseWindow`
            // the `✕` publishes, so a remote quit exits through one path.
            Self::Quit => Message::CloseWindow,
            Self::Next => Message::NextTrack,
            Self::Previous => Message::PreviousTrack,
            Self::NextAlbum => Message::NextAlbum,
            Self::PreviousAlbum => Message::PreviousAlbum,
            Self::FirstTrack => Message::FirstTrack,
            Self::LastTrack => Message::LastTrack,
            Self::BackTen => Message::JumpTracksBack,
            Self::ForwardTen => Message::JumpTracksForward,
            Self::Back => Message::Back,
            Self::ReloadLibrary => Message::ReloadLibrary,
            Self::Shade => Message::SetWindowShade(true),
            Self::Unshade => Message::SetWindowShade(false),
            Self::PlaylistWindow => Message::TogglePlaylistWindow,
            Self::VisualizationWindow => Message::ToggleVisualizationWindow,
            Self::EqualizerPanel => Message::ToggleEqualizerPanel,
            Self::LibraryPanel => Message::ToggleLibraryPanel,
            Self::OptionsMenu => Message::ToggleOptions,
            Self::SortMenu => Message::ToggleSortMenu,
            Self::FileInfo => Message::ToggleFileInfo,
            Self::Preferences => Message::TogglePreferences,
            Self::JumpTime => Message::ToggleJumpTime,
            Self::JumpFile => Message::ToggleJumpFile,
            Self::About => Message::ToggleAbout,
            Self::Bookmarks => Message::ToggleBookmarks,
            Self::Bookmark(url) => Message::BookmarkStreamUrl(url.clone()),
            Self::DeleteBookmark(url) => Message::DeleteBookmarkRemote(url.clone()),
            Self::Repeat => Message::ToggleRepeat,
            Self::Shuffle => Message::ToggleShuffle,
            Self::StopAfterCurrent => Message::ToggleStopAfterCurrent,
            Self::ManualAdvance => Message::ToggleManualAdvance,
            Self::AlwaysOnTop => Message::ToggleAlwaysOnTop,
            Self::TimeDisplay => Message::ToggleTimeDisplay,
            Self::Autoscroll => Message::ToggleAutoscroll,
            // The player's volume is a 0.0–1.0 fraction; the wire uses the
            // same 0–100 percentage the slider shows.
            Self::Volume(level) => Message::VolumeChange(f32::from(*level) / 100.0),
            // The player's balance is a -1.0 (left) to 1.0 (right) fraction;
            // the wire uses 0–100 with 50 as the center the slider snaps to.
            Self::Balance(level) => Message::BalanceChange(f32::from(*level) / 50.0 - 1.0),
            Self::Seek(seconds) => Message::RemoteSeek(*seconds),
            Self::SeekBack => Message::SeekBackward,
            Self::SeekForward => Message::SeekForward,
            Self::FadeOut(seconds) => Message::RemoteFadeOut(*seconds),
            Self::Visualizer(mode) => Message::SetVisualizerMode(*mode),
            Self::PlayUrl(url) => Message::PlayUrlRemote(url.clone()),
            Self::OpenList(name) => Message::OpenSavedList(name.clone()),
            Self::AddToList(name) => Message::AddSelectedToList(name.clone()),
            Self::RenameList(name) => Message::RenameSelectedSavedListTo(name.clone()),
            Self::Search(query) => Message::SearchRemote(query.clone()),
            Self::CatalogSearch(query) => Message::CatalogSearchRemote(query.clone()),
            Self::SaveList => Message::ToggleSaveList,
            Self::SavePreset => Message::ToggleSavePreset,
            Self::RemoveSelected => Message::RemoveSelectedBrowse,
            Self::PlayNext => Message::PlayNextSelected,
            Self::RemoveAll => Message::RemoveAllBrowse,
            Self::RemoveDuplicates => Message::RemoveDuplicatesBrowse,
            Self::EqProcessing => Message::ToggleEqualizer,
            Self::EqAuto => Message::ToggleEqAuto,
            Self::DeletePreset(name) => Message::DeleteNamedPreset(name.clone()),
            Self::EqPreset(name) => Message::ApplyNamedEqPreset(name.clone()),
            Self::ReverseBrowse => Message::ReverseBrowse,
            Self::RandomizeBrowse => Message::RandomizeBrowse,
            Self::MoveRowUp => Message::MoveSelectedRowUp,
            Self::MoveRowDown => Message::MoveSelectedRowDown,
            Self::MoveRowToTop => Message::MoveSelectedRowToTop,
            Self::MoveRowToBottom => Message::MoveSelectedRowToBottom,
            Self::MoveListUp => Message::MoveSelectedSavedListUp,
            Self::MoveListDown => Message::MoveSelectedSavedListDown,
            Self::DeleteList => Message::DeleteSelectedSavedList,
            Self::MoveSelectionUp => Message::MoveBrowseSelectionUp,
            Self::MoveSelectionDown => Message::MoveBrowseSelectionDown,
            Self::OpenSelected => Message::OpenSelected,
            Self::OpenBrowseContext => Message::OpenBrowseContext,
            Self::ScrollTop => Message::ScrollBrowseToTop,
            Self::ScrollBottom => Message::ScrollBrowseToBottom,
            Self::ScrollPageUp => Message::ScrollBrowsePageUp,
            Self::ScrollPageDown => Message::ScrollBrowsePageDown,
            Self::VolumeUp => Message::VolumeUp,
            Self::VolumeDown => Message::VolumeDown,
            Self::BalanceLeft => Message::BalanceLeft,
            Self::BalanceRight => Message::BalanceRight,
            Self::View(name) => match name {
                ViewName::AllSongs => Message::ShowAllSongs,
                ViewName::AllAlbums => Message::ShowAllAlbums,
                ViewName::RecentlyAdded => Message::ShowRecentlyAdded,
                ViewName::RecentlyPlayed => Message::ShowRecentlyPlayed,
                ViewName::Playlists => Message::ShowPlaylists,
                ViewName::Genres => Message::ShowGenres,
                ViewName::Years => Message::ShowYears,
                ViewName::Composers => Message::ShowComposers,
            },
        }
    }
}

/// Parses one command whose value is the whole remainder of the line after
/// `name`, trimmed: `play-url`'s, `bookmark`'s, and `delete-bookmark`'s URL,
/// `search`'s and `catalog-search`'s query, and `open-list`'s, `add-to-list`'s,
/// and `rename-list`'s saved-list names all carry spaces and punctuation, so
/// they cannot use the one-word grammar [`parse_line`] applies to the other
/// commands.
///
/// Returns `None` when `trimmed` does not start with `name`, or when the text
/// after it does not start with whitespace, so a longer word is not mistaken
/// for the command. For the command itself, a bare name or a value carrying a
/// control character is `Some(Err(reason))`; otherwise `Some(Ok(command))`
/// wraps the trimmed value. The control character is refused because the line
/// carries one command: a newline would split it, and any other control would
/// reach the UI and the reply echo raw.
fn remainder_argument(
    trimmed: &str,
    name: &str,
    noun: &str,
    command: fn(String) -> Command,
) -> Option<Result<Command, String>> {
    let rest = trimmed.strip_prefix(name)?;
    if rest.is_empty() {
        return Some(Err(format!("{name} needs a {noun}")));
    }
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let value = rest.trim();
    if value.chars().any(char::is_control) {
        return Some(Err(format!(
            "{name} takes a {noun} with no control characters"
        )));
    }
    Some(Ok(command(value.to_string())))
}

/// Parses one socket line into a [`Command`].
///
/// The grammar is one command per line: a lower-case command name, for
/// [`Command::Volume`] and [`Command::Balance`] one whole-number level from 0
/// to 100, for [`Command::Seek`] one non-negative whole number of seconds, for
/// [`Command::FadeOut`] one whole number of seconds from
/// [`MIN_FADE_OUT_SECS`] to [`MAX_FADE_OUT_SECS`], for
/// [`Command::Visualizer`] one of the three mode words, for [`Command::View`]
/// one of the eight root-view words, and for
/// [`Command::PlayUrl`], [`Command::Bookmark`], [`Command::DeleteBookmark`],
/// [`Command::Search`], [`Command::CatalogSearch`], [`Command::OpenList`],
/// [`Command::RenameList`], [`Command::DeletePreset`], [`Command::EqPreset`],
/// and [`Command::AddToList`] the whole remainder of the line after the name,
/// trimmed, so a URL's, query's, saved-list name's, or preset name's own spaces
/// and punctuation survive. The panel commands
/// [`Command::EqualizerPanel`] and [`Command::LibraryPanel`],
/// [`Command::OptionsMenu`], [`Command::SortMenu`], the naming panels
/// [`Command::SaveList`] and [`Command::SavePreset`], the transient
/// panels [`Command::FileInfo`], [`Command::Preferences`], [`Command::JumpTime`],
/// [`Command::JumpFile`], [`Command::About`], and [`Command::Bookmarks`],
/// [`Command::EqProcessing`],
/// [`Command::EqAuto`], [`Command::ReverseBrowse`],
/// [`Command::RandomizeBrowse`], [`Command::MoveRowUp`],
/// [`Command::MoveRowDown`], [`Command::MoveRowToTop`],
/// [`Command::MoveRowToBottom`], [`Command::MoveListUp`],
/// [`Command::MoveListDown`], [`Command::DeleteList`], [`Command::MoveSelectionUp`],
/// [`Command::MoveSelectionDown`], [`Command::OpenSelected`],
/// [`Command::OpenBrowseContext`], [`Command::ScrollTop`],
/// [`Command::ScrollBottom`], [`Command::ScrollPageUp`],
/// [`Command::ScrollPageDown`], [`Command::VolumeUp`],
/// [`Command::VolumeDown`], [`Command::BalanceLeft`],
/// [`Command::BalanceRight`], [`Command::FadeStop`],
/// [`Command::FirstTrack`], [`Command::LastTrack`],
/// [`Command::RemoveSelected`], [`Command::PlayNext`], [`Command::RemoveAll`], and
/// [`Command::RemoveDuplicates`], the relative seeks
/// [`Command::SeekBack`] and [`Command::SeekForward`], the ten-song jumps
/// [`Command::BackTen`] and [`Command::ForwardTen`], and the browse-navigation
/// commands [`Command::Back`] and [`Command::ReloadLibrary`], take no
/// argument, like the other toggles. Surrounding
/// whitespace (including the client's trailing newline) is ignored, but a
/// missing or extra argument is refused rather than guessed at, so a garbled
/// line cannot act as a different command.
///
/// # Errors
///
/// Returns the reason the line is not a command, ready to send back to the
/// client: an empty line, an unknown command name, a `play-url`, `bookmark`, or
/// `delete-bookmark` with no URL or a URL containing a control character, an
/// `open-list`, `rename-list`, `add-to-list`, or `delete-preset` with no name or
/// a name containing a control character, an `eq-preset` with no preset name or
/// a name
/// containing a control character, a `search` or `catalog-search` with no
/// query or a query containing a control character, a volume or balance level that is not
/// a whole number from 0 to 100, a seek position that is not a non-negative
/// whole number of seconds, a fade-out length that is not a whole number from
/// 1 to 10 seconds, a visualizer mode that is not one of the three accepted
/// words, a view name that is not one of the eight accepted words, or an
/// argument after a command that takes none.
pub fn parse_line(line: &str) -> Result<Command, String> {
    let trimmed = line.trim();
    // A URL, a search query, a saved list's name, and a preset name all carry
    // their own spaces and punctuation, so the commands below take the whole
    // remainder rather than the next whitespace-delimited word. Any other name
    // still falls through to the one-word grammar below.
    if let Some(result) = remainder_argument(trimmed, "play-url", "URL", Command::PlayUrl) {
        return result;
    }
    // `remainder_argument` needs whitespace after the name, so the one-word
    // `bookmarks` toggle still falls through to the grammar below while
    // `bookmark <url>` takes the whole remainder.
    if let Some(result) = remainder_argument(trimmed, "bookmark", "URL", Command::Bookmark) {
        return result;
    }
    if let Some(result) = remainder_argument(trimmed, "search", "query", Command::Search) {
        return result;
    }
    if let Some(result) =
        remainder_argument(trimmed, "catalog-search", "query", Command::CatalogSearch)
    {
        return result;
    }
    if let Some(result) =
        remainder_argument(trimmed, "open-list", "saved list name", Command::OpenList)
    {
        return result;
    }
    if let Some(result) =
        remainder_argument(trimmed, "delete-bookmark", "URL", Command::DeleteBookmark)
    {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "rename-list",
        "saved list name",
        Command::RenameList,
    ) {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "delete-preset",
        "preset name",
        Command::DeletePreset,
    ) {
        return result;
    }
    if let Some(result) = remainder_argument(trimmed, "eq-preset", "preset name", Command::EqPreset)
    {
        return result;
    }
    if let Some(result) = remainder_argument(
        trimmed,
        "add-to-list",
        "saved list name",
        Command::AddToList,
    ) {
        return result;
    }
    let mut parts = line.split_whitespace();
    let Some(name) = parts.next() else {
        return Err("empty command".to_string());
    };
    let command = match name {
        "play" => Command::Play,
        "pause" => Command::Pause,
        "stop" => Command::Stop,
        "fade-stop" => Command::FadeStop,
        "quit" => Command::Quit,
        "next" => Command::Next,
        "prev" => Command::Previous,
        "next-album" => Command::NextAlbum,
        "prev-album" => Command::PreviousAlbum,
        "first-track" => Command::FirstTrack,
        "last-track" => Command::LastTrack,
        "back-10" => Command::BackTen,
        "forward-10" => Command::ForwardTen,
        "back" => Command::Back,
        "reload-library" => Command::ReloadLibrary,
        "shade" => Command::Shade,
        "unshade" => Command::Unshade,
        "playlist-window" => Command::PlaylistWindow,
        "visualization-window" => Command::VisualizationWindow,
        "equalizer" => Command::EqualizerPanel,
        "library" => Command::LibraryPanel,
        "options" => Command::OptionsMenu,
        "sort-menu" => Command::SortMenu,
        "file-info" => Command::FileInfo,
        "preferences" => Command::Preferences,
        "jump-time" => Command::JumpTime,
        "jump-file" => Command::JumpFile,
        "about" => Command::About,
        "bookmarks" => Command::Bookmarks,
        "save-list" => Command::SaveList,
        "save-preset" => Command::SavePreset,
        "remove-selected" => Command::RemoveSelected,
        "play-next" => Command::PlayNext,
        "remove-all" => Command::RemoveAll,
        "remove-duplicates" => Command::RemoveDuplicates,
        "repeat" => Command::Repeat,
        "shuffle" => Command::Shuffle,
        "stop-after-current" => Command::StopAfterCurrent,
        "manual-advance" => Command::ManualAdvance,
        "always-on-top" => Command::AlwaysOnTop,
        "time-display" => Command::TimeDisplay,
        "autoscroll" => Command::Autoscroll,
        "eq-processing" => Command::EqProcessing,
        "eq-auto" => Command::EqAuto,
        "reverse-browse" => Command::ReverseBrowse,
        "randomize-browse" => Command::RandomizeBrowse,
        "move-row-up" => Command::MoveRowUp,
        "move-row-down" => Command::MoveRowDown,
        "move-row-to-top" => Command::MoveRowToTop,
        "move-row-to-bottom" => Command::MoveRowToBottom,
        "move-list-up" => Command::MoveListUp,
        "move-list-down" => Command::MoveListDown,
        "delete-list" => Command::DeleteList,
        "move-selection-up" => Command::MoveSelectionUp,
        "move-selection-down" => Command::MoveSelectionDown,
        "open-selected" => Command::OpenSelected,
        "open-browse-context" => Command::OpenBrowseContext,
        "scroll-top" => Command::ScrollTop,
        "scroll-bottom" => Command::ScrollBottom,
        "scroll-page-up" => Command::ScrollPageUp,
        "scroll-page-down" => Command::ScrollPageDown,
        "volume-up" => Command::VolumeUp,
        "volume-down" => Command::VolumeDown,
        "balance-left" => Command::BalanceLeft,
        "balance-right" => Command::BalanceRight,
        "view" => {
            let Some(value) = parts.next() else {
                return Err(
                    "view needs one of all-songs, all-albums, recently-added, recently-played, playlists, genres, years, or composers"
                        .to_string(),
                );
            };
            let Some(name) = ViewName::from_key(value) else {
                return Err(format!(
                    "view {value:?} is not one of all-songs, all-albums, recently-added, recently-played, playlists, genres, years, or composers"
                ));
            };
            Command::View(name)
        }
        "volume" => {
            let Some(value) = parts.next() else {
                return Err("volume needs a level from 0 to 100".to_string());
            };
            let level: u8 = value.parse().map_err(|_| {
                format!("volume level {value:?} is not a whole number from 0 to 100")
            })?;
            if level > 100 {
                return Err(format!(
                    "volume level {value:?} is above 100; the volume range is 0 to 100"
                ));
            }
            Command::Volume(level)
        }
        "balance" => {
            let Some(value) = parts.next() else {
                return Err("balance needs a level from 0 to 100".to_string());
            };
            let level: u8 = value.parse().map_err(|_| {
                format!("balance level {value:?} is not a whole number from 0 to 100")
            })?;
            if level > 100 {
                return Err(format!(
                    "balance level {value:?} is above 100; the balance range is 0 to 100"
                ));
            }
            Command::Balance(level)
        }
        "seek" => {
            let Some(value) = parts.next() else {
                return Err("seek needs a position in whole seconds".to_string());
            };
            let seconds: u64 = value.parse().map_err(|_| {
                format!("seek position {value:?} is not a non-negative whole number of seconds")
            })?;
            Command::Seek(seconds)
        }
        "seek-back" => Command::SeekBack,
        "seek-forward" => Command::SeekForward,
        "fade-out" => {
            let Some(value) = parts.next() else {
                return Err("fade-out needs a length from 1 to 10 seconds".to_string());
            };
            let seconds: u8 = value.parse().map_err(|_| {
                format!("fade-out length {value:?} is not a whole number from 1 to 10 seconds")
            })?;
            if !(MIN_FADE_OUT_SECS..=MAX_FADE_OUT_SECS).contains(&seconds) {
                return Err(format!(
                    "fade-out length {value:?} is not a whole number from 1 to 10 seconds"
                ));
            }
            Command::FadeOut(seconds)
        }
        "visualizer" => {
            let Some(value) = parts.next() else {
                return Err("visualizer needs one of spectrum, scope, or off".to_string());
            };
            let Some(mode) = VisualizerMode::from_key(value) else {
                return Err(format!(
                    "visualizer mode {value:?} is not one of spectrum, scope, or off"
                ));
            };
            Command::Visualizer(mode)
        }
        other => return Err(format!("unknown command {other:?}")),
    };
    if let Some(extra) = parts.next() {
        return Err(format!("unexpected argument {extra:?} after {name:?}"));
    }
    Ok(command)
}
