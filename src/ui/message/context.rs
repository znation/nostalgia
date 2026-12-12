//! The browse row's right-click context menu vocabulary: which row was
//! right-pressed, which of its rows the user chose, and the one row choice the
//! menu draws. The menu's row list is a [`BrowseContextAction`] rather than a
//! message each row publishes so the panel and the handler read the same list:
//! the panel draws exactly the actions the handler accepts for the showing
//! level, like the Sort panel's rows and [`super::SortField`].

/// A row of the browse context menu, and the action it stands for. Each action
/// is an operation the browse view already offers elsewhere — including the
/// four row moves Alt+Up, Alt+Down, Alt+Shift+Up, Alt+Shift+Down, and the remote
/// `move-row-*` commands publish; the menu only reaches it from a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BrowseContextAction {
    /// Open the row the menu was opened on: the same step a second left press
    /// or the browse view's `Open` button takes.
    Open,
    /// Play the album the menu was opened on: load its songs into the shared
    /// `Songs` list and start its first song. Only drawn on the three album
    /// levels — `Albums`, `All Albums`, and `Recently Added` — where a row
    /// names an album, and publishes [`super::Message::PlayAlbumSelected`].
    PlayAlbum,
    /// Play every song of the artist the menu was opened on: load that
    /// artist's albums' songs into the shared `Songs` list in album order and
    /// start the first. Only drawn on `Artists`, where a row names an artist,
    /// and publishes [`super::Message::PlayArtistSelected`].
    PlayArtist,
    /// Append every song of the artist the menu was opened on to a saved list:
    /// load that artist's albums' songs into the shared `Songs` list in album
    /// order and open the `ADD TO LIST` panel for every fetched id, without
    /// starting playback. Only drawn on `Artists`, where a row names an
    /// artist, and only while at least one saved list exists; publishes
    /// [`super::Message::AddArtistToListSelected`].
    AddArtistToList,
    /// Play the saved or library list the menu was opened on: load its songs
    /// into the shared `Songs` list and start the first song. Only drawn on the
    /// `Playlists` level, where a row names a library playlist or a saved
    /// list's sentinel, and publishes
    /// [`super::Message::PlaySelectedPlaylist`].
    PlayList,
    /// Append the saved list the menu was opened on to another saved list:
    /// open the `ADD TO LIST` panel carrying that saved list's stored song ids
    /// in stored order, without opening the list, switching view, changing the
    /// selection, or starting playback. Only drawn for a saved-list sentinel
    /// row on `Playlists` — a library playlist row draws no such row — and
    /// publishes [`super::Message::AddListToListSelected`].
    AddListToList,
    /// Play every song of the group the menu was opened on: load the selected
    /// genre's, year's, or composer's songs into the shared `Songs` list and
    /// start the first. Only drawn on `Genres`, `Years`, and `Composers`,
    /// where a row names a group, and publishes
    /// [`super::Message::PlayGroupSelected`].
    PlayGroup,
    /// Append every song of the group the menu was opened on to a saved list:
    /// open the `ADD TO LIST` panel with the selected genre's, year's, or
    /// composer's already-loaded songs in their stored order, without fetching,
    /// switching view, changing the selection, or starting playback. Only drawn
    /// on `Genres`, `Years`, and `Composers`, where a row names a group, and
    /// only while at least one saved list exists; publishes
    /// [`super::Message::AddGroupToListSelected`].
    AddGroupToList,
    /// Append the album the menu was opened on to a saved list: load its songs
    /// into the shared `Songs` list and open the `ADD TO LIST` panel for every
    /// fetched id in album order, without starting playback. Only drawn on the
    /// three album levels, where a row names an album, and only while at least
    /// one saved list exists; publishes
    /// [`super::Message::AddAlbumToListSelected`].
    AddAlbumToList,
    /// Open the File info panel for the row the menu was opened on: the same
    /// toggle Alt+3 and the LCD strip's `I` run.
    FileInfo,
    /// Queue the row the menu was opened on to play on the next forward step,
    /// or clear the queue when that row is already queued: publishes
    /// [`super::Message::PlayNextSelected`]. Only drawn on the three song
    /// levels, where a row names a `Song::id` a step can select.
    PlayNext,
    /// Remove the selected row from the showing songs list — the browse view's
    /// `Delete`-key remove-selected action.
    Remove,
    /// Keep only the selected row of the showing songs list — the context
    /// menu's `Crop` row, which publishes [`super::Message::CropBrowse`] and
    /// drops every other row. Drawn only on the shared `Songs` buffer, the same
    /// level `Remove` and `Clear` are.
    Crop,
    /// Clear the showing songs list — the browse view's
    /// `Ctrl+Shift+Delete` remove-all action.
    Clear,
    /// Keep the first copy of each song in the showing songs list and drop
    /// every later copy — the context menu's `Remove duplicates` row, which
    /// publishes [`super::Message::RemoveDuplicatesBrowse`]. Drawn only on the
    /// shared `Songs` buffer, the same level `Remove` and `Clear` are.
    RemoveDuplicates,
    /// Rename the saved song list the menu was opened on: publishes
    /// [`super::Message::RenameSelectedSavedList`], which opens the naming
    /// panel prefilled with that list's stored name. Only drawn for a selected
    /// saved-list sentinel row.
    RenameList,
    /// Swap the saved song list the menu was opened on with the one before it
    /// in stored order: publishes [`super::Message::MoveSelectedSavedListUp`].
    /// Only drawn for a saved-list row that has an earlier neighbour while the
    /// Playlists rows are in stored order.
    MoveListUp,
    /// Swap the saved song list the menu was opened on with the one after it
    /// in stored order: publishes [`super::Message::MoveSelectedSavedListDown`].
    /// Only drawn for a saved-list row that has a later neighbour while the
    /// Playlists rows are in stored order.
    MoveListDown,
    /// Move the saved song list the menu was opened on to the first stored
    /// position: publishes [`super::Message::MoveSelectedSavedListToTop`]. Only
    /// drawn for a saved-list row more than one place from that edge while the
    /// Playlists rows are in stored order, because the one-place row already
    /// reaches an adjacent edge.
    MoveListToTop,
    /// Move the saved song list the menu was opened on to the last stored
    /// position: publishes [`super::Message::MoveSelectedSavedListToBottom`].
    /// Only drawn for a saved-list row more than one place from that edge while
    /// the Playlists rows are in stored order.
    MoveListToBottom,
    /// Remove the saved song list the menu was opened on, and its Playlists
    /// row: publishes [`super::Message::DeleteSelectedSavedList`]. Only drawn
    /// for a selected saved-list sentinel row.
    DeleteList,
    /// Open the transient Sort panel over the showing list — its `Sort` button.
    Sort,
    /// Open the Save-list naming panel — its `Save list` button.
    SaveList,
    /// Open the `ADD TO LIST` panel for the row the menu was opened on:
    /// publishes [`super::Message::AddToListSelected`], which captures that
    /// row's song id and appends it to a saved list by name. Only drawn on a
    /// song level while at least one saved list exists.
    AddToList,
    /// Open the `ADD TO LIST` panel carrying every song id the showing song
    /// level draws, in showing order: publishes
    /// [`super::Message::AddAllToListSelected`], which appends the whole list to
    /// a saved list by name in one request. Only drawn on a song level while at
    /// least one saved list exists.
    AddAllToList,
    /// Move the selected row one place up: publishes
    /// [`super::Message::MoveSelectedRowUp`], the same message Alt+Up and the
    /// remote `move-row-up` command send. Drawn only when an earlier row
    /// exists.
    MoveRowUp,
    /// Move the selected row one place down: publishes
    /// [`super::Message::MoveSelectedRowDown`], the same message Alt+Down and
    /// the remote `move-row-down` command send. Drawn only when a later row
    /// exists.
    MoveRowDown,
    /// Move the selected row to the first row: publishes
    /// [`super::Message::MoveSelectedRowToTop`], the same message Alt+Shift+Up
    /// and the remote `move-row-to-top` command send. Drawn only when the row
    /// is more than one place from the top, so it never repeats `MoveRowUp`.
    MoveRowToTop,
    /// Move the selected row to the last row: publishes
    /// [`super::Message::MoveSelectedRowToBottom`], the same message
    /// Alt+Shift+Down and the remote `move-row-to-bottom` command send. Drawn
    /// only when the row is more than one place from the bottom, so it never
    /// repeats `MoveRowDown`.
    MoveRowToBottom,
    /// Refetch the showing level — its `Reload` button.
    Reload,
}

/// What one row of the context menu draws and publishes: the label and the
/// action behind it. `static` labels so the panel allocates nothing per frame,
/// like the Sort panel's rows.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BrowseContextRow {
    /// The label the row draws.
    pub label: &'static str,
    /// The action the row publishes.
    pub action: BrowseContextAction,
}
