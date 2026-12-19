//! The transient OPTIONS menu's vocabulary: the choice each row applies and the
//! rows in their shared drawing and keyboard order. The messages themselves
//! stay in the parent module, so each row maps onto an existing `Message`.

use super::Message;

/// A row of the transient options menu, each naming the existing on/off
/// toggle its press reuses after closing the menu. These choices introduce
/// no additional settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OptionsChoice {
    /// Reuses [`Message::ToggleAlwaysOnTop`].
    AlwaysOnTop,
    /// Reuses [`Message::ToggleTimeDisplay`].
    TimeDisplay,
    /// Reuses [`Message::ToggleAutoscroll`].
    Autoscroll,
    /// Reuses [`Message::ToggleVisualizer`].
    Visualizer,
    /// Reuses [`Message::ToggleVisualizationWindow`].
    VisualizationWindow,
    /// Reuses [`Message::TogglePlaylistWindow`].
    PlaylistWindow,
    /// Reuses [`Message::ToggleEqualizerPanel`].
    EqualizerPanel,
    /// Reuses [`Message::ToggleLibraryPanel`].
    LibraryPanel,
    /// Reuses [`Message::FadeOutAndStop`].
    FadeOutAndStop,
    /// Reuses [`Message::ToggleStopAfterCurrent`].
    StopAfterCurrent,
    /// Reuses [`Message::ToggleRepeat`].
    Repeat,
    /// Reuses [`Message::ToggleShuffle`].
    Shuffle,
    /// Reuses the shared Manual playlist advance toggle
    /// (`AppState::toggle_manual_advance`).
    ManualAdvance,
    /// Reuses [`Message::JumpTracksBack`].
    JumpTracksBack,
    /// Reuses [`Message::JumpTracksForward`].
    JumpTracksForward,
    /// Reuses [`Message::SeekBackward`].
    SeekBackward,
    /// Reuses [`Message::SeekForward`].
    SeekForward,
    /// Reuses [`Message::FirstTrack`].
    StartOfList,
    /// Reuses [`Message::LastTrack`].
    EndOfList,
    /// Opens the Jump to time panel when a preview of known length is loaded.
    JumpTime,
    /// Opens the Jump to File panel while a song list is showing.
    JumpFile,
    /// Opens the File info panel for the showing song list's selected row, or
    /// the current track when none is selected.
    FileInfo,
    /// Opens the `ADD TO LIST` panel for the current track (`AppState::current_track`).
    AddToList,
}

/// Options rows in their shared drawing and keyboard order.
///
/// The variants only name the rows; [`Self::message`] gives the message a
/// press sends, which points at the [`OptionsChoice`] row carrying the
/// behavior, or at the toggle message for the rows with no choice.
#[derive(Debug, Clone, Copy)]
pub(crate) enum OptionsRow {
    AlwaysOnTop,
    TimeDisplay,
    Autoscroll,
    Visualizer,
    VisualizationWindow,
    PlaylistWindow,
    EqualizerPanel,
    LibraryPanel,
    FadeOutAndStop,
    StopAfterCurrent,
    Repeat,
    Shuffle,
    ManualAdvance,
    JumpTracksBack,
    JumpTracksForward,
    SeekBackward,
    SeekForward,
    StartOfList,
    EndOfList,
    JumpTime,
    JumpFile,
    PlayUrl,
    Bookmarks,
    Preferences,
    FileInfo,
    AddToList,
    ExportList,
    ImportList,
    About,
    Close,
}

impl OptionsRow {
    /// Every row, in the menu's drawing order and the keyboard's move order.
    pub(in crate::ui) const ALL: [Self; 30] = [
        Self::AlwaysOnTop,
        Self::TimeDisplay,
        Self::Autoscroll,
        Self::Visualizer,
        Self::VisualizationWindow,
        Self::PlaylistWindow,
        Self::EqualizerPanel,
        Self::LibraryPanel,
        Self::FadeOutAndStop,
        Self::StopAfterCurrent,
        Self::Repeat,
        Self::Shuffle,
        Self::ManualAdvance,
        Self::JumpTracksBack,
        Self::JumpTracksForward,
        Self::SeekBackward,
        Self::SeekForward,
        Self::StartOfList,
        Self::EndOfList,
        Self::JumpTime,
        Self::JumpFile,
        Self::PlayUrl,
        Self::Bookmarks,
        Self::Preferences,
        Self::FileInfo,
        Self::AddToList,
        Self::ExportList,
        Self::ImportList,
        Self::About,
        Self::Close,
    ];

    /// The message a press on this row sends, reusing the matching shared
    /// toggle where one exists.
    pub(in crate::ui) fn message(self) -> Message {
        match self {
            Self::AlwaysOnTop => Message::OptionsChoice(OptionsChoice::AlwaysOnTop),
            Self::TimeDisplay => Message::OptionsChoice(OptionsChoice::TimeDisplay),
            Self::Autoscroll => Message::OptionsChoice(OptionsChoice::Autoscroll),
            Self::Visualizer => Message::OptionsChoice(OptionsChoice::Visualizer),
            Self::VisualizationWindow => Message::OptionsChoice(OptionsChoice::VisualizationWindow),
            Self::PlaylistWindow => Message::OptionsChoice(OptionsChoice::PlaylistWindow),
            Self::EqualizerPanel => Message::OptionsChoice(OptionsChoice::EqualizerPanel),
            Self::LibraryPanel => Message::OptionsChoice(OptionsChoice::LibraryPanel),
            Self::FadeOutAndStop => Message::OptionsChoice(OptionsChoice::FadeOutAndStop),
            Self::StopAfterCurrent => Message::OptionsChoice(OptionsChoice::StopAfterCurrent),
            Self::Repeat => Message::OptionsChoice(OptionsChoice::Repeat),
            Self::Shuffle => Message::OptionsChoice(OptionsChoice::Shuffle),
            Self::ManualAdvance => Message::OptionsChoice(OptionsChoice::ManualAdvance),
            Self::JumpTracksBack => Message::OptionsChoice(OptionsChoice::JumpTracksBack),
            Self::JumpTracksForward => Message::OptionsChoice(OptionsChoice::JumpTracksForward),
            Self::SeekBackward => Message::OptionsChoice(OptionsChoice::SeekBackward),
            Self::SeekForward => Message::OptionsChoice(OptionsChoice::SeekForward),
            Self::StartOfList => Message::OptionsChoice(OptionsChoice::StartOfList),
            Self::EndOfList => Message::OptionsChoice(OptionsChoice::EndOfList),
            Self::JumpTime => Message::OptionsChoice(OptionsChoice::JumpTime),
            Self::JumpFile => Message::OptionsChoice(OptionsChoice::JumpFile),
            Self::PlayUrl => Message::TogglePlayUrl,
            Self::Bookmarks => Message::ToggleBookmarks,
            Self::Preferences => Message::TogglePreferences,
            Self::FileInfo => Message::OptionsChoice(OptionsChoice::FileInfo),
            Self::AddToList => Message::OptionsChoice(OptionsChoice::AddToList),
            Self::ExportList => Message::ToggleExportList,
            Self::ImportList => Message::ToggleImportList,
            Self::About => Message::ToggleAbout,
            Self::Close => Message::ToggleOptions,
        }
    }
}

#[cfg(test)]
mod tests;
