//! The remote-control wire protocol: the command vocabulary, the canonical
//! line each command sends, and the parser that turns a line back into a
//! command. The vocabulary lives here; the canonical line is in [`mod@line`], the
//! command-to-message mapping in [`dispatch`], the parser in [`parse`], and the
//! sort-field and view-name wire values in [`values`].

mod dispatch;
mod line;
mod parse;
mod values;

pub use parse::parse_line;
pub use values::{SortField, ViewName};

use crate::settings::VisualizerMode;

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
/// player. Beyond the transport and window controls Winamp 2.x's `/PLAY`,
/// `/NEXT`, … switches drive, the set covers panel toggles, browse views and
/// list edits, saved-list and equalizer-preset management, and settings flags.
/// Each variant's doc states its effect; the canonical wire line is in
/// [`mod@line`] and the message it delivers in [`dispatch`].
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
    /// Empty the offline browse cache beside the settings file — the same
    /// queued clear a browser sign-in flow or the Preferences `Sign out` row
    /// runs — without signing out: the in-memory snapshot drops, an empty
    /// cache file is published, and cached reads answer nothing until the
    /// clear finishes. It changes no playback, selection, panel, or settings
    /// state.
    ClearCache,
    /// Read-only query for the current track and transport state: the running
    /// player answers with one line — the state word, the Now Playing bar's
    /// label, and its time readout — instead of queueing an action. It changes
    /// no playback, selection, panel, or settings state. See [`Command::is_query`].
    NowPlaying,
    /// Roll the window up into shade mode.
    Shade,
    /// Restore a shaded window.
    Unshade,
    /// Toggle the separate playlist editor window open or closed.
    PlaylistWindow,
    /// Roll the playlist editor window up into shade mode, idempotently.
    PlaylistWindowShade,
    /// Restore a shaded playlist editor window, idempotently.
    PlaylistWindowUnshade,
    /// Toggle the separate visualization window open or closed.
    VisualizationWindow,
    /// Enter the open visualization window's fullscreen mode, idempotently. It
    /// acts on an open window only: with none open it is a no-op that leaves
    /// the fullscreen flag clear, so the next open still starts windowed, and
    /// when the window is already fullscreen it changes nothing. It never
    /// opens, closes, moves, or resizes a window.
    VisualizationFullscreen,
    /// Return the visualization window to its remembered windowed mode,
    /// idempotently. Like [`Command::VisualizationFullscreen`] it acts on an
    /// open window only and is a no-op when the window is already windowed or
    /// none is open.
    VisualizationWindowed,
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
    /// Reorder the showing browse list by `field` in ascending order, exactly
    /// like the Sort panel's `<field>: Asc` row: one-shot, that list's epoch
    /// bumped, its selection cleared, and its cached titles and labels
    /// reordered with the rows. It neither opens nor closes the panel, so a
    /// closed panel stays closed and an open one stays open, and a field the
    /// showing level does not offer is a no-op. Every other list, the view, the
    /// search state, and playback are unchanged.
    Sort(SortField),
    /// Reorder the showing browse list by `field` in descending order, exactly
    /// like the Sort panel's `<field>: Desc` row, with the same one-shot and
    /// panel-untouched rules as [`Command::Sort`].
    SortDescending(SortField),
    /// Toggle the transient File info panel, like Alt+3, the LCD strip's `I`,
    /// and the browse context menu's `File info` row.
    FileInfo,
    /// Store the trimmed text as the note of the song the File info panel would
    /// name — the showing song list's selected row, otherwise the current
    /// track — exactly as the panel's `Edit note` box does, without opening,
    /// closing, or editing either note panel and without moving the selection
    /// or view or changing playback. It replaces an existing note; no target
    /// is a no-op.
    SetNote(String),
    /// Remove the note of the song the File info panel would name, exactly as
    /// the `Edit note` box does with a blank submit, without opening, closing,
    /// or editing either note panel and without moving the selection or view or
    /// changing playback. No target, or a target with no note, is a no-op.
    ClearNote,
    /// Store the trimmed text as `WinampPlayer::title_format`, changing only
    /// that saved setting: the next window title, Now Playing label, and
    /// marquee render through it. It never opens, closes, or edits the
    /// Preferences panel or its title box and note, matches the panel's title
    /// submit's trim, and a blank text clears the format like an empty box.
    SetTitleFormat(String),
    /// Clear `WinampPlayer::title_format`, restoring the built-in
    /// `<number><artist> - <title>` naming exactly as an empty Preferences
    /// title box does. It never opens, closes, or edits the Preferences panel
    /// or its title box and note.
    ClearTitleFormat,
    /// Store `path` as `WinampPlayer::skin_path`, changing only the saved
    /// `skin=` line the next launch installs a palette from. The client reads
    /// and decodes the pack before sending it, so an accepted path names a
    /// readable pack; the running window keeps its current palette until the
    /// next launch. It never opens, closes, or edits the Preferences panel or
    /// its skin box and note.
    SetSkin(String),
    /// Clear `WinampPlayer::skin_path`, returning to the base palette at the
    /// next launch exactly as an empty Preferences skin box does. It never
    /// opens, closes, or edits the Preferences panel or its skin box and note.
    ClearSkin,
    /// Store `name` as `WinampPlayer::audio_device` and ask the audio backend
    /// to switch to it, exactly as a press on the Preferences device row does
    /// with the panel closed: the same-device no-op applies, a blank name
    /// selects the host default, and the reply is bounded by the backend's
    /// switch timeout. It changes only the saved device and the backend switch
    /// that setting drives; it never opens, closes, or edits the Preferences
    /// panel or its device row and note.
    SetOutputDevice(String),
    /// Clear `WinampPlayer::audio_device`, selecting the host default exactly
    /// as the Preferences device row's `Default` pick does. It changes only the
    /// saved device and the backend switch it drives, never opening, closing,
    /// or editing the Preferences panel or its device row and note.
    ClearOutputDevice,
    /// Toggle the transient Preferences panel, like Ctrl+P and the OPTIONS
    /// `Preferences...` row.
    Preferences,
    /// Sign out of the stored Apple Music account, exactly as the Preferences
    /// panel's `Sign out` row does: clear the stored session and the saved
    /// token, drop the recorded remote playlist ids and the offline browse
    /// cache, latch the sign-out for the save path, and reload the sample
    /// library's artists list. It never opens, closes, or edits the
    /// Preferences panel. With no stored session, or with a sign-in flow
    /// pending, it changes nothing.
    SignOut,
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
    /// Empty the saved stream bookmark list without opening, reading, or
    /// writing the BOOKMARKS panel, like the panel's `Clear all` but usable
    /// while the panel is closed. Playback, the Play URL panel, the last-played
    /// URL, and every other setting stay untouched; an already-empty list is a
    /// no-op.
    ClearBookmarks,
    /// Drop every saved keymap override, restoring the whole classic binding
    /// table, like the Preferences panel's key row `Reset all` but usable with
    /// the panel closed and without opening, reading, or writing it. Every
    /// other setting, panel, and playback state stays untouched; the emptied
    /// map reaches the settings snapshot at the next save, and a map with no
    /// overrides is a no-op.
    ResetKeys,
    /// Bind one keyboard override: apply `value`'s `<action>=<keysym>` pair —
    /// the settings file's `key-<action>=` row shape — through
    /// [`crate::settings::keymap::Keymap::set`], the same validator the
    /// settings rows and the Preferences key row's `Set` use, like that button
    /// but usable with the panel closed and without opening, reading, or
    /// writing it. An accepted binding applies to the running window at once
    /// and reaches the settings snapshot at the next save. A refused value —
    /// an unknown action, a malformed keysym, or a chord another saved
    /// override claims, or a value with no `=` at all — leaves the map
    /// untouched and reports one stderr line naming the problem. Every other
    /// setting, panel, and playback state stays untouched.
    SetKey(String),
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
    /// Toggle the LCD time readout between elapsed and remaining time, like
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
    /// Play the saved song list by name, exactly as choosing its `Play list`
    /// row does: resolve its ids in saved order under the Songs view with the
    /// saved list's stored name as the origin, then start its first song. An
    /// unknown name is a no-op.
    PlayList(String),
    /// Append the showing song level's selected row to the saved list whose
    /// stored name matches the given name ignoring ASCII case, exactly as the
    /// `ADD TO LIST` panel's `Save` does: the local append plus the mirrored
    /// Apple Music append when signed in. It never opens the panel, and is a
    /// no-op off `Songs`, `All Songs`, and `Recently Played`, with no selected
    /// row, or with an unknown name.
    AddToList(String),
    /// Append the current track (`AppState::current_track`) to the saved list
    /// whose stored name matches the given name ignoring ASCII case, exactly
    /// as the OPTIONS menu's `Add to list` row would after the `ADD TO LIST`
    /// panel's `Save` finds that list: the local append plus the mirrored
    /// Apple Music append when signed in. It never opens the panel, works
    /// whatever view is showing, and is a no-op with no current track, a
    /// synthetic `url:` current track, or an unknown name.
    AddCurrentToList(String),
    /// the saved list whose stored name matches the given name ignoring ASCII
    /// case, through the same bulk append core the `ADD TO LIST` panel's `Save`
    /// uses: the local append plus one mirrored Apple Music append when signed
    /// in. It never opens the panel, and is a no-op off `Songs`, `All Songs`,
    /// and `Recently Played`, while that list is loading, failed, or empty, or
    /// with an unknown name.
    AddAllToList(String),
    /// Append every song of the selected album on the showing album level to
    /// the saved list whose stored name matches the given name ignoring ASCII
    /// case, through the same bulk append core the `ADD TO LIST` panel's
    /// `Save` uses: the local append in the album's fetched order plus one
    /// mirrored Apple Music append when signed in. It never opens the panel or
    /// switches view, and is a no-op off `Albums`, `All Albums`, and
    /// `Recently Added`, with no selected row, with an unknown name, or when
    /// the album fetch fails or returns no songs.
    AddAlbumToList(String),
    /// Append every song of the selected artist row on `Artists` to the saved
    /// list whose stored name matches the given name ignoring ASCII case,
    /// through the same bulk append core the `ADD TO LIST` panel's `Save`
    /// uses: the local append in the artist fetch's album order plus one
    /// mirrored Apple Music append when signed in. It never opens the panel or
    /// switches view, and is a no-op off `Artists`, with no selected row, with
    /// an unknown name, or when the artist fetch fails or returns no songs.
    AddArtistToList(String),
    /// Append every stored song id of the selected saved list, in stored order,
    /// to the saved list whose stored name matches the given name ignoring
    /// ASCII case, through the same bulk append core the `ADD TO LIST` panel's
    /// `Save` uses: the local append plus one mirrored Apple Music append when
    /// signed in. The source is the selected `Playlists` row, so it never opens
    /// the panel or switches view and is a no-op off `Playlists`, on a library
    /// playlist row, with no selected row, for a source list storing no ids,
    /// or with an unknown name. It schedules no fetch and changes no view,
    /// selection, showing rows, or playback.
    AddListToList(String),
    /// Append every song of the selected genre, year, or composer row on the
    /// showing group level to the saved list whose stored name matches the
    /// given name ignoring ASCII case, through the same bulk append core the
    /// `ADD TO LIST` panel's `Save` uses: the local append in the group's
    /// stored order plus one mirrored Apple Music append when signed in. It
    /// never opens the panel or switches view, changes no selection or
    /// playback, schedules no fetch, and is a no-op off `Genres`, `Years`, and
    /// `Composers`, with no selected row, for a group with no songs, or with
    /// an unknown name.
    AddGroupToList(String),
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
    /// Empty the library search box, like the `Clear` button beside it: with a
    /// search showing it also leaves the search exactly as `Back` does, and
    /// with none showing it changes only the box text. It fetches nothing and
    /// touches no other list, selection, or playback.
    ClearSearch,
    /// Toggle the Save list naming panel, like Ctrl+S, the browse row's
    /// `Save list` button, and the row context menu's `Save list`.
    SaveList,
    /// Save the showing song list's ids, in showing order, under the given
    /// name, exactly as the Save list panel's `Save` does but without opening
    /// or changing that panel; a signed-in player also offers it to Apple
    /// Music. A blank, colon-bearing, or line-break name, and any view but
    /// the shared Songs, flat All Songs, or flat Recently Played list, or an
    /// empty, loading, or failed one, is a no-op.
    SaveListAs(String),
    /// Write the showing song list's ids to `path` exactly as the Export
    /// list panel's `Save` does but without opening or changing that panel:
    /// the ids in showing order, one per line with a trailing newline, and
    /// nothing else, with a relative path resolving against the player's
    /// current directory and an existing file overwritten. A view whose
    /// showing list is not exportable — any other view, or an empty,
    /// loading, or failed one — is a no-op that writes nothing. It never
    /// opens, closes, or edits the Export list panel or its box text and
    /// note, and selection, view, and playback are unchanged.
    ExportList(String),
    /// Read the list file at `path` — trimmed non-blank non-`#` lines are
    /// song ids in file order — and store them as a saved list named after
    /// the file's stem, exactly as the Import list panel's `Save` does but
    /// without opening or changing that panel: an existing list whose name
    /// matches ignoring ASCII case is replaced in place keeping its stored
    /// name and position, otherwise the list pushes onto the end. Every
    /// refusal — an unreadable file, a file holding no song ids, an id the
    /// settings line cannot carry, a refused stem — stores nothing. Import
    /// is local-only: no Apple Music request is issued and no Save list
    /// panel state changes, even signed in, and any existing remote copy is
    /// left alone.
    ImportList(String),
    /// Toggle the Save preset naming panel, like the equalizer pick list's
    /// `Save preset…` row.
    SavePreset,
    /// Save the equalizer's live preamp and band gains under the given name,
    /// exactly as the Save preset panel's `Save` does but without opening or
    /// changing that panel: an existing saved custom matching the name
    /// ignoring ASCII case has only its curve replaced in place, keeping its
    /// stored name and position, while a new name appends a saved custom. It
    /// never applies the saved curve or changes the live curve, ON/AUTO, the
    /// applied custom, `eq_preset`, the pick list, playback, or any other
    /// saved preset; a built-in or unusable name is a no-op.
    SavePresetAs(String),
    /// Remove the showing **Songs** list's selected row, like Delete and the
    /// row context menu's `Remove`.
    RemoveSelected,
    /// Play the showing album list's selected row, like the row context menu's
    /// `Play album`: the three album views **Albums**, **All Albums**, and
    /// **Recently Added** only, loading that album's songs into the Songs view
    /// and starting its first one. It is a no-op with no selection, off those
    /// views, or on a loading or failed list, and changes no setting or saved
    /// data, never persisted.
    PlayAlbum,
    /// Play the showing **Artists** list's selected artist, like the row
    /// context menu's `Play artist`: loading every song of that artist's
    /// albums into the Songs view in album order and starting the first one.
    /// It is a no-op with no selection, on every other view, or on a loading
    /// or failed list, and changes no setting or saved data, never persisted.
    PlayArtist,
    /// Play the showing group list's selected row, like the row context menu's
    /// `Play genre`/`Play year`/`Play composer`: `CurrentView::Genres`,
    /// `CurrentView::Years`, and `CurrentView::Composers` only, loading that
    /// group's already-fetched songs into the Songs view and starting the
    /// first one. It is a no-op with no selection, on every other view, or on
    /// a loading or failed list, and changes no setting or saved data, never
    /// persisted.
    PlayGroup,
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
    /// Keep only the showing **Songs** list's selected row, at the top and
    /// selected, like the row context menu's `Crop`. A no-op off
    /// `CurrentView::Songs`, with no selection, with fewer than two rows, or on
    /// a loading or failed list.
    Crop,
    /// Toggle the equalizer's on/off processing flag, like the equalizer
    /// panel's ON button.
    EqProcessing,
    /// Toggle the equalizer's AUTO flag, like the equalizer panel's AUTO
    /// button.
    EqAuto,
    /// Set the equalizer's preamp gain to a whole number of decibels from
    /// `GAIN_MIN_DB` to `GAIN_MAX_DB`, through the same clamped setter and
    /// backend forward as the preamp slider's drag: it clears the pick list's
    /// selected preset and leaves the other gains, `applied_custom_preset`, the
    /// ON/AUTO flags, the panel's shown/hidden state, and the saved preset
    /// table alone. Unlike a drag it sets no `mixer_drag` and shows no
    /// `Preamp:` LCD readout, and unlike `eq-preset` it changes no preset name
    /// or saved custom.
    EqPreamp(i8),
    /// Set one equalizer band's gain to a whole number of decibels from
    /// `GAIN_MIN_DB` to `GAIN_MAX_DB`. `usize` is the zero-based slider index
    /// in `BAND_FREQUENCIES` order (the form `AppState::set_eq_band` takes);
    /// the wire spelling is one-based. It goes through the same clamped setter
    /// and backend forward as that band slider's drag: it clears the pick
    /// list's selected preset and leaves the other gains, `applied_custom_preset`,
    /// the ON/AUTO flags, the panel's shown/hidden state, and the saved preset
    /// table alone. Unlike a drag it sets no `mixer_drag` and shows no `EQ:`
    /// LCD readout, and unlike `eq-preset` it changes no preset name or saved
    /// custom.
    EqBand(usize, i8),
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
    /// Set every equalizer band to one whole-decibel gain from -12 through +12,
    /// like a press on the dB scale labels: it stores the gain in all ten
    /// bands, clears the preset selection, leaves the preamp, the on/off and
    /// AUTO flags, panel visibility, playback, and every list alone, and
    /// forwards the curve to the audio backend. It opens no panel and adds no
    /// persisted setting.
    EqBands(i8),
    /// Rename the saved custom equalizer preset the pick list last applied to
    /// the whole trimmed argument as its new name, exactly as the `RENAME
    /// PRESET` panel's `Save` does after it accepts the name: in place,
    /// keeping the target's stored position, preamp, and bands and following
    /// the applied name. It never opens or edits the panel, and a blank,
    /// colon-bearing, line-break, built-in, taken, stale, or unknown name
    /// changes nothing.
    RenamePreset(String),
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
    /// Select the showing browse list's one-based `row`, counting from 1 like
    /// the row numbers the lists draw, without opening it: the blue selection
    /// bar lands on that row and the list reveals it if it is off screen.
    /// One-shot and local, changing no view, rows, selection of another list,
    /// playback, fetch, setting, or saved list; the row that is already
    /// selected stays selected and does not open, and a row number past the
    /// list, an empty list, or a loading or failed list changes nothing.
    SelectRow(usize),
    /// Open the showing browse list's selected row, like the `Open` button,
    /// Enter, and the rebindable `open-selected` action: drill into an artist,
    /// album, playlist, genre, year, or composer, or play a song, and a no-op
    /// with no selected row.
    OpenSelected,
    /// Open the context menu for the showing browse list's selected row, like
    /// Shift+F10 and the rebindable `open-browse-context` action: no
    /// navigation, no playback, and a no-op with no selected row.
    OpenBrowseContext,
    /// Close whichever transient panel is showing — About, Options, File info,
    /// Jump to time, Preferences, Save preset, Save list, Export list, Import list,
    /// Add to list, Play URL, Bookmarks, Sort, Jump to File, or the browse context menu —
    /// exactly as a plain or Shift-held Escape press does, and a no-op when
    /// none is open. It never opens a panel, exits the player, or touches the
    /// docked equalizer and library sections or the separate playlist and
    /// visualization windows.
    Dismiss,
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
    /// Move the selected saved list to the first stored position, like the
    /// Playlists context menu's `Move list to top` row: one-shot and local to
    /// that view.
    MoveListToTop,
    /// Move the selected saved list to the last stored position, like the
    /// Playlists context menu's `Move list to bottom` row.
    MoveListToBottom,
    /// Delete the selected saved list and its Playlists row, like the
    /// Playlists context menu's `Delete list` row: one-shot and local.
    DeleteList,
}

impl Command {
    /// Whether this command is a read-only query: the listener answers it with
    /// a payload line instead of queueing it as an action the player accepts
    /// with `ok <line>`. Today only [`Command::NowPlaying`] is one; every
    /// other variant is an action, and [`Command::message`] maps every action
    /// to its player message while a query maps to no message at all.
    #[must_use]
    pub fn is_query(&self) -> bool {
        matches!(self, Self::NowPlaying)
    }
}
