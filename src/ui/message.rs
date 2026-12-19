//! The UI's event vocabulary: every `Message` the iced loop routes to a
//! handler. Kept apart from the app model and the `update` dispatch table so a
//! new event and its handler can be read without the rest of the shell.

use std::time::Duration;

use crate::audio::{PlaybackFormat, Spectrum};
use crate::equalizer::PresetChoice;
use crate::library::{Album, Artist, Playlist, Song};
use crate::music_error::AppleMusicError;
use crate::settings::VisualizerMode;
use crate::ui::composers::Composer;
use crate::ui::genres::Genre;
use crate::ui::years::Year;

mod context;
mod options;
mod sort;

pub(crate) use context::{BrowseContextAction, BrowseContextRow};
pub(crate) use options::{OptionsChoice, OptionsRow};
pub(crate) use sort::{SortField, SortOrder};

/// Why the backend was asked for its output devices: opening the Preferences
/// panel, or a press on its `Refresh` button. The cause rides on the reply
/// because a refresh's failure replaces whatever note the row held, while an
/// open's failure must leave a newer pick's note alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeviceQueryCause {
    /// The panel is opening and seeded the row with the list-pending note.
    Open,
    /// The `Refresh` button asked for the list again in place.
    Refresh,
}

/// What a stopped transport's id replay resolved to: the library song, a
/// library that answered "no such id" (a stale restored id), or a lookup that
/// failed and was already reported with its cause. The distinction keeps a
/// failed lookup from being logged as a missing library row.
#[derive(Debug, Clone)]
pub(crate) enum ReplayLookup {
    /// The id names a song the library knows.
    Song(Box<Song>),
    /// The lookup succeeded and the id names no song in the library.
    Missing,
    /// The lookup itself failed; its cause was already reported.
    Failed,
}

/// Every event the iced loop routes to `update`: transport and playback
/// controls, LCD and equalizer changes, browse navigation, search, sort, and
/// fetch replies, track-completion reports, and window actions. Each variant
/// carries its handler's input; the comments on the variants call out the
/// behavior the names do not show.
#[derive(Debug, Clone)]
pub(crate) enum Message {
    // The system media Play/Pause key: toggles a loaded preview. The
    // on-screen transport row uses the explicit Play and Pause variants
    // below instead, like the X and C keys.
    PlayPause,
    // The explicit Play and Pause controls (the transport row's Play and
    // Pause buttons, the X and C keys, and the system media Play and Pause
    // keys). Play is an explicit set: pressing X always plays. Pause pauses a
    // playing preview, resumes a paused one, and stops a track whose source
    // supplied none.
    Play,
    Pause,
    Stop,
    // Shift+V: fades the playing song out over about two seconds and then
    // stops, like Stop; paused or stopped it is Stop. The saved volume stays.
    FadeOutAndStop,
    // Ctrl+V: arms or disarms "Stop after current", so the playing song's
    // natural end stops playback instead of advancing. It changes no
    // transport state itself.
    ToggleStopAfterCurrent,
    ToggleRepeat,
    // The Shuffle toggle: with it on, a forward step picks a random
    // non-current song from the loaded song list instead of the next in order.
    ToggleShuffle,
    /// The Manual playlist advance toggle: flips only the shared manual-advance
    /// flag (persisted like Repeat and Shuffle) and schedules no work.
    ToggleManualAdvance,
    /// A left press on the overlong scrolling LCD title: starts a hand-scroll drag.
    TitleDragPressed,
    /// The cursor's window-space x during a title drag; scrolls the title by the distance moved.
    TitleDragMoved(f32),
    /// The left button released, or the cursor left the window: ends the title drag.
    TitleDragReleased,
    VolumeChange(f32),
    // The remote-control `volume` command: sets the level and flashes the
    // readout like an arrow-key nudge, without opening a slider drag that
    // only a mouse release, navigation key, or wheel roll would close. No
    // local control sends this; the CLI client does.
    SetVolume(f32),
    /// The release of any `chrome_slider` or equalizer slider drag: the LCD shows the title again.
    MixerReleased,
    // The balance slider's change message, clamped by `AppState::set_balance`.
    BalanceChange(f32),
    // Arrow-key volume nudges: one `views::VOLUME_STEP` up or down, clamped
    // by `AppState::nudge_volume`.
    VolumeUp,
    VolumeDown,
    // Balance-key nudges: one `views::BALANCE_STEP` left or right, clamped
    // by `AppState::set_balance` through `AppState::nudge_balance`; schedules
    // no work.
    BalanceLeft,
    BalanceRight,
    // The mouse wheel's vertical direction over the player panels: positive
    // raises the volume, negative lowers it, and zero is a no-op. The browse
    // list is deliberately outside the area that publishes it, so its own
    // scrollable keeps the wheel.
    VolumeWheel(f32),
    // The mouse wheel's vertical direction over the balance slider: positive
    // moves it right, negative left, and zero is a no-op. Moves only the
    // balance by one `views::BALANCE_STEP` and does not set `mixer_drag`.
    BalanceWheel(f32),
    // The mouse wheel's vertical direction over the equalizer's preamp slider:
    // positive raises the gain, negative lowers it, zero is a no-op. Moves only
    // the preamp by one `views::EQ_STEP` and does not set `mixer_drag`.
    EqPreampWheel(f32),
    // The mouse wheel's vertical direction over equalizer band `usize`:
    // positive raises that band's gain, negative lowers it, zero is a no-op.
    // Moves only that band by one `views::EQ_STEP` and does not set
    // `mixer_drag`; an out-of-range index is a no-op.
    EqBandWheel(usize, f32),
    // Arrow-key seek nudges: one `views::SEEK_STEP_SECS` back or forward.
    SeekBackward,
    SeekForward,
    // The top-row percent seek: `percent` (1–100) of the loaded preview's
    // known length. It is a no-op without a known length or while any
    // transport transition (a Play, Pause, Stop, track selection, or URL play)
    // is still reaching the backend.
    SeekToPercent(u8),
    // The marquee timer's tick: while a volume flash counts down, spend the
    // tick on the flash and hold the title window; otherwise advance the Now
    // Playing title window by one character. The timer runs while the line is
    // too long to fit the LCD's character budget, a volume flash shows, or a
    // fade-out is running (see [`super::subscriptions::subscriptions`]).
    MarqueeTick,
    // The position poll's tick: schedule queries of the loaded preview's
    // position, format, length, and finished state. Keeping the queries in
    // tasks, rather than in `update`, means a slow backend cannot stall the UI
    // thread.
    PositionTick,
    // The position query's reply, stamped with the `position_epoch` that issued
    // it. A reply from before a Stop or a new selection is dropped so it
    // cannot restore the previous track's elapsed value.
    PlaybackPosition {
        epoch: u64,
        position: Option<Duration>,
    },
    // The format query's reply, also stamped with the `position_epoch` that
    // issued it. A reply from before a Stop or a new selection is dropped so
    // it cannot restore the previous track's sample rate and channel mode.
    PlaybackFormat {
        epoch: u64,
        format: Option<PlaybackFormat>,
    },
    // The spectrum poll's tick: schedule a query of the loaded preview's live
    // ten-band spectrum. It runs only while playback is running (see
    // [`super::subscriptions::subscriptions`]), so a paused or stopped player keeps its last bars.
    SpectrumTick,
    // The spectrum query's reply, stamped with the `position_epoch` that
    // issued it. A reply from before a Stop or a new selection is dropped so
    // it cannot restore the previous track's bars.
    Spectrum {
        epoch: u64,
        // Boxed so one spectrum reply does not make every `Message` carry the
        // whole 78-column waveform by value; the reply handler unboxes it.
        spectrum: Option<Box<Spectrum>>,
    },
    // The duration query's reply, also stamped with the `position_epoch` that
    // issued it. It carries the loaded preview's own length, which the seek
    // bar spans; a reply from before a Stop or a new selection is dropped so
    // it cannot scale the bar to the previous preview.
    PlaybackDuration {
        epoch: u64,
        duration: Option<Duration>,
    },
    // The finished-state query's reply, stamped with the `position_epoch` that
    // issued it. `true` means the loaded preview reached its end while playing,
    // so the handler advances the transport as Next would; a reply from before
    // a Stop or a new selection is dropped.
    PlaybackFinished {
        epoch: u64,
        finished: bool,
    },
    // The seek bar's drag: the slider's value in seconds. It only stores the
    // in-progress drag, so dragging never reaches the backend.
    SeekPreviewChanged(f32),
    // The seek bar's release: seeks to the stored drag and clears it.
    SeekPreviewReleased,
    // A remote-control seek to a whole number of seconds from the preview's
    // start. It does nothing when no preview is loaded or while any transport
    // transition (a Play, Pause, Stop, track selection, or URL play) is still
    // reaching the backend.
    RemoteSeek(u64),
    // A remote-control fade-and-stop: stores the 1-to-10-second length as the
    // saved fade length and then runs Shift+V's fade handler. A running fade
    // keeps the total it started with; paused or stopped it acts as Stop.
    RemoteFadeOut(u8),
    // A remote-control `now-playing` query: carries the listener's reply
    // channel, so the handler can answer the waiting client with the one line
    // describing the current track and transport state. It reads state only:
    // it publishes no change, touches no epoch, and schedules no work.
    RemoteNowPlaying(std::sync::mpsc::Sender<String>),
    // The LCD time readout's mode toggle: flips between elapsed and remaining
    // time. It changes no playback state.
    ToggleTimeDisplay,
    // The indicator strip's V control: hides the LCD visualizer, or shows it
    // again in the drawing that was showing. It flips only the LCD's display
    // flag, changes no playback state, and schedules no work; the stored
    // spectrum and its poll keep running.
    ToggleVisualizer,
    // The visualizer row's click: cycles the LCD's drawing spectrum → scope →
    // hidden → spectrum. It changes only the display mode, changes no
    // playback state, and schedules no work; the stored spectrum and its poll
    // keep running.
    CycleVisualizerMode,
    // A remote-control command that selects the LCD's drawing exactly:
    // spectrum, oscilloscope, or hidden. Like the row's cycle it changes only
    // the display mode, changes no playback state, schedules no work, and
    // leaves the stored spectrum and its poll running.
    SetVisualizerMode(VisualizerMode),
    // A remote-control play-url command: opens the Play URL panel seeded with
    // the URL, closing every other transient panel and restoring a shaded
    // window first, then plays it through the panel's own submit path, so a
    // success closes the panel and a refusal leaves it open with the report.
    PlayUrlRemote(String),
    // A remote-control search command: stores the query and submits it through
    // the library search box's own submit handler, so the fetch, view switch,
    // trimmed query, active-search flag, and failure report are the box's.
    SearchRemote(String),
    // A remote-control catalog-search command: the same submit through the
    // `Search catalog` button's handler instead of the library box's.
    CatalogSearchRemote(String),
    // The OPTIONS menu's Autoscroll song name row: stops or resumes the Now
    // Playing title's automatic scrolling. It flips only the marquee
    // autoscroll flag, changes no playback state, schedules no work, and
    // leaves the hand-scroll title drag and the LCD's mixer-flash and
    // fade-out tick duties alone.
    ToggleAutoscroll,
    // The player row's EQ button, the E key, Alt+G, the OPTIONS row, and the
    // remote `--equalizer` command: shows or hides the normal-mode equalizer
    // section. It flips only the panel-visibility flag — not the EQ's on/off
    // state, curve, or preset — and schedules no work.
    ToggleEqualizerPanel,
    // The OPTIONS menu's `Library: Shown/Hidden` row and the remote `--library`
    // command: shows or hides the normal-mode library section (its title band,
    // browse controls, search row, list, and footer). It flips only the
    // panel-visibility flag, changes no playback, equalizer, browse, search,
    // or selection state, and schedules no work.
    ToggleLibraryPanel,
    // The player row's PL button: opens the separate playlist editor window
    // when none is open, and closes the open one on a second press. It flips
    // `playlist_window_visible` so the button's sunken state follows the
    // window; the docked library section stays on `ToggleLibraryPanel`.
    TogglePlaylistWindow,
    // The options menu's Visualization window row: opens the separate
    // visualization window when none is open, and closes the open one on a
    // second press. It changes only the window's id.
    ToggleVisualizationWindow,
    ToggleEqualizer,
    // The equalizer panel's AUTO button: flips whether a track selection
    // applies a preset matched to its genre. It changes no curve, preset, or
    // on/off value and schedules no work.
    ToggleEqAuto,
    EqPreampChange(f32),
    EqBandChange(usize, f32),
    // A remote-only request to set the equalizer's preamp gain through the
    // same clamped setter and backend forward as the preamp slider's drag,
    // but without setting `mixer_drag` or starting an LCD readout flash.
    EqPreampRemote(f32),
    // A remote-only request to set one zero-based equalizer band's gain through
    // the same clamped setter and backend forward as that band slider's drag,
    // but without setting `mixer_drag` or starting an LCD readout flash.
    EqBandRemote(usize, f32),
    // From a press on an equalizer dB scale label; carries that label's gain.
    EqBandsSetAll(f32),
    EqPresetSelected(PresetChoice),
    // A remote-only request to apply a preset by name, through the preset
    // menu's own path: a built-in name applies that built-in and records it as
    // the applied curve, a saved custom name applies its curve and records the
    // applied custom, and an unmatched name changes nothing.
    ApplyNamedEqPreset(String),
    NextTrack,
    PreviousTrack,
    // The remote-control `next-album`/`prev-album` commands: step to the first
    // song of the next or previous contiguous artist-album run in the showing
    // list. No local control sends these; the CLI client does.
    NextAlbum,
    PreviousAlbum,
    // A click on the Next button: the last song while Control is held, otherwise one step forward.
    NextButton,
    // A click on the Previous button: the first song while Control is held, otherwise one step
    // back.
    PreviousButton,
    // A click on the Stop button: fade out and stop while Shift is held, otherwise stop at once.
    StopButton,
    // Whether Control and Shift are held; both false when the window loses focus.
    ModifiersHeld {
        control: bool,
        shift: bool,
    },
    // Ctrl+Z: play the first song of the showing list, whatever Shuffle and Repeat say.
    FirstTrack,
    // Ctrl+B: play the last song of the showing list, whatever Shuffle and Repeat say.
    LastTrack,
    // Keypad 1: play the song ten before the current one in the showing list, clamped to its first.
    JumpTracksBack,
    // Keypad 3: play the song ten after the current one in the showing list, clamped to its last.
    JumpTracksForward,
    // A browse row's single press: select that row (the view paints the
    // selection bar) without opening it. A second press on the row that is
    // already selected opens it, so a double-click reaches the existing
    // artist/album/track/playlist action on its second press. The epoch and
    // index travel like the selection messages below, so a press that
    // outlived its list cannot select or open the wrong row.
    SelectRow {
        epoch: u64,
        index: usize,
    },
    // The cursor moved over a song row while a song-row drag is active: move
    // the selection to the hovered row so the drag follows the cursor. The
    // epoch and index travel like `SelectRow`'s, so a hover rendered from an
    // older list clears the drag instead of selecting in the new one. The rows
    // publish this only while a drag is active, so an idle cursor publishes
    // nothing.
    RowDragHovered {
        epoch: u64,
        index: usize,
    },
    // The left button was released during a song-row drag: commit the drop,
    // moving the pressed row to the row the selection last hovered. A press
    // and release on one row reorders nothing.
    RowDragDrop,
    // The cursor left the window during a song-row drag: cancel it, returning
    // the selection to the pressed row without reordering.
    RowDragCancel,
    // A browse row's right press: select that row and open the context menu
    // over it. The epoch and index travel exactly like `SelectRow`'s, so a
    // press that outlived its list selects nothing and opens no menu. The
    // menu's rows come from the showing level, not from the press, so a
    // right press never fetches or plays anything by itself.
    BrowseRowContext {
        epoch: u64,
        index: usize,
    },
    // A row of the browse context menu: run `action` against the showing list
    // and close the menu. The handler closes the menu first, so every action
    // behaves exactly as the browse button row's own press of it.
    BrowseContextAction(BrowseContextAction),
    // Close the browse context menu without running an action: the menu's
    // `Close` row, its backdrop, and Escape.
    CloseBrowseContext,
    // The keyboard route to a browse row's context menu: Shift+F10 opens the
    // same menu a right press opens for the row the showing list already has
    // selected. It carries no epoch or index because it names no row — it acts
    // on the selection the showing list holds now — and it selects, fetches,
    // and plays nothing. With no selected row it is a no-op.
    OpenBrowseContext,
    // The selection messages carry a row's index into the list that rendered
    // it, plus that list's epoch. Building a row therefore never clones the
    // entry's `String` id (the view rebuilds on every message, so that clone
    // ran per row per refresh); `update` resolves the index back to an id only
    // when the row is actually pressed. The epoch guards the case where the
    // list is replaced between rendering and the press: a stale index would
    // otherwise resolve against the new list and select the wrong entry.
    TrackSelected {
        epoch: u64,
        index: usize,
    },
    ArtistSelected {
        epoch: u64,
        index: usize,
    },
    AlbumSelected {
        epoch: u64,
        index: usize,
    },
    // The album levels' direct play: load the selected album's songs into the
    // shared Songs list and start the first one. The context menu's `Play
    // album` row publishes this; it is the same fetch as `AlbumSelected`,
    // followed by row 0's play.
    PlayAlbumSelected,
    // The Artists level's direct play: load every song of the selected
    // artist's albums into the shared Songs list and start the first one. The
    // context menu's `Play artist` row publishes this; it is a different
    // fetch from the artist open, followed by row 0's play.
    PlayArtistSelected,
    // The group levels' direct play: load the selected genre's, year's, or
    // composer's already-grouped songs into the shared Songs list and start
    // the first one. The context menu's `Play genre`, `Play year`, and `Play
    // composer` rows publish this; it is the same in-memory transition as
    // opening the row, followed by row 0's play.
    PlayGroupSelected,
    // The group levels' append: open the `ADD TO LIST` panel for the selected
    // genre's, year's, or composer's already-loaded songs in their stored
    // order, without fetching, switching view, changing the selection, or
    // starting playback. The context menu's `Add genre to list`, `Add year to
    // list`, and `Add composer to list` rows publish this. A non-group view,
    // no selected row, a stale epoch, or a group with no songs is a no-op.
    AddGroupToListSelected,
    // The album levels' append: load the selected album's songs into the
    // shared Songs list and open the `ADD TO LIST` panel for every fetched id
    // in album order, instead of playing. The context menu's `Add album to
    // list` row publishes this; it runs the same fetch as `PlayAlbumSelected`.
    // A non-album view or no selected row schedules nothing.
    AddAlbumToListSelected,
    // The Artists level's append: load every song of the selected artist's
    // albums into the shared Songs list and open the `ADD TO LIST` panel for
    // every fetched id in album order, instead of playing. The context menu's
    // `Add artist to list` row publishes this; it runs the same fetch as
    // `PlayArtistSelected`. A non-Artists view or no selected row schedules
    // nothing.
    AddArtistToListSelected,
    // The album play's fetch landed: store the album's songs, then start the
    // first row. Applied only while the Songs view is showing and the songs
    // list still holds the request's generation, so a reply after Back or
    // another view is dropped without storing or playing anything.
    AlbumPlaybackLoaded(Vec<Song>),
    // The artist play's fetch landed: store every song of the artist's albums
    // in album order, then start the first row. Applied only while the Songs
    // view is showing and the songs list still holds the request's generation,
    // so a reply after Back or another view is dropped without storing or
    // playing anything.
    ArtistPlaybackLoaded(Vec<Song>),
    // A library playlist's play fetch landed: the playlist twin of
    // `AlbumPlaybackLoaded`, storing its songs and starting the first row under
    // the same Songs-view and request-generation guard, so a reply after Back
    // or another view is dropped without storing or playing anything.
    PlaylistPlaybackLoaded(Vec<Song>),
    // The album append's fetch landed: store the album's songs, then open the
    // `ADD TO LIST` panel carrying every fetched id in album order with an
    // empty, focused name box. Applied only while the Songs view is showing
    // and the songs list still holds the request's generation, so a reply
    // after Back or another view is dropped without storing or opening
    // anything. An empty album stores an empty list and opens no panel.
    AlbumSongsToAddLoaded(Vec<Song>),
    // The artist append's fetch landed: store every song of the artist's
    // albums in album order, then open the `ADD TO LIST` panel carrying every
    // fetched id in that order with an empty, focused name box. Applied only
    // while the Songs view is showing and the songs list still holds the
    // request's generation, so a reply after Back or another view is dropped
    // without storing or opening anything. An artist with no songs stores an
    // empty list and opens no panel.
    ArtistSongsToAddLoaded(Vec<Song>),
    // The remote add-album-to-list command's fetch landed: append every
    // fetched song id, in album order, to the named saved list only while that
    // list still exists and the player's stored session is still the one the
    // fetch was issued under. A rename, delete, sign-in, or sign-out between
    // the command and the reply appends nothing, and an empty reply (a failed
    // or timed-out fetch) appends nothing. The panel stays closed and the view,
    // selection, playback, and other saved lists are untouched.
    AlbumSongsToAddRemoteLoaded {
        name: String,
        session: Option<crate::music_kit_auth::MusicKitSession>,
        songs: Vec<Song>,
    },
    // The remote add-artist-to-list command's fetch landed: append every
    // fetched song id, in the artist fetch's album order, to the named saved
    // list only while that list still exists and the player's stored session
    // is still the one the fetch was issued under. A rename, delete, sign-in,
    // or sign-out between the command and the reply appends nothing, and an
    // empty reply (a failed or timed-out fetch) appends nothing. The panel
    // stays closed and the view, selection, playback, and other saved lists
    // are untouched.
    ArtistSongsToAddRemoteLoaded {
        name: String,
        session: Option<crate::music_kit_auth::MusicKitSession>,
        songs: Vec<Song>,
    },
    // The remote add-album-to-list or add-artist-to-list command's fetch
    // failed or timed out: the fetch's failure report, printed by the handler
    // so a network error is not indistinguishable from a selection with no
    // songs. Nothing is appended, and the view, selection, playback, and saved
    // lists are untouched.
    RemoteSongsToAddFailed {
        report: String,
    },
    PlaylistSelected {
        epoch: u64,
        index: usize,
    },
    // The Playlists level's direct play: load the selected library or saved
    // list's songs into the shared Songs list and start the first one. The
    // context menu's `Play list` row publishes this; it is the same fetch as
    // `PlaylistSelected`, followed by row 0's play, and a saved-list sentinel
    // row routes through that list's own resolution instead. A non-Playlists
    // view or no selected row schedules nothing.
    PlaySelectedPlaylist,
    // A genre row was opened: show that genre's songs under the Songs view.
    // The epoch and index name the row in the Genres list that rendered it,
    // so a press rendered before the list was replaced is ignored.
    GenreSelected {
        epoch: u64,
        index: usize,
    },
    // A year row was opened: show that year's songs under the Songs view.
    // The epoch and index name the row in the Years list that rendered it,
    // so a press rendered before the list was replaced is ignored.
    YearSelected {
        epoch: u64,
        index: usize,
    },
    // A composer row was opened: show that composer's songs under the Songs
    // view. The epoch and index name the row in the Composers list that
    // rendered it, so a press rendered before the list was replaced is ignored.
    ComposerSelected {
        epoch: u64,
        index: usize,
    },
    // The browse view's Open button: open the row selected in the showing
    // list through the same message a second press dispatches. With nothing
    // selected it is a no-op and schedules no task.
    OpenSelected,
    Back,
    // The browse view's Top button: snap the current list back to its first
    // row. The arm schedules an iced scroll operation on the browse list's
    // stable widget id and changes no state.
    ScrollBrowseToTop,
    // The End key's counterpart to the Top button: snap the current list to
    // its last row. The arm schedules an iced scroll operation on the browse
    // list's stable widget id and changes no state.
    ScrollBrowseToBottom,
    // The Page Up key: scroll the showing browse list back by one page.
    // Like the Top and End keys it schedules only a one-page `scroll_by` on
    // the browse list's stable widget id and changes no state.
    ScrollBrowsePageUp,
    // The Page Down key: scroll the showing browse list forward by one page.
    // Like the Top and End keys it schedules only a one-page `scroll_by` on
    // the browse list's stable widget id and changes no state.
    ScrollBrowsePageDown,
    // Ctrl+Shift+1: reorder the showing list alphabetically by its rows'
    // rendered text. The handler bumps that list's epoch so a press rendered
    // before the sort is rejected, and leaves every other list and the
    // playback state alone.
    SortBrowse,
    // The browse view's Sort button: open the transient Sort panel listing the
    // fields the showing level can sort by and an Ascending/Descending pair.
    // Opening it closes every other transient panel and is not a reorder; the
    // rows carry the sort itself. The flag is layout-only and not persisted.
    ToggleSortMenu,
    // A row of the Sort panel: reorder the showing list by `field` in `order`,
    // one-shot like [`Message::SortBrowse`], and close the panel. The handler
    // matches the level's own fields onto the key it builds, so a row the level
    // does not offer is a no-op, and bumps that list's epoch so a press
    // rendered before the sort is rejected.
    SortFieldSelected(SortField, SortOrder),
    // A remote `sort` or `sort-desc` command: reorder the showing list by
    // `field` in `order` exactly as the matching Sort panel row does, but
    // without reading or writing `sort_menu_open`, so a closed panel stays
    // closed and an open one stays open. One-shot like
    // [`Message::SortFieldSelected`]: the level's own field list gates it, that
    // list's epoch is bumped, its selection is cleared, and every other list,
    // the view, the search state, and playback are unchanged.
    SortFieldRemote(SortField, SortOrder),
    // Ctrl+R: reverse the showing list's order, one-shot like Sort. The
    // handler bumps that list's epoch and leaves every other list and the
    // playback state alone.
    ReverseBrowse,
    // Ctrl+Shift+Delete: clear the showing songs list, Winamp's playlist
    // editor's "Remove all" beside `RemoveSelectedBrowse`'s "Remove
    // selected". One-shot like Sort: the handler bumps that list's epoch so a
    // press rendered before the clear is rejected, and is a no-op on an
    // empty, loading, or failed list or on any view outside the shared songs
    // buffer (where Sort is a reorder and this would empty a list the view
    // did not compose). It leaves the other lists, the current view, the
    // search state, playback, the played history, and the saved playlists
    // alone, and changes no settings: nothing persists, a refetch or
    // reopening the list rebuilds the rows.
    RemoveAllBrowse,
    // The browse context menu's `Remove duplicates` row: keep the first copy
    // of each song in the showing songs list and drop every later copy,
    // one-shot like `RemoveAllBrowse`. The handler is a no-op outside the shared
    // songs buffer; when the rows came from a saved list (not a search result
    // over it) it also drops the repeated ids from that saved list so the
    // shortened list survives a reopen, while every other origin changes the
    // showing rows alone. It bumps that list's epoch, drops the selection, and
    // leaves the other lists, the current view, the search state, playback, the
    // played history, and every other setting alone; a list with no duplicate
    // id changes nothing.
    RemoveDuplicatesBrowse,
    // The browse context menu's `Crop` row: keep only the selected row of the
    // showing songs list and drop every other, one-shot like
    // `RemoveDuplicatesBrowse`. The handler is a no-op outside the shared songs
    // buffer, with no selection, on a one-row list, or on a loading or failed
    // list. It bumps that list's epoch once per dropped row so a press rendered
    // before the crop is rejected, but keeps the surviving row selected at
    // index 0, unlike the other removals. When the rows came from a saved list
    // (not a search result over it) it also shortens that saved list to the
    // kept song so a reopen keeps it, and resyncs its Apple Music copy; every
    // other origin changes the showing rows alone. It leaves the other lists,
    // the current view, the search state, playback, the played history, and
    // every other setting alone.
    CropBrowse,
    // Ctrl+Shift+R: shuffle the showing list's order, one-shot like Sort. The
    // handler bumps that list's epoch and leaves every other list and the
    // playback state alone.
    RandomizeBrowse,
    // Delete: remove the showing songs list's selected row, one-shot like
    // Sort. The handler bumps that list's epoch so a press rendered before
    // the removal is rejected, and is a no-op with no selection, on a loading
    // or failed list, or on any view outside the shared songs buffer (where
    // Sort is a reorder and this would cut a row the view did not compose).
    // It leaves the other lists, the current view, the search state, playback,
    // the played history, and the saved playlists alone, and changes no
    // settings: nothing persists, a refetch or reopening the list rebuilds
    // the rows.
    RemoveSelectedBrowse,
    // Alt+Up: move the showing list's selected row one place up, one-shot like
    // Sort. The handler bumps that list's epoch, keeps the row selected, and
    // leaves every other list and the playback state alone.
    MoveSelectedRowUp,
    // Alt+Down: like `MoveSelectedRowUp`, one place down.
    MoveSelectedRowDown,
    // Alt+Shift+Up: like `MoveSelectedRowUp`, all the way to the first row of
    // the showing list, one-shot like Sort. The handler bumps that list's
    // epoch, keeps the row selected at the edge, and leaves every other list
    // and the playback state alone; it is a no-op with nothing selected, the
    // row already there, or a loading or failed list, so a held-key repeat
    // after the first press is a no-op.
    MoveSelectedRowToTop,
    // Alt+Shift+Down: like `MoveSelectedRowToTop`, all the way to the last row.
    MoveSelectedRowToBottom,
    // Ctrl+Up: move the selection bar one row up over the showing list, the
    // playlist editor's selection key. It reorders nothing — unlike
    // `MoveSelectedRowUp` the rows stay put and the epoch is untouched — and
    // is a no-op with nothing selected, at the first row, or on a loading or
    // failed list (plan 2026-10-30: Ctrl+Up/Ctrl+Down selection keys).
    MoveBrowseSelectionUp,
    // Ctrl+Down: like `MoveBrowseSelectionUp`, one row down over the showing
    // list, with the same no-op rules (the last row included).
    MoveBrowseSelectionDown,
    // The remote `select-row` command: select the showing list's one-based
    // row, counting from 1 like the row numbers the lists draw. It selects and
    // reveals that row without opening, playing, fetching, or changing the
    // view; the row that is already selected stays selected and does not open,
    // unlike a second press, and a row past the list, an empty list, or a
    // loading or failed list is a no-op.
    SelectRowRemote(usize),
    // The browse view's Reload button: refetch the top-level artists list and
    // return to the Artists view, clearing an active search but not the search
    // box's typed text. It leaves playback and the other browse lists alone.
    ReloadLibrary,
    // The remote `clear-cache` command: empty the offline browse cache, the
    // same queued clear the sign-in flows and the Preferences `Sign out` row
    // run, without signing out. It drops the in-memory snapshot, queues the
    // empty-file publish behind the writes already queued, and gates cached
    // reads until it finishes; it touches no playback, selection, panel,
    // sign-in, saved-list, or note state, and the rows on screen stay until
    // the next fetch replaces them.
    ClearCache,
    // The Artists view's All Songs button: fetch the whole library flat and
    // show it under the All Songs view.
    ShowAllSongs,
    // The Artists view's All Albums button: fetch every library album flat and
    // show it under the All Albums view.
    ShowAllAlbums,
    ShowRecentlyAdded,
    // The Artists view's Recently Played button: fetch the recently played
    // songs and show them flat under the Recently Played view.
    ShowRecentlyPlayed,
    // The Artists view's Playlists button: fetch the library's playlists and
    // show them under the Playlists view.
    ShowPlaylists,
    // The Artists view's Genres button: group the library's songs by genre
    // and show them under the Genres view.
    ShowGenres,
    // The Artists view's Years button: group the library's songs by release
    // year and show them under the Years view.
    ShowYears,
    // The Artists view's Composers button: group the library's songs by
    // composer and show them under the Composers view.
    ShowComposers,
    // The library search box: `SearchChanged` carries each keystroke into
    // `search_query`; `SearchSubmitted` takes that stored text when Enter is
    // pressed and replaces the songs list with the search results. The submit
    // carries no payload so the per-view widget build does not clone the
    // query String just to have a message ready for a press. `FocusSearch`
    // moves keyboard focus to the box via its `BROWSE_SEARCH_ID` widget id,
    // changing no browse or playback state and submitting nothing.
    // `ClearSearch` is the Clear button beside the box: it empties the stored
    // query and, when a search is showing, leaves it exactly as Back does;
    // it schedules no fetch and touches no playback. `CatalogSearchSubmitted`
    // is the `Search catalog` button beside the Clear button: it takes that
    // same stored text and replaces the songs list with the *catalog* matches
    // (the storefront the user token names), rather than the library's.
    SearchChanged(String),
    SearchSubmitted,
    CatalogSearchSubmitted,
    FocusSearch,
    ClearSearch,
    // The browse panel's one Retry action: re-runs only the showing list's
    // fetch after that list failed, clearing its failure and showing its
    // loading placeholder. It changes no other list, the current view, the
    // selected row, the typed search query, playback, or a setting. Artists,
    // All Songs, All Albums, Recently Added, Recently Played, Playlists,
    // Genres, Years, and Composers re-fetch; an album's or song list's
    // failure recovers by Back and reopening instead.
    RetryBrowseList,
    LoadArtists,
    // The startup sign-in stored a session: refetch the artists list and any
    // flat list showing, replacing sample rows with the signed-in library.
    SessionReady,
    // The `Sign in again` button was pressed after an auth-kind browse
    // failure: re-runs the blocking `MusicKit` sign-in flow with the stored
    // session's developer token (a browser opens; the flow blocks on the
    // service's named sign-in thread). No-op while one sign-in is already
    // pending — see the handler.
    SignInAgain,
    // The re-authentication sign-in finished: `Ok` means the service stored
    // the fresh session, so the handler refetches the artists list and any
    // flat list showing (the same arms `SessionReady` runs); `Err` names why
    // the flow failed, which the service already reported. Either way the
    // pending flag clears so the button can be pressed again.
    SignInAgainFinished(Result<(), AppleMusicError>),
    // The Preferences panel's `Sign out` row was pressed: clear the stored
    // session and the saved token, then switch the browse to the sample
    // library. No-op while the panel is closed or a sign-in is pending —
    // see the handler.
    SignOut,
    // The remote `sign-out` command: the `Sign out` row's effect without the
    // panel — clear the stored session and the saved token, drop the recorded
    // remote playlist ids and the offline browse cache, latch the sign-out,
    // and switch the browse to the sample library. A no-op with no stored
    // session or a sign-in pending — see the handler.
    SignOutRemote,
    // Zips the restored last-played track's id into its title: what does the
    // id the boot `apply_to` restored name? The handler issues the service's
    // read-only `resolve_song`; the reply records the known-track entry.
    ResolveCurrentTrack,
    // The reply to `ResolveCurrentTrack`, carrying the id it was issued for so
    // the handler can check the state still points at that track before it
    // records anything; `song` is `None` when the id could not be resolved.
    CurrentTrackResolved {
        id: String,
        song: Option<Song>,
    },
    // Restores the launch's saved signed-out Recently Played list: the
    // handler resolves the ids the settings file restored through the
    // service's read-only `resolve_song` and records only the answerable
    // rows. Never issued with a stored session, which fetches the service's
    // own Recently Played instead.
    ResolveRecentlyPlayed,
    // The reply to `ResolveRecentlyPlayed`, carrying each seeded id's song
    // in the order the ids were saved (newest first) or `None` for an id
    // the launch could not answer. Applied only while no session is stored:
    // a sign-in racing the restore drops the restored rows, because the
    // signed-in view fetches the service's own list.
    RecentlyPlayedResolved {
        /// The session generation the restore was issued under. The reply is
        /// dropped when a session was stored or cleared since, so restored
        /// rows cannot cross a sign-in or sign-out that raced the resolve.
        session: u64,
        songs: Vec<Option<Song>>,
    },
    ArtistsLoaded(Vec<Artist>),
    AlbumsLoaded(Vec<Album>),
    SongsLoaded(Vec<Song>),
    AllSongsLoaded(Vec<Song>),
    AllAlbumsLoaded(Vec<Album>),
    RecentlyAddedLoaded(Vec<Album>),
    RecentlyPlayedLoaded(Vec<Song>),
    PlaylistsLoaded(Vec<Playlist>),
    // The library's songs grouped by genre.
    GenresLoaded(Vec<Genre>),
    // The library's songs grouped by release year.
    YearsLoaded(Vec<Year>),
    // The library's songs grouped by composer.
    ComposersLoaded(Vec<Composer>),
    // A browse fetch that returned an error. The payload is the formatted
    // report (see `loading::fetch_failure_report`): it names the failed fetch
    // and carries the backend's cause, so the browse panel can show why the
    // list is empty instead of misreading the failure as an empty library.
    ArtistsLoadFailed(String),
    AlbumsLoadFailed(String),
    SongsLoadFailed(String),
    AllSongsLoadFailed(String),
    AllAlbumsLoadFailed(String),
    RecentlyAddedLoadFailed(String),
    RecentlyPlayedLoadFailed(String),
    PlaylistsLoadFailed(String),
    GenresLoadFailed(String),
    YearsLoadFailed(String),
    ComposersLoadFailed(String),
    // A browse reply stamped with the request and session generations that
    // produced it. The mapper's `RequestGeneration::is_current` and
    // `AppleMusicService::session_is_current` checks run on iced's executor
    // thread; `update` stores the reply later on the UI thread, and a
    // navigation or a stored session can change in that window. The arm
    // re-checks both stamps before dispatching, so a reply a newer request or
    // a re-sign-in superseded is dropped instead of overwriting the newer
    // list (or its error) or writing the previous account's rows to the cache.
    // `loading::fetch_into` and the saved-list resolver construct this, and
    // only with the `*Loaded`/`*LoadFailed` message above.
    BrowseReply {
        issued: u64,
        session: u64,
        reply: Box<Message>,
    },
    // A browse reply that a newer request for the same list has superseded.
    // `fetch_into` emits this instead of the `*Loaded` message so the stale
    // reply never reaches `BrowseList::store`; the handler it routes to is a
    // no-op.
    Ignored,
    // An id replay's reply: what the requested id resolved to, plus the play
    // generation current when the replay was issued. The handler replays a
    // found song through the row-press machinery once it confirms that
    // generation is still current, the id is still the shared state's current
    // track, and nothing has come to play in between; it reports a missing
    // row, and stays quiet for a failed lookup that already logged its cause;
    // otherwise the reply is dropped.
    ReplayResolved {
        track_id: String,
        generation: u64,
        lookup: ReplayLookup,
    },
    // A play's completion reply: `generation` tells the arm whether a newer
    // selection has superseded it. Only the latest completion may prune the
    // title index; a superseded one must not drop a still-pending selection's
    // title. `committed` is whether the play itself succeeded: shared state's
    // flags cannot stand in, because a Pause or Stop processed after the
    // commit but before this message clears them.
    TrackPlayed {
        generation: u64,
        committed: bool,
    },
    // A Play/Pause/Stop transition finished (or failed; the failure was
    // logged). It carries no payload — the service already wrote shared
    // state — and exists so iced re-renders the Now Playing bar after the
    // asynchronous transition, exactly as `TrackPlayed` re-renders after a
    // play. The arm is a no-op.
    TransportSettled,
    // The app window's id, resolved once at boot by the main window's
    // `iced::window::open` task. The custom title bar's window actions — drag,
    // minimize, shade, and always-on-top — need it; until it lands (or if the
    // open fails) their window calls are no-ops. Close exits the daemon instead
    // of acting on the window, so it needs no id.
    WindowIdResolved(Option<iced::window::Id>),
    // The boot position query for the main window answered. `epoch` names the
    // position generation that asked for it, so a reply that lands after a
    // later main-window move is dropped; `None` leaves the remembered point
    // alone. The point lets the first secondary-window drag dock even on a
    // launch with no saved `window_position=` line.
    MainWindowPositionResolved {
        epoch: u64,
        point: Option<iced::Point>,
    },
    // The playlist editor window's `iced::window::open` task resolved. The
    // handler already stored the id when it requested the open, so this only
    // confirms it; a closed window or a different stored id (a close and
    // reopen happened first) leaves the state alone.
    WindowOpened(iced::window::Id),
    // The visualization window's `iced::window::open` task resolved. As with
    // `WindowOpened`, the handler already stored the id when it requested the
    // open, so this only confirms it; a closed window or a different stored id
    // leaves the state alone.
    VisualizationWindowOpened(iced::window::Id),
    // The window system closed a window. The playlist editor's arm clears its
    // id and `playlist_window_visible`, so the PL button stops looking pressed;
    // the visualization window's arm clears its id; the main window's close
    // request exits the daemon instead.
    WindowClosed(iced::window::Id),
    WindowDragged,
    // The playlist editor window's title bar: a press on its drag region moves
    // that window, and its `✕` button closes it. Both act only on the stored
    // playlist window id, so they schedule no work while none is open.
    PlaylistWindowDragged,
    ClosePlaylistWindow,
    // The playlist editor window's shade toggle: the title bar's `□` button,
    // its drag band's double-click, and the shade strip's `□` and
    // double-click all publish it. It flips `playlist_window_shaded` and, with
    // an open playlist id, resizes that window to the strip or back.
    TogglePlaylistWindowShade,
    // The remote-control `playlist-window-shade`/`playlist-window-unshade`
    // commands: roll the playlist editor window up or restore it, and do
    // nothing when it is already in that mode. The local control is the
    // idempotent-unsafe TogglePlaylistWindowShade above.
    SetPlaylistWindowShade(bool),
    // The playlist editor window's resize grip was pressed: begin the OS
    // resize in its bottom-right corner. `handlers::window::playlist_window_resize_dragged`
    // publishes nothing while no playlist window is open or while it is shaded.
    PlaylistWindowResizeDragged,
    // The visualization window's title band was pressed: begin the OS window
    // drag for that window. A no-op while no visualization window is open.
    VisualizationWindowDragged,
    // The visualization window's resize grip was pressed: begin the OS resize
    // in its bottom-right corner. `handlers::window::visualization_window_resize_dragged`
    // publishes nothing while no visualization window is open or while it is
    // fullscreen.
    VisualizationWindowResizeDragged,
    // The visualization window's `✕` button: close that window, leaving the
    // main window and its saved position alone.
    CloseVisualizationWindow,
    // A double click on the visualization window's field: flip fullscreen and
    // ask the window system to follow. Without an open window only the flag
    // flips, like the other window actions before an id resolves.
    ToggleVisualizationFullscreen,
    // The remote-control `visualization-fullscreen`/`visualization-windowed`
    // commands: set the open visualization window's mode idempotently. It is a
    // no-op with no open window (the flag stays clear) or when the window is
    // already in that mode, unlike the local toggle above.
    SetVisualizationFullscreen(bool),
    // Escape pressed while the visualization window is fullscreen: leave
    // fullscreen and restore the windowed mode.
    ExitVisualizationFullscreen,
    MinimizeWindow,
    // The title bar's `✕` button or the remote-control `quit` command: exit
    // the daemon through the same path (see `handlers::window::close_window`).
    CloseWindow,
    // The window manager asked to close a window. With `exit_on_close_request`
    // off, iced forwards the request instead of closing; the main window's
    // request exits the daemon.
    WindowCloseRequested(iced::window::Id),
    // Double-clicking the title bar's drag region rolls the window up into
    // shade mode, or restores it. The first shade measures the window so the
    // pre-shade inner size can be restored; later shades reuse it.
    ToggleWindowShade,
    // The remote-control `shade`/`unshade` commands: roll the window up or
    // restore it, and do nothing when it is already in that mode. The local
    // control is the idempotent-unsafe ToggleWindowShade above.
    SetWindowShade(bool),
    // The title bar's `M` button: flips the transient About panel. Opening it
    // while the window is shaded first restores the window, so the panel never
    // draws in shade mode. The flag is not persisted.
    ToggleAbout,
    // The LCD strip's `O` or the transport row's options (`≡`) button: flips the
    // transient options menu. Opening it closes every other transient panel,
    // and opening while shaded first restores the window. The flag is not
    // persisted.
    ToggleOptions,
    /// Move the options highlight toward the first row.
    OptionsSelectionUp,
    /// Move the options highlight toward the last row.
    OptionsSelectionDown,
    /// Invoke the highlighted options row.
    OptionsActivate,
    /// Move the Sort panel highlight toward the first row.
    SortMenuSelectionUp,
    /// Move the Sort panel highlight toward the last row.
    SortMenuSelectionDown,
    /// Invoke the highlighted Sort panel row.
    SortMenuSelectionActivate,
    // A press on the equalizer's preset field, or the Alt+P chord: flips the
    // transient equalizer preset menu, which lists the `preset_choices` rows
    // as a centered modal menu over the equalizer panel. Opening it closes
    // every other transient panel, and the rows carry the pick itself; the
    // flag is layout-only and not persisted.
    ToggleEqPresetMenu,
    /// Move the preset menu highlight toward the first row.
    EqPresetSelectionUp,
    /// Move the preset menu highlight toward the last row.
    EqPresetSelectionDown,
    /// Invoke the highlighted preset menu row.
    EqPresetSelectionActivate,
    /// Move the BOOKMARKS panel highlight toward the first row.
    BookmarksSelectionUp,
    /// Move the BOOKMARKS panel highlight toward the last row.
    BookmarksSelectionDown,
    /// Invoke the highlighted BOOKMARKS row.
    BookmarksSelectionActivate,
    /// Remove the highlighted BOOKMARKS row.
    BookmarksSelectionDelete,
    /// Move the BROWSE context menu highlight toward the first row.
    BrowseContextSelectionUp,
    /// Move the BROWSE context menu highlight toward the last row.
    BrowseContextSelectionDown,
    /// Invoke the highlighted BROWSE context menu row.
    BrowseContextSelectionActivate,
    // A row of the options menu: close the menu first, then apply the one
    // choice it names through that choice's existing toggle handler. The
    // choice itself is not a persisted setting.
    OptionsChoice(OptionsChoice),
    // Alt+3 or the LCD strip's `I`: flips the transient File info panel for the
    // showing song list's selected row, otherwise the current track.
    // Opening it needs one of those two and closes every other transient
    // panel; opening while shaded first restores the window. The flag is not
    // persisted.
    ToggleFileInfo,
    // The File info panel's `Artist:` navigation button: the panel draws the
    // line as a button only when the track's artist names a row of the cached
    // artists list, and the button carries that row's epoch and index.
    // `handlers::file_info::file_info_artist` re-checks the target, closes the
    // panel, and delegates to the artists list's row-press handler, so the
    // click jumps the library to that artist's albums exactly as pressing the
    // row does; a stale epoch or out-of-range index changes nothing.
    FileInfoArtist {
        epoch: u64,
        index: usize,
    },
    // The File info panel's `Album:` navigation button: the twin of
    // `FileInfoArtist` against the album list the current view resolves (the
    // per-artist Albums list on non-album views), and `handlers::file_info::file_info_album`
    // closes the panel and delegates to the album row-press handler, so the
    // click jumps to that album's songs exactly as pressing the row does; a
    // stale epoch or out-of-range index changes nothing.
    FileInfoAlbum {
        epoch: u64,
        index: usize,
    },
    // One settled cover-art fetch for `url`: `Ok` stores the image handle for
    // the File info panel to draw. A permanent `Err` is recorded as a miss so
    // the dead URL is not fetched again; a transient one only releases the
    // claim, so the next open retries it. A settled fetch for a panel the user
    // has closed still settles the cache; it changes no playback or panel
    // state.
    ArtworkLoaded {
        url: String,
        result: Result<iced::widget::image::Handle, crate::artwork::ArtworkFailure>,
    },
    // The File info panel's `Edit note` button: flips the transient Edit note
    // naming panel over the File info panel, prefilled with the named track's
    // saved note (an empty box when none is saved). Opening needs the File
    // info panel to have a track (it can only be opened from that panel); the
    // File info flag stays up, so closing the Edit note panel lands back on
    // the File info panel. The flag is not persisted.
    ToggleNoteEdit,
    // A keystroke in the Edit note box: stores the typed text.
    NoteEditChanged(String),
    // Enter or the `Save` button in the Edit note box: stores the typed note
    // for the track the box was opened for — not whatever the File info panel
    // names now — through `Message::SaveNote` and closes the Edit note panel,
    // landing back on the File info panel.
    NoteEditSubmitted,
    // The note write itself: stores `text` as song `id`'s note (an empty or
    // blank text deletes the song's line, mirroring Winamp's clearing the
    // comment) and lets the persist write the file's `note-<id>=` row. The
    // Edit note box's submit resolves `id` on the spot and dispatches this,
    // so the write stays a named message.
    SaveNote {
        id: String,
        text: String,
    },
    // The remote by-target note write: stores the trimmed text as the note of
    // the song `WinampPlayer::file_info_track_id` resolves — the showing song
    // list's selected row, otherwise the current track — exactly as the Edit
    // note box's submit would, without opening, closing, or editing either
    // note panel and without moving the selection or view or changing
    // playback. It replaces an existing note; no target is a no-op, and the
    // shared persist sweep writes the changed `note-<id>=` row.
    SetNoteRemote(String),
    // The remote by-target note delete: removes the resolved target's note
    // through the same write an empty Edit note submit uses, without opening,
    // closing, or editing either note panel and without moving the selection
    // or view or changing playback. No target, or a target with no note, is a
    // no-op; the shared persist sweep writes only a changed note map.
    ClearNoteRemote,
    // The remote title-format write: stores the trimmed text as the player's
    // track-name format, or clears it when the trimmed text is empty, exactly
    // as the Preferences title box's Enter does. A trimmed text carrying a
    // `\n` or `\r` changes nothing, matching the box's refusal to save a line
    // break. It never opens, closes, or edits the Preferences panel or its
    // box text and note; the shared persist sweep writes the changed
    // `title_format=` line.
    SetTitleFormatRemote(String),
    // The remote title-format clear: drops the saved format, restoring the
    // built-in `<number><artist> - <title>` naming exactly as an empty
    // Preferences title box does. It never opens, closes, or edits the panel;
    // the shared persist sweep drops the file's `title_format=` line.
    ClearTitleFormatRemote,
    // The remote skin-pack set: stores the canonical absolute path the command
    // process already read and decoded as `skin_path` and bumps
    // `preferences_skin_epoch`, so a Preferences skin check in flight cannot
    // later overwrite the remote pick. The palette is installed at the next
    // launch; the running window keeps the one it has. It never opens, closes,
    // or edits the Preferences panel or its skin box and note, and the next
    // open seeds the box from the saved path.
    SetSkinRemote(String),
    // The remote skin-pack clear: drops the saved path and bumps the same
    // epoch, so a check in flight cannot restore a path after the clear. The
    // next launch installs the base palette. It never opens, closes, or edits
    // the Preferences panel or its skin box and note.
    ClearSkinRemote,
    // The remote output-device pick: forwards the trimmed name to the audio
    // backend and, once the reply lands, saves it as `audio_device` exactly as
    // a press on the Preferences device row does, but without the
    // `preferences_open` gate. A blank name selects the host default, and the
    // current device is a no-op. It never opens, closes, or edits the
    // Preferences panel or its device row and note; the shared persist sweep
    // writes or drops the file's `audio_device=` line.
    SetOutputDeviceRemote(String),
    // Ctrl+J: flips the transient Jump to time panel. Opening it needs a
    // loaded preview with a known length, closes every other transient panel,
    // and while shaded first restores the window. The flag is not persisted.
    ToggleJumpTime,
    // A keystroke in the Jump to time box: stores the typed text.
    JumpTimeChanged(String),
    // Enter or the `Jump` button: seeks to the typed time and closes the panel.
    JumpTimeSubmitted,
    // The preset menu's `Save preset…` row: flips the transient Save
    // preset panel. Opening it closes every other transient panel, and while
    // shaded first restores the window, exactly like the other panel toggles.
    // The flag is not persisted.
    ToggleSavePreset,
    // A remote-control save-preset-as command: saves the equalizer's live
    // preamp and band gains under the given name without the Save preset
    // panel, exactly as that panel's `Save` does after its name box is
    // filled — an existing saved custom matching the name ignoring ASCII
    // case has only its curve replaced in place, keeping its stored name and
    // position, while a new name appends a saved custom. It never opens or
    // edits the panel, applies the saved curve, or changes the live curve,
    // ON/AUTO, the applied custom, `eq_preset`, the preset field, playback, or
    // any other saved preset; a built-in or unusable name is a no-op, and the
    // shared persist sweep stores the changed saved list.
    SavePresetAsRemote(String),
    // A keystroke in the Save preset box: stores the typed name and clears
    // the panel's inline note.
    SavePresetNameChanged(String),
    // Enter or the `Save` button: saves the applied curve under the typed
    // name (reprompting inline on an empty name, a built-in's name, or a
    // colon) and closes the panel.
    SavePresetSubmitted,
    // The panel's `Delete` button: removes the saved custom preset matching
    // the typed name (reprompting inline on an empty name, a built-in's name,
    // a colon, or a name no saved custom carries) and closes the panel. Like
    // the save row, it acts only while the Save preset panel is open and the
    // flag is not persisted.
    DeletePresetSubmitted,
    // A remote-control delete-preset command: removes the saved custom
    // preset whose stored name matches the given name ignoring ASCII case,
    // exactly as the Save preset panel's `Delete` button does after it finds
    // the custom — in stored order, clearing the applied custom when it named
    // the removed entry. It matches no saved custom by empty, built-in, or
    // unknown name and never opens, closes, or edits the panel, its typed
    // name, its note, or its rename target; the shared persist sweep stores
    // the shortened list.
    DeleteNamedPreset(String),
    // The `RENAME PRESET` panel's Enter or `Save` button: renames the saved
    // custom the panel was opened for, keeping its stored position and curve
    // (reprompting inline on a blank name, a built-in's name, a colon, a line
    // break, or another saved custom's name) and closes the panel. It acts
    // only while that panel and its rename target are set; the mode and the
    // panel are not persisted.
    RenamePresetSubmitted,
    // A remote-control rename-preset command: renames the saved custom the
    // equalizer last applied to the given name, in place, keeping its stored
    // position, preamp, and bands, exactly as the `RENAME PRESET` panel's
    // `Save` does but without opening, closing, or editing any panel. A blank,
    // colon-bearing, line-break, built-in, taken, or stale-target name changes
    // nothing; the shared persist sweep stores the renamed list.
    RenameAppliedPreset(String),
    // The browse button row's `Save list` button: flips the naming panel for
    // the showing song list when the shared `Songs`, flat All Songs, or flat
    // Recently Played list is showing, loaded, and non-empty (the toggle is a
    // no-op otherwise, like Sort's no-ops). Opening it closes every other
    // transient panel, and while shaded first restores the window, exactly
    // like the other panel toggles. The flag is not persisted.
    ToggleSaveList,
    // A keystroke in the Save list box: stores the typed name and clears
    // the panel's inline note.
    SaveListNameChanged(String),
    // Enter or the panel's `Save` button: saves the showing song list's ids
    // — the shared `Songs`, flat All Songs, or flat Recently Played list —
    // under the typed name (reprompting inline on an empty name or a colon)
    // and, when signed out, closes the panel. Signed in, the panel stays
    // open while the list is also offered to the user's Apple Music
    // library. Saving the same name (any case) again replaces that list's
    // ids in place.
    SaveListSubmitted,
    // The OPTIONS menu's `Export list...` row: flips the naming panel that
    // writes the showing song list's ids to a text file when the shared
    // `Songs`, flat All Songs, or flat Recently Played list is showing,
    // loaded, and non-empty (the toggle is a no-op otherwise, like the Save
    // list toggle's). Opening it closes every other transient panel, and
    // while shaded first restores the window, exactly like the other panel
    // toggles. The flag is not persisted.
    ToggleExportList,
    // A keystroke in the Export list box: stores the typed file path and
    // clears the panel's inline note.
    ExportListChanged(String),
    // Enter or the panel's `Save` button: writes the showing song list's
    // ids — in showing order, one per line with a trailing newline — to the
    // typed path (relative paths resolve against the process's current
    // directory; an existing file is overwritten) and closes the panel. An
    // empty or whitespace-only path keeps the panel open with the
    // `Type a path` note and writes nothing; a write failure keeps the panel
    // open with the `Export failed` note and logs the `io::Error` on stderr.
    ExportListSubmitted,
    // The OPTIONS menu's `Import list...` row: flips the naming panel that
    // reads a list file of song ids and stores the list under the file's
    // stem. Import reads no showing list, so the row opens on every browse
    // level (the toggle is never a no-op for lack of a list). Opening it
    // closes every other transient panel, and while shaded first restores the
    // window, exactly like the other panel toggles. The flag is not persisted.
    ToggleImportList,
    // A keystroke in the Import list box: stores the typed file path and
    // clears the panel's inline note.
    ImportListChanged(String),
    // Enter or the panel's `Save` button: reads the list file at the typed
    // path — trimmed non-blank non-`#` lines are song ids in file order —
    // validates the stem and every id, and stores the list under the file's
    // stem in place of a case-insensitively matching saved list or appended
    // at the end. Every refusal (`Type a path`, `Import failed`, `The file
    // holds no song ids`, `One of the song ids is not plain text`, or a
    // `naming::checked_name` note for the stem) keeps the panel open and
    // saves nothing; an unreadable file additionally logs the verbatim
    // `io::Error` on stderr. Import is local-only: it issues no Apple Music
    // request and touches no Save list panel state.
    ImportListSubmitted,
    // A remote-control `save-list-as` command: saves the showing song list's
    // ids, in showing order, under the given name exactly as the Save list
    // panel's `Save` button does — replacing a matching saved list in place
    // or appending a new one, and offering it to Apple Music when signed in.
    // It never opens or closes the Save list panel and leaves its typed name
    // and rename target alone; a signed-in sync may set the panel's note line
    // and sync epoch. A blank, colon-bearing, or line-break name, and any
    // view but the shared Songs, flat All Songs, or flat Recently Played
    // list, or an empty, loading, or failed one, is a no-op.
    SaveListAsRemote(String),
    // The remote-control `export-list` command: writes the showing song
    // list's ids — in showing order, one per line with a trailing newline —
    // to the given path exactly as the Export list panel's `Save` button
    // does, byte for byte, but without opening or changing that panel: a
    // relative path resolves against the player's current directory and an
    // existing file is overwritten. A view whose showing list is not
    // exportable — any other view, or an empty, loading, or failed one —
    // writes nothing, changes no state, and prints one player-stderr line
    // naming the showing list as not exportable; a write failure prints
    // the existing `export_failure_report` line. Selection, view, and
    // playback are unchanged either way.
    ExportListRemote(String),
    // The remote-control `import-list` command: reads the list file at the
    // given path — trimmed non-blank non-`#` lines are song ids in file
    // order — and stores them as a saved list named after the file's stem
    // exactly as the Import list panel's `Save` button does, but without
    // opening or changing that panel: an existing list whose name matches
    // ignoring ASCII case is replaced in place keeping its stored name and
    // position, otherwise the list pushes onto the end, and the shared
    // persist sweep writes the changed `user_playlist=` lines. Every
    // refusal prints exactly one player-stderr line and stores nothing:
    // an unreadable file (the existing `import_failure_report` line), a
    // file holding no song ids, an id that is empty after trimming,
    // differs from its trimmed form, contains `,`, or contains a control
    // character, and a stem `naming::checked_name` refuses (its refusal
    // note is the line). Import is local-only: it issues no Apple Music
    // request and touches no Save list panel state, even signed in, leaving
    // any existing remote copy alone.
    ImportListRemote(String),
    // Enter or the rename panel's `Save` button: renames the saved song list
    // the panel was opened on to the trimmed typed name, keeping its song ids
    // and stored position and updating its showing Playlists row. Refuses an
    // empty, colon-bearing, line-break-bearing, or already-taken name inline.
    // Sends nothing to Apple Music.
    RenameListSubmitted,
    // The browse context menu's `Add to list` row: opens the `ADD TO LIST`
    // naming panel for the selected song row on `Songs`, `All Songs`, or
    // `Recently Played`. It captures that row's song id as the append target
    // (never the playing track) and closes every other transient panel; it is
    // a no-op off those three views or with no selected row. The panel and its
    // target are layout-only and not persisted.
    AddToListSelected,
    // The browse context menu's `Add all to list` row: opens the `ADD TO LIST`
    // naming panel carrying every song id the showing song level draws, in
    // showing order, so one named list receives the whole album or list. It
    // needs no selected row, and is a no-op off `Songs`, `All Songs`, and
    // `Recently Played` or while that list is loading, failed, or empty. The
    // panel and its captured ids are layout-only and not persisted.
    AddAllToListSelected,
    // The browse context menu's `Add list to list` row: opens the `ADD TO LIST`
    // naming panel for the selected saved list's stored song ids, in stored
    // order, without opening the list, switching view, changing the selection
    // or rows, or starting playback. It is a no-op off `Playlists`, on a
    // library playlist row, with no selected row, or for a saved list storing
    // no ids. The panel and its captured ids are layout-only and not persisted.
    AddListToListSelected,
    // The browse context menu's `Play next` row: queue the selected song row
    // on `Songs`, `All Songs`, or `Recently Played` to play on the next
    // forward step, or clear the queue when that same row is already queued.
    // It captures the row's view, list epoch, index, and song id so a later
    // step plays it only while the row still exists unchanged, and is a no-op
    // off those three views or with no selected row. Choosing it changes no
    // selection, view, playback, or setting; the queue is layout-only and
    // not persisted.
    PlayNextSelected,
    // A keystroke in the `ADD TO LIST` box: stores the typed name and clears
    // the panel's inline note.
    AddToListNameChanged(String),
    // Enter or the `ADD TO LIST` panel's `Save` button: appends the captured
    // song id to the saved list matching the trimmed typed name, keeping that
    // list's name, stored position, earlier ids, and every other list intact.
    // Refuses a blank, colon-bearing, line-break-bearing, or unknown name
    // inline, and is a no-op with the panel closed or no captured song id.
    // The append is local and, when the player is signed in and the list is
    // mirrored, also schedules the Apple Music append; it schedules no browse
    // fetch, and the shared persist sweep stores the changed saved list.
    AddToListSubmitted,
    // A keyboard move in the `ADD TO LIST` panel's open state: step the
    // pick-list highlight toward the first stored list — from no highlight it
    // highlights the last — and fill the box with the highlighted list's full
    // stored name, clearing the note, exactly as clicking the row does. It
    // appends nothing. A closed panel or an empty saved-list set ignores it.
    AddToListSelectionUp,
    // The keyboard move that steps the `ADD TO LIST` panel's pick-list
    // highlight toward the last stored list and fills the box with the
    // highlighted list's full stored name, as [`Message::AddToListSelectionUp`]
    // does toward the first. It appends nothing, and a closed panel or an
    // empty saved-list set ignores it.
    AddToListSelectionDown,
    // A remote-control add-to-list command: appends the showing song level's
    // selected row id to the saved list whose stored name matches the given
    // name ignoring ASCII case, exactly as the `ADD TO LIST` panel's `Save`
    // does after it finds the list — the local append plus the mirrored Apple
    // Music append when signed in. It matches no saved list by empty or
    // unknown name, and is a no-op off `Songs`, `All Songs`, and `Recently
    // Played` or with no selected row. The `ADD TO LIST` panel stays closed,
    // and the view, selection, and settings are untouched; the shared persist
    // sweep stores the changed saved list.
    AddSelectedToList(String),
    // A remote-control add-all-to-list command: appends every song id the
    // showing song level draws, in showing order, to the saved list whose
    // stored name matches the given name ignoring ASCII case, through the same
    // bulk append core the `ADD TO LIST` panel's `Save` uses after it finds the
    // list — the local append plus one mirrored Apple Music append when signed
    // in. It matches no saved list by empty or unknown name, and is a no-op off
    // `Songs`, `All Songs`, and `Recently Played` or while that list is loading,
    // failed, or empty. The `ADD TO LIST` panel stays closed, and the view,
    // selection, and settings are untouched; the shared persist sweep stores
    // the changed saved list.
    AddAllToListRemote(String),
    // A remote-control add-list-to-list command: appends the selected saved
    // list's stored song ids, in stored order, to the saved list whose stored
    // name matches the given name ignoring ASCII case, through the same bulk
    // append core the `ADD TO LIST` panel's `Save` uses after it finds the
    // list — the local append plus one mirrored Apple Music append when signed
    // in. It never opens the panel and makes no fetch; it is a no-op off
    // `Playlists`, on a library playlist row, with no selected row, for a
    // source list storing no ids, or with an unknown name. The view,
    // selection, showing rows, and playback are untouched; the shared persist
    // sweep stores the changed saved list.
    AddListToListRemote(String),
    // A remote-control add-current-to-list command: appends the current track
    // (`AppState::current_track`, playing, paused, or restored stopped) to the
    // saved list whose stored name matches the given name ignoring ASCII case,
    // exactly as the OPTIONS menu's `Add to list` row would after the `ADD TO
    // LIST` panel's `Save` finds that list — the local append plus the mirrored
    // Apple Music append when signed in. It never opens the panel, works
    // whatever view is showing, and is a no-op with no current track, a
    // synthetic `url:` current track, or an unknown name. The view, selection,
    // showing rows, playback, and settings are untouched; the shared persist
    // sweep stores the changed saved list.
    AddCurrentToListRemote(String),
    // A remote-control add-album-to-list command: fetches the selected album
    // row on `Albums`, `All Albums`, or `Recently Added`, then appends every
    // fetched song id, in album order, to the saved list whose stored name
    // matches the given name ignoring ASCII case through the same bulk append
    // core the `ADD TO LIST` panel's `Save` uses — the local append plus one
    // mirrored Apple Music append when signed in. It never opens the panel,
    // switches view, or replaces the showing rows, and is a no-op off the album
    // levels, with no selected row, or with an unknown name. The append lands
    // only while the named list and the stored session are unchanged; the
    // shared persist sweep stores the changed saved list.
    AddAlbumToListRemote(String),
    // A remote-control add-artist-to-list command: fetches the selected artist
    // row on `Artists`, then appends every fetched song id, in the artist
    // fetch's album order, to the saved list whose stored name matches the
    // given name ignoring ASCII case through the same bulk append core the
    // `ADD TO LIST` panel's `Save` uses — the local append plus one mirrored
    // Apple Music append when signed in. It never opens the panel, switches
    // view, or replaces the showing rows, and is a no-op off `Artists`, with
    // no selected row, or with an unknown name. The append lands only while
    // the named list and the stored session are unchanged; the shared persist
    // sweep stores the changed saved list.
    AddArtistToListRemote(String),
    // A remote-control add-group-to-list command: appends the selected genre,
    // year, or composer group's already-loaded song ids, in stored order, to
    // the saved list whose stored name matches the given name ignoring ASCII
    // case through the same bulk append core the `ADD TO LIST` panel's `Save`
    // uses — the local append plus one mirrored Apple Music append when signed
    // in. It never opens the panel, switches view, changes the selection, or
    // starts playback, schedules no fetch, and is a no-op off `Genres`,
    // `Years`, and `Composers`, with no selected row, for a group with no
    // songs, or with an unknown name. The shared persist sweep stores the
    // changed saved list.
    AddGroupToListRemote(String),
    // The `ADD TO LIST` panel's `Close` button and its backdrop: closes the
    // panel and clears its captured song, typed name, and note, so the next
    // open starts empty. The flag is not persisted.
    CloseAddToList,
    // The Save list panel's Apple Music sync settled: the create request for
    // `name` answered (or failed) after the local save already committed, so
    // this only updates the panel's note line — the saved list stays local
    // either way. `epoch` is the panel sync session the submit captured, so a
    // reply from a closed-and-reopened panel or an older save changes no note.
    // `result` is the write's outcome; `Ok` carries the created playlist's
    // Apple Music id.
    SaveListSynced {
        epoch: u64,
        name: String,
        result: Result<String, crate::apple_music::AppleMusicError>,
    },
    // The cleanup half of a replacement save: the old Apple Music playlist
    // named by `old_id` was removed after the new copy was created. The new
    // copy and its recorded id stay either way; a failure is logged on stderr
    // naming `name` and `old_id`, and the panel's note is untouched. Schedules
    // nothing.
    SaveListOldCopyRemoved {
        name: String,
        old_id: String,
        result: Result<(), crate::apple_music::AppleMusicError>,
    },
    // The settled background append of `song_id` to the saved list `name`'s
    // mirrored Apple Music playlist. The list already holds the song locally
    // before this is scheduled, so success changes no state, and a failure is
    // logged and leaves both copies as they were. Carries no epoch: no state is
    // applied and nothing is rolled back.
    SavedListAppendSynced {
        name: String,
        song_id: String,
        result: Result<(), crate::apple_music::AppleMusicError>,
    },
    // The settled background bulk append of `appended` songs to the saved list
    // `name`'s mirrored Apple Music playlist. The list already holds the songs
    // locally before this is scheduled, so success changes no state, and a
    // failure is logged and resyncs the list's copy. Carries no epoch: no state
    // is applied and nothing is rolled back.
    SavedListBulkAppendSynced {
        name: String,
        appended: usize,
        result: Result<(), crate::apple_music::AppleMusicError>,
    },
    // The settled background replacement of the saved list `name`'s Apple
    // Music copy after a removal shortened it or a move reordered it. The
    // local change already committed, and `ids` are the stored ids the create
    // carried. The handler records the reply's new id only while that list
    // still holds exactly `ids` and `saved_playlist_remotes` still maps the
    // name to `old_id`; a superseded reply stores nothing and removes the copy
    // it created. Carries no epoch: the list's own contents and recorded id
    // are the state the reply is checked against.
    SavedListCopyResynced {
        name: String,
        ids: Vec<String>,
        old_id: String,
        result: Result<String, crate::apple_music::AppleMusicError>,
    },
    // The settled background rename of the saved list `name`'s Apple Music
    // copy, which named the remote playlist `playlist_id`. The local rename
    // already happened, the remote id already moved to the new name, and the
    // panel already closed, so success changes no local state; a failure is
    // logged and leaves the old remote name while the local rename stands. A
    // success whose name is no longer the list's current name schedules one
    // reconciliation rename to that current name, so two renames finishing
    // out of order still leave the remote copy under the newest local name.
    // Carries no epoch: no local state is applied and nothing is rolled back.
    SavedListRenamed {
        name: String,
        playlist_id: String,
        result: Result<(), crate::apple_music::AppleMusicError>,
    },
    // The panel's `Delete` button: removes the saved song list matching the
    // typed name (reprompting inline on an empty name or a colon, and showing
    // `No such playlist` for a name no saved list carries) and closes the
    // panel. Like the save row, it acts only while the Save list panel is
    // open and the flag is not persisted.
    DeleteListSubmitted,
    // The Playlists context menu's `Delete list` row: removes the saved song
    // list the selected sentinel row names, and that row. A no-op unless the
    // Playlists view is showing, the selected row is a saved list's sentinel,
    // and a saved list carries the row's name; a library playlist row is
    // never removed. It schedules no work — the shared persist sweep stores
    // the shortened saved lists — and the flag is not persisted.
    DeleteSelectedSavedList,
    // The Playlists context menu's `Rename list` row: opens the naming panel
    // prefilled with the stored name of the saved list the selected sentinel
    // row names. A no-op unless the Playlists view is showing, the selected
    // row is a saved list's sentinel, and a saved list carries the row's name;
    // a library playlist row is never renamed. The target is kept only while
    // the panel is open.
    RenameSelectedSavedList,
    // A remote-control rename-list command: renames the saved list the
    // selected Playlists sentinel row names to the carrying name, directly and
    // without opening or prefilling the naming panel. The name is trimmed and
    // may change only the list's casing; a taken name, a colon-bearing name,
    // and a stale sentinel change nothing. A no-op without a selected sentinel
    // on the Playlists view, and it leaves the panel's state untouched.
    RenameSelectedSavedListTo(String),
    // The Playlists context menu's `Move list up` row: swaps the selected saved
    // list with the one before it in stored order, rebuilds the sentinel rows,
    // and keeps the moved row selected. A no-op unless the Playlists view shows
    // a selected saved-list sentinel row, the rows are in stored order, and an
    // earlier saved list exists. It schedules no work — the shared persist
    // sweep stores the new list order — and the flag is not persisted.
    MoveSelectedSavedListUp,
    // The Playlists context menu's `Move list down` row: swaps the selected
    // saved list with the one after it in stored order, rebuilds the sentinel
    // rows, and keeps the moved row selected. A no-op unless the Playlists view
    // shows a selected saved-list sentinel row, the rows are in stored order,
    // and a later saved list exists. It schedules no work — the shared persist
    // sweep stores the new list order — and the flag is not persisted.
    MoveSelectedSavedListDown,
    // The Playlists context menu's `Move list to top` row and the remote
    // `move-list-to-top` command: moves the selected saved list to the first
    // stored position, shifting every list it passes one place toward the end,
    // rebuilds the sentinel rows, and keeps the moved row selected. A no-op
    // unless the Playlists view shows a selected saved-list sentinel row, the
    // rows are in stored order, and the list is not already first. It schedules
    // no work — the shared persist sweep stores the new list order — and the
    // flag is not persisted.
    MoveSelectedSavedListToTop,
    // The Playlists context menu's `Move list to bottom` row and the remote
    // `move-list-to-bottom` command: moves the selected saved list to the last
    // stored position, shifting every list it passes one place toward the
    // start, rebuilds the sentinel rows, and keeps the moved row selected. A
    // no-op unless the Playlists view shows a selected saved-list sentinel row,
    // the rows are in stored order, and the list is not already last. It
    // schedules no work — the shared persist sweep stores the new list order —
    // and the flag is not persisted.
    MoveSelectedSavedListToBottom,
    // One resolved saved song list: the ids were resolved to songs through
    // `resolve_song` (ids the library no longer answers are already dropped)
    // and the songs are to be shown in the shared songs list under
    // `SongsOrigin::UserPlaylist`, exactly as a genre's songs store. Wrapped
    // in `BrowseReply` like every fetch reply, so a newer songs request
    // supersedes it.
    UserPlaylistLoaded(Vec<Song>),
    // One played saved song list: the ids were resolved to songs through
    // `resolve_song` (ids the library no longer answers are already dropped)
    // and the songs are to be shown in the shared songs list under
    // `SongsOrigin::UserPlaylist`, then the first row is started. Wrapped in
    // `BrowseReply` like every fetch reply, so a newer songs request or a view
    // change supersedes it.
    UserPlaylistPlaybackLoaded(Vec<Song>),
    // A remote-control open-list command: opens the saved song list whose
    // stored name matches the given name ignoring ASCII case, exactly as
    // choosing its Playlists row does. The stored casing becomes the songs
    // origin, so Back returns to Playlists. An unknown name changes nothing
    // and schedules no work.
    OpenSavedList(String),
    // A remote-control play-list command: plays the saved song list whose
    // stored name matches the given name ignoring ASCII case, exactly as
    // choosing its Playlists row's `Play list` does — through the row's
    // clear-then-issue fetch, saved order, stored-name origin, pending
    // resolution, timeout, and Back destination, starting row 0 when the list
    // resolves non-empty. An unknown name changes nothing and schedules no
    // work.
    PlaySavedList(String),
    // The OPTIONS menu's `Play URL...` row: flips the transient Play URL
    // panel. Opening it closes every other transient panel, and while shaded
    // first restores the window, exactly like the other panel toggles. The
    // flag is not persisted.
    TogglePlayUrl,
    // A keystroke in the Play URL box: stores the typed URL and clears the
    // panel's inline note.
    PlayUrlChanged(String),
    // Enter or the panel's `Save` button: with a blank box the panel stays
    // open with an inline `Type a URL` note; otherwise the trimmed URL is
    // played through `AppleMusicService::play_url` as a task.
    PlayUrlSubmitted,
    // The Play URL panel's `Bookmark` button: saves the trimmed box URL to the
    // settings file as a stream bookmark, whether or not it was played. The
    // panel stays open with `Type a URL`, the play seam's refusal wording, or
    // `Already bookmarked` when the box holds nothing, a URL the seam refuses,
    // or one already saved; otherwise the URL is appended and the panel shows
    // `Bookmarked`.
    BookmarkUrl,
    // A remote `bookmark <url>` command: saves the trimmed URL to the saved
    // stream bookmarks through the Play URL panel's own save core, so it gets
    // the same play-seam validation and duplicate rule. It leaves every
    // panel's state alone, plays nothing, and schedules no work; a blank,
    // refused, or already-saved URL changes nothing.
    BookmarkStreamUrl(String),
    // The OPTIONS menu's `Bookmarks...` row: flips the transient BOOKMARKS
    // panel listing the saved stream URLs, each playable through the Play URL
    // route or removable with its row's Delete. The flag is layout-only and
    // never persisted.
    ToggleBookmarks,
    // A row's `Delete` button in the BOOKMARKS panel: removes the exact URL
    // from the saved stream list, leaving the panel open and the other rows in
    // order. No-op while the panel is closed.
    DeleteBookmark(String),
    // The BOOKMARKS panel's `Clear all` button: empties the saved stream list
    // in one press while the panel stays open on `No bookmarks`. No-op while
    // the panel is closed; playback and every other panel stay untouched.
    ClearBookmarks,
    // A remote-control clear-bookmarks command: empties the saved stream list
    // through the panel button's clear step without opening, reading, or
    // writing the BOOKMARKS panel, so it works while the panel is closed and
    // leaves an open panel open on `No bookmarks`. Playback, the Play URL
    // panel and its box, the last-played URL, and every other setting stay
    // untouched; an already-empty list changes nothing.
    ClearBookmarksRemote,
    // A remote-control reset-keys command: drops every saved keymap override
    // through the key row `Reset all`'s clear step without opening, reading, or
    // writing the Preferences panel, so it works while the panel is closed and
    // leaves an open panel and its row's box text and note untouched. Playback,
    // the saved lists, notes, bookmarks, and every other setting stay
    // untouched; a map with no overrides changes nothing.
    ResetKeysRemote,
    // A remote-control set-key command: binds one action through the key
    // row `Set`'s validator without opening, reading, or writing the
    // Preferences panel, so it works while the panel is closed and leaves an
    // open panel and its row's box text and note untouched. The value is the
    // `action=keysym` pair the settings file stores, split on its first `=`
    // with both sides trimmed; an accepted binding applies to the running
    // window at once and reaches the settings snapshot at the next save, and
    // a refused value leaves the map untouched and reports one stderr line.
    SetKeyRemote(String),
    // A remote-control delete-bookmark command: removes the trimmed URL from
    // the saved stream list without opening or reading the BOOKMARKS panel, so
    // it works while the panel is closed and leaves an open panel open. The
    // other saved URLs keep their order, an unknown or blank URL changes
    // nothing, and the shared save point persists the shortened list.
    DeleteBookmarkRemote(String),
    // One settled `play_url` call: on `Ok` a current play closes the panel and
    // clears the box, and the URL the call played becomes the last-played URL;
    // on `Err` the panel stays open with the error's text as its inline note,
    // exactly as the browse panel shows a failed fetch's report. The error is
    // carried as its `Display` text because only the wording is shown or
    // logged. `submission` is the `WinampPlayer::play_url_epoch` the submit
    // captured: a result whose id no longer matches is stale and changes no
    // panel state or last-played URL. `generation` is the `plays_generation`
    // value the task was issued with: `play_url` returns `Ok(())` without
    // playing when a newer play has superseded it, so an `Ok` whose generation
    // no longer matches changes nothing either. `url` is the trimmed URL that
    // task played, so a settle records what ran rather than what a later
    // keystroke typed.
    PlayUrlSettled {
        submission: u64,
        generation: u64,
        url: String,
        result: Result<(), String>,
    },
    // The OPTIONS menu's `Preferences...` row: flips the transient Preferences
    // panel. Opening it closes every other transient panel, seeds the fade
    // length box from the saved value, and while shaded first restores the
    // window, exactly like the other panel toggles. The flag is not persisted.
    TogglePreferences,
    // A press on the Preferences panel's `Refresh` button: asks the audio
    // backend for the host's output-device names again and redraws the device
    // row in place, without closing the panel or changing the saved pick. A
    // success clears an enumeration-failure note (but no pending-switch or
    // refused-pick note); a failure clears the row and draws that note with the
    // backend's error. A no-op while the panel is closed.
    RefreshPreferencesDevices,
    // A keystroke in the Preferences fade-length box: stores the typed text
    // and clears the panel's inline note.
    PreferencesFadeChanged(String),
    // Enter in the Preferences fade-length box: a whole number of seconds in
    // 1..=10 saves the new fade length and closes the panel; anything else
    // keeps the panel open with an inline note.
    PreferencesFadeSubmitted,
    // A keystroke in the Preferences title-format box: stores the typed text
    // and clears the panel's inline note.
    PreferencesTitleChanged(String),
    // Enter in the Preferences title-format box: the trimmed text becomes the
    // saved `title_format=` naming, or the built-in naming when empty, and the
    // panel closes. No token is validated; `presentation` renders unknown
    // tokens verbatim.
    PreferencesTitleSubmitted,
    // Opening the Preferences panel, and its `Refresh` button, ask the backend
    // for its output devices as a task, and the answer arrives as
    // `PreferencesDevicesSettled`. The panel shows the list-pending note until
    // an open's answer, so a slow query does not freeze the window; `cause`
    // names an open or a Refresh press so a refresh's failure still reports.
    PreferencesDevicesSettled {
        epoch: u64,
        result: Result<Vec<String>, AppleMusicError>,
        cause: DeviceQueryCause,
    },
    // A press on one of the Preferences panel's output-device buttons: the
    // name is forwarded to the audio backend as a task and saved once the
    // backend answers, or the empty name selects the host default. The row
    // notes the switch is pending while the task runs; a refused pick keeps
    // the old device with the backend's error as the row's note.
    PreferencesDevicePicked(String),
    // A device pick's reply, carrying the pick's epoch and the device it was
    // issued for. The handler applies it only while that epoch is still the
    // newest pick, so a superseded reply cannot overwrite a newer switch.
    PreferencesDeviceSettled {
        epoch: u64,
        device: Option<String>,
        result: Result<(), AppleMusicError>,
    },
    // A keystroke in the Preferences skin-file box: stores the typed text and
    // clears the row's inline note.
    PreferencesSkinChanged(String),
    // Enter in the Preferences skin-file box: an empty box clears the saved
    // path at once; a non-empty path is read and decoded as a task, and its
    // outcome arrives as `PreferencesSkinSettled`. The row shows the pending
    // note while the check runs.
    PreferencesSkinSubmitted,
    // A skin check's reply, carrying the check's epoch and the path it was
    // issued for. The handler applies it only while that epoch is still the
    // newest check, so a superseded or reopened-panel reply cannot overwrite a
    // newer pick.
    PreferencesSkinSettled {
        epoch: u64,
        path: String,
        result: Result<(), crate::skin::SkinError>,
    },
    // A press on the Preferences key row's action pick list: selects that
    // configurable action and clears the new-binding box and note. Only a name
    // from the settings keymap's `ACTIONS` table selects anything.
    PreferencesKeyActionPicked(&'static str),
    // A keystroke in the Preferences key row's new-binding box: stores the
    // typed text and clears the row's note.
    PreferencesKeyBindingChanged(String),
    // Enter in the new-binding box or a press on `Set`: binds the selected
    // action to the typed keysym through the settings parser, applying it to
    // the running window at once and keeping the panel open with a note on
    // refusal. An empty box shows the `Type a key` note and binds nothing.
    PreferencesKeyBindingSubmitted,
    // A press on the key row's `Clear`: unbinds the selected action with an
    // empty override, leaving every other action's override alone.
    PreferencesKeyBindingCleared,
    // A press on the key row's `Default`: drops the selected action's saved
    // override, restoring its classic binding and leaving the others alone.
    PreferencesKeyBindingDefaulted,
    // A press on the key row's `Reset all`: drops every saved override,
    // restoring the whole classic table.
    PreferencesKeymapReset,
    // Plain J: flips the transient Jump to File panel. Opening needs a showing
    // song list (Songs or All Songs), closes every other transient panel, and
    // while shaded first restores the window. The flag is not persisted.
    ToggleJumpFile,
    // A keystroke in the Jump to File box: stores the typed filter text.
    JumpFileChanged(String),
    // Enter or the `Jump` button: plays the highlighted matching row and
    // closes the panel.
    JumpFileSubmitted,
    // The `Enqueue` button: queues the highlighted matching row to play on the
    // next forward step, as the browse menu's `Play next` does, and closes the
    // panel. It carries no epoch or index because it acts on the panel's
    // current highlight. Plays nothing now.
    JumpFileEnqueued,
    // Up while the Jump to File panel is open: moves the highlight to the
    // previous match, stopping at the first. Changes no playback state.
    JumpFileSelectionUp,
    // Down while the Jump to File panel is open: moves the highlight to the
    // next match, stopping at the last. Changes no playback state.
    JumpFileSelectionDown,
    // Page Up while the Jump to File panel is open: moves the highlight one
    // page of visible matches back, stopping at the first. Requests only the
    // match list scroll needed to show the landed row.
    JumpFileSelectionPageUp,
    // Page Down while the Jump to File panel is open: moves the highlight one
    // page of visible matches forward, stopping at the last. Requests only the
    // match list scroll needed to show the landed row.
    JumpFileSelectionPageDown,
    // A press on a Jump to File row: plays that row through `TrackSelected`
    // and closes the panel.
    JumpFileRowSelected {
        epoch: u64,
        index: usize,
    },
    // A plain or Shift-held Escape press while a transient panel is open:
    // close the showing About, Options, File info (with its Edit note box),
    // Jump to time, Preferences, Save preset, Save list, Export list, Import list,
    // Add to list, Play URL, Bookmarks, Sort, Jump to File, or browse context panel
    // by clearing those visibility flags and the Edit note box's text. No other
    // state changes and no work is scheduled; with no panel open the arm is a no-op.
    EscapePressed,
    // The LCD strip's always-on-top toggle. The arm flips the flag and
    // schedules `iced::window::set_level` for the resolved window, which is a
    // no-op until the window id resolves.
    ToggleAlwaysOnTop,
    // The window's inner size, captured just before the first shade. The
    // arm stores it and resizes the window down to the title-bar strip,
    // unless a newer toggle already left shade mode or captured the size.
    WindowShadeMeasured(iced::Size),
    // The window system reported a window's new screen position; the arm
    // checks whether that window is minimized before storing the point, so a
    // parked window is not saved as the next launch's placement. The id names
    // the main, playlist, or visualization window whose position it updates.
    WindowMoved(iced::window::Id, iced::Point),
    // The minimized check for a reported move came back: whether the window is
    // minimized, so the arm can drop a parked position instead of saving it.
    WindowMoveChecked(iced::window::Id, iced::Point, Option<bool>),
    // The window system reported a window's new size. The arm stores it only
    // for the unshaded playlist editor window, the one window that can be
    // resized; the main and visualization windows and the shade strip ignore
    // it.
    WindowResized(iced::window::Id, iced::Size),
}
