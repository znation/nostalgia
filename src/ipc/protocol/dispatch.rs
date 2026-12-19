//! The [`Message`] each wire command delivers to the running player.

use super::{Command, SortField, ViewName};
use crate::ui::{Message, SortField as BrowseSortField, SortOrder as BrowseSortOrder};

/// Maps the wire sort vocabulary onto the browse handler's own field enum, so a
/// remote `sort` reorders through exactly the panel row's handler.
fn browse_sort_field(field: SortField) -> BrowseSortField {
    match field {
        SortField::Name => BrowseSortField::Name,
        SortField::Artist => BrowseSortField::Artist,
        SortField::Album => BrowseSortField::Album,
        SortField::TrackNumber => BrowseSortField::TrackNumber,
        SortField::Length => BrowseSortField::Length,
        SortField::Year => BrowseSortField::Year,
    }
}

impl Command {
    /// The [`Message`] this command delivers to the running player. The
    /// transport, window, panel, transient-panel, list-edit, fade, edge-jump,
    /// and ten-song jump messages are the same ones the on-screen controls and
    /// keyboard send, so a remote command cannot drift from local behavior. The
    /// row-move messages [`Message::MoveSelectedRowUp`],
    /// [`Message::MoveSelectedRowDown`], [`Message::MoveSelectedRowToTop`], and
    /// [`Message::MoveSelectedRowToBottom`] are the Alt chords' own messages,
    /// and the `move-list-up`, `move-list-down`, `move-list-to-top`, and
    /// `move-list-to-bottom` commands map to the Playlists menu's own
    /// [`Message::MoveSelectedSavedListUp`],
    /// [`Message::MoveSelectedSavedListDown`],
    /// [`Message::MoveSelectedSavedListToTop`], and
    /// [`Message::MoveSelectedSavedListToBottom`] messages.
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
    /// `view` command maps to the matching root-view button's message, one per
    /// [`ViewName`], and the `sort` and `sort-desc` commands map to
    /// [`Message::SortFieldRemote`] with the matching field and direction, the
    /// same reorder a Sort panel row performs without its panel flag edit.
    ///
    /// The read-only query [`Command::NowPlaying`] maps to no message: it is
    /// answered through its own reply channel (see [`Command::is_query`]), not
    /// queued as an action, so every action variant maps to `Some` and only
    /// the query maps to `None`.
    #[must_use]
    pub(crate) fn message(&self) -> Option<Message> {
        let message = match self {
            // The query is answered by the listener's reply channel, never
            // queued: `reply_for` branches on `is_query` before it reaches
            // this mapping.
            Self::NowPlaying => return None,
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
            Self::ClearCache => Message::ClearCache,
            Self::Shade => Message::SetWindowShade(true),
            Self::Unshade => Message::SetWindowShade(false),
            Self::PlaylistWindow => Message::TogglePlaylistWindow,
            Self::PlaylistWindowShade => Message::SetPlaylistWindowShade(true),
            Self::PlaylistWindowUnshade => Message::SetPlaylistWindowShade(false),
            Self::VisualizationWindow => Message::ToggleVisualizationWindow,
            Self::VisualizationFullscreen => Message::SetVisualizationFullscreen(true),
            Self::VisualizationWindowed => Message::SetVisualizationFullscreen(false),
            Self::EqualizerPanel => Message::ToggleEqualizerPanel,
            Self::LibraryPanel => Message::ToggleLibraryPanel,
            Self::OptionsMenu => Message::ToggleOptions,
            Self::SortMenu => Message::ToggleSortMenu,
            // Both sort commands take the panel row's own remote message, which
            // leaves the panel flag alone; a closed panel stays closed.
            Self::Sort(field) => {
                Message::SortFieldRemote(browse_sort_field(*field), BrowseSortOrder::Ascending)
            }
            Self::SortDescending(field) => {
                Message::SortFieldRemote(browse_sort_field(*field), BrowseSortOrder::Descending)
            }
            Self::FileInfo => Message::ToggleFileInfo,
            Self::SetNote(text) => Message::SetNoteRemote(text.clone()),
            Self::ClearNote => Message::ClearNoteRemote,
            Self::SetTitleFormat(text) => Message::SetTitleFormatRemote(text.clone()),
            Self::ClearTitleFormat => Message::ClearTitleFormatRemote,
            Self::SetSkin(path) => Message::SetSkinRemote(path.clone()),
            Self::ClearSkin => Message::ClearSkinRemote,
            Self::SetOutputDevice(name) => Message::SetOutputDeviceRemote(name.clone()),
            Self::ClearOutputDevice => Message::SetOutputDeviceRemote(String::new()),
            Self::Preferences => Message::TogglePreferences,
            Self::SignOut => Message::SignOutRemote,
            Self::JumpTime => Message::ToggleJumpTime,
            Self::JumpFile => Message::ToggleJumpFile,
            Self::About => Message::ToggleAbout,
            Self::Bookmarks => Message::ToggleBookmarks,
            Self::Bookmark(url) => Message::BookmarkStreamUrl(url.clone()),
            Self::DeleteBookmark(url) => Message::DeleteBookmarkRemote(url.clone()),
            Self::ClearBookmarks => Message::ClearBookmarksRemote,
            Self::ResetKeys => Message::ResetKeysRemote,
            Self::SetKey(text) => Message::SetKeyRemote(text.clone()),
            Self::Repeat => Message::ToggleRepeat,
            Self::Shuffle => Message::ToggleShuffle,
            Self::StopAfterCurrent => Message::ToggleStopAfterCurrent,
            Self::ManualAdvance => Message::ToggleManualAdvance,
            Self::AlwaysOnTop => Message::ToggleAlwaysOnTop,
            Self::TimeDisplay => Message::ToggleTimeDisplay,
            Self::Autoscroll => Message::ToggleAutoscroll,
            // The player's volume is a 0.0–1.0 fraction; the wire uses the
            // same 0–100 percentage the slider shows. `SetVolume`, not
            // `VolumeChange`, because the latter opens a slider drag whose
            // only endings are a mouse release, a navigation key, or a wheel
            // roll over the panels — none of which a remote command has.
            Self::Volume(level) => Message::SetVolume(f32::from(*level) / 100.0),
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
            Self::PlayList(name) => Message::PlaySavedList(name.clone()),
            Self::AddToList(name) => Message::AddSelectedToList(name.clone()),
            Self::AddCurrentToList(name) => Message::AddCurrentToListRemote(name.clone()),
            Self::AddAllToList(name) => Message::AddAllToListRemote(name.clone()),
            Self::AddAlbumToList(name) => Message::AddAlbumToListRemote(name.clone()),
            Self::AddArtistToList(name) => Message::AddArtistToListRemote(name.clone()),
            Self::AddListToList(name) => Message::AddListToListRemote(name.clone()),
            Self::AddGroupToList(name) => Message::AddGroupToListRemote(name.clone()),
            Self::RenameList(name) => Message::RenameSelectedSavedListTo(name.clone()),
            Self::Search(query) => Message::SearchRemote(query.clone()),
            Self::CatalogSearch(query) => Message::CatalogSearchRemote(query.clone()),
            Self::ClearSearch => Message::ClearSearch,
            Self::SaveList => Message::ToggleSaveList,
            Self::SaveListAs(name) => Message::SaveListAsRemote(name.clone()),
            Self::ExportList(path) => Message::ExportListRemote(path.clone()),
            Self::ImportList(path) => Message::ImportListRemote(path.clone()),
            Self::SavePreset => Message::ToggleSavePreset,
            Self::SavePresetAs(name) => Message::SavePresetAsRemote(name.clone()),
            Self::RemoveSelected => Message::RemoveSelectedBrowse,
            Self::PlayAlbum => Message::PlayAlbumSelected,
            Self::PlayArtist => Message::PlayArtistSelected,
            Self::PlayGroup => Message::PlayGroupSelected,
            Self::PlayNext => Message::PlayNextSelected,
            Self::RemoveAll => Message::RemoveAllBrowse,
            Self::RemoveDuplicates => Message::RemoveDuplicatesBrowse,
            Self::Crop => Message::CropBrowse,
            Self::EqProcessing => Message::ToggleEqualizer,
            Self::EqAuto => Message::ToggleEqAuto,
            Self::EqPreamp(gain) => Message::EqPreampRemote(f32::from(*gain)),
            Self::EqBand(band, gain) => Message::EqBandRemote(*band, f32::from(*gain)),
            Self::DeletePreset(name) => Message::DeleteNamedPreset(name.clone()),
            Self::EqPreset(name) => Message::ApplyNamedEqPreset(name.clone()),
            // The dB scale label's own message, so the remote route and the
            // label cannot drift.
            Self::EqBands(gain) => Message::EqBandsSetAll(f32::from(*gain)),
            Self::RenamePreset(name) => Message::RenameAppliedPreset(name.clone()),
            Self::ReverseBrowse => Message::ReverseBrowse,
            Self::RandomizeBrowse => Message::RandomizeBrowse,
            Self::MoveRowUp => Message::MoveSelectedRowUp,
            Self::MoveRowDown => Message::MoveSelectedRowDown,
            Self::MoveRowToTop => Message::MoveSelectedRowToTop,
            Self::MoveRowToBottom => Message::MoveSelectedRowToBottom,
            Self::MoveListUp => Message::MoveSelectedSavedListUp,
            Self::MoveListDown => Message::MoveSelectedSavedListDown,
            Self::MoveListToTop => Message::MoveSelectedSavedListToTop,
            Self::MoveListToBottom => Message::MoveSelectedSavedListToBottom,
            Self::DeleteList => Message::DeleteSelectedSavedList,
            Self::MoveSelectionUp => Message::MoveBrowseSelectionUp,
            Self::MoveSelectionDown => Message::MoveBrowseSelectionDown,
            Self::SelectRow(row) => Message::SelectRowRemote(*row),
            Self::OpenSelected => Message::OpenSelected,
            Self::OpenBrowseContext => Message::OpenBrowseContext,
            // Escape's own message, so the remote close and the key cannot
            // drift from the shared transient-panel closer.
            Self::Dismiss => Message::EscapePressed,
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
        };
        Some(message)
    }
}
