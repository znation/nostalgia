//! The transient options menu: a modal overlay listing the app's existing on/off choices plus the
//! Stop with fadeout, Autoscroll song name, the Manual playlist advance, 10 songs back, 10 songs
//! forward, Back 5 seconds, Fwd 5 seconds, Start of list, End of list, Jump to time, Jump to file,
//! the Play URL panel toggle, File info, Add to list, the playlist and visualization window
//! toggles, and About rows, each applying that choice and closing the menu like a Winamp menu
//! item. Its highlight is layout-only and unpersisted.

use iced::Element;
use iced::widget::Column;

use crate::ui::{Message, OptionsRow, style, theme};

use super::{
    labeled_button,
    modal::{modal_overlay, panel_heading},
};

/// The vertical gap between the menu's rows: the 30-row list needs a compact
/// pitch to fit the main window, like Winamp's menus.
const OPTIONS_ROW_SPACING: f32 = 0.5;

/// The row buttons' `[vertical, horizontal]` padding: 1px above and below
/// keeps every row's drawn text inside the main window's height with the
/// 30-row list (the window's 768px height is the budget: the pitch is the row
/// text, this padding twice over, and the gap above).
const OPTIONS_ROW_PADDING: [f32; 2] = [1.0, 10.0];

/// The always-on-top row's label: `On` while the window is pinned above other
/// windows, `Off` otherwise. Pure so the wording is testable without a
/// renderer, like the other row labels.
pub(super) fn always_on_top_label(always_on_top: bool) -> &'static str {
    if always_on_top {
        "Always on Top: On"
    } else {
        "Always on Top: Off"
    }
}

/// The time row's label: `Remaining` while the time readout counts down,
/// `Elapsed` otherwise.
pub(super) fn time_label(time_remaining: bool) -> &'static str {
    if time_remaining {
        "Time: Remaining"
    } else {
        "Time: Elapsed"
    }
}

/// The autoscroll row's label: `On` while the too-long Now Playing title
/// scrolls on its own, `Off` while the automatic scroll is stopped.
pub(super) fn autoscroll_label(autoscroll: bool) -> &'static str {
    if autoscroll {
        "Autoscroll song name: On"
    } else {
        "Autoscroll song name: Off"
    }
}

/// The visualizer row's label: `Shown` while the LCD draws the spectrum bars,
/// `Hidden` otherwise.
pub(super) fn visualizer_label(visualizer_visible: bool) -> &'static str {
    if visualizer_visible {
        "Visualizer: Shown"
    } else {
        "Visualizer: Hidden"
    }
}

/// The visualization window row's label: `Shown` while the separate
/// visualization window is open, `Hidden` otherwise.
pub(super) fn visualization_window_label(visualization_window_visible: bool) -> &'static str {
    if visualization_window_visible {
        "Visualization window: Shown"
    } else {
        "Visualization window: Hidden"
    }
}

/// The playlist window row's label: `Shown` while the separate playlist
/// editor window is open, `Hidden` otherwise.
pub(super) fn playlist_window_label(playlist_window_visible: bool) -> &'static str {
    if playlist_window_visible {
        "Playlist window: Shown"
    } else {
        "Playlist window: Hidden"
    }
}

/// The equalizer row's label: `Shown` while the equalizer section is drawn,
/// `Hidden` otherwise.
pub(super) fn equalizer_label(eq_panel_visible: bool) -> &'static str {
    if eq_panel_visible {
        "Equalizer: Shown"
    } else {
        "Equalizer: Hidden"
    }
}

/// The library row's label: `Shown` while the library section is drawn,
/// `Hidden` otherwise.
pub(super) fn library_label(library_panel_visible: bool) -> &'static str {
    if library_panel_visible {
        "Library: Shown"
    } else {
        "Library: Hidden"
    }
}

/// The stop-after-current row's label: `On` while the one-shot is armed,
/// `Off` otherwise.
pub(super) fn stop_after_current_label(stop_after_current: bool) -> &'static str {
    if stop_after_current {
        "Stop after current: On"
    } else {
        "Stop after current: Off"
    }
}

/// The repeat row's label: `On` while Repeat is enabled, `Off` otherwise.
pub(super) fn repeat_label(repeat: bool) -> &'static str {
    if repeat { "Repeat: On" } else { "Repeat: Off" }
}

/// The shuffle row's label: `On` while Shuffle is enabled, `Off` otherwise.
pub(super) fn shuffle_label(shuffle: bool) -> &'static str {
    if shuffle {
        "Shuffle: On"
    } else {
        "Shuffle: Off"
    }
}

/// The manual-advance row's label: `On` while a song that plays to its end
/// stops instead of advancing, `Off` otherwise.
pub(super) fn manual_advance_label(manual_advance: bool) -> &'static str {
    if manual_advance {
        "Manual playlist advance: On"
    } else {
        "Manual playlist advance: Off"
    }
}

/// The current toggle state the options menu's labels are resolved from.
#[derive(Debug, Clone, Copy)]
pub struct OptionsState {
    /// The window is pinned above other windows.
    pub always_on_top: bool,
    /// The time readout counts down instead of up.
    pub time_remaining: bool,
    /// The too-long Now Playing title scrolls on its own.
    pub autoscroll: bool,
    /// The LCD draws the spectrum bars.
    pub visualizer_visible: bool,
    /// The separate visualization window is open.
    pub visualization_window_visible: bool,
    /// The separate playlist editor window is open.
    pub playlist_window_visible: bool,
    /// The equalizer section is drawn.
    pub eq_panel_visible: bool,
    /// The library section is drawn.
    pub library_panel_visible: bool,
    /// Playback stops at the end of the current song.
    pub stop_after_current: bool,
    /// Repeat is enabled.
    pub repeat: bool,
    /// Shuffle is enabled.
    pub shuffle: bool,
    /// A song that plays to its natural end stops instead of advancing.
    pub manual_advance: bool,
}

/// Resolve a row's label from the current toggle state.
pub(super) fn options_row_label(row: OptionsRow, state: OptionsState) -> &'static str {
    match row {
        OptionsRow::AlwaysOnTop => always_on_top_label(state.always_on_top),
        OptionsRow::TimeDisplay => time_label(state.time_remaining),
        OptionsRow::Autoscroll => autoscroll_label(state.autoscroll),
        OptionsRow::Visualizer => visualizer_label(state.visualizer_visible),
        OptionsRow::VisualizationWindow => {
            visualization_window_label(state.visualization_window_visible)
        }
        OptionsRow::PlaylistWindow => playlist_window_label(state.playlist_window_visible),
        OptionsRow::EqualizerPanel => equalizer_label(state.eq_panel_visible),
        OptionsRow::LibraryPanel => library_label(state.library_panel_visible),
        OptionsRow::FadeOutAndStop => "Stop with fadeout",
        OptionsRow::StopAfterCurrent => stop_after_current_label(state.stop_after_current),
        OptionsRow::Repeat => repeat_label(state.repeat),
        OptionsRow::Shuffle => shuffle_label(state.shuffle),
        OptionsRow::ManualAdvance => manual_advance_label(state.manual_advance),
        OptionsRow::JumpTracksBack => "10 songs back",
        OptionsRow::JumpTracksForward => "10 songs forward",
        OptionsRow::SeekBackward => "Back 5 seconds",
        OptionsRow::SeekForward => "Fwd 5 seconds",
        OptionsRow::StartOfList => "Start of list",
        OptionsRow::EndOfList => "End of list",
        OptionsRow::JumpTime => "Jump to time",
        OptionsRow::JumpFile => "Jump to file",
        OptionsRow::PlayUrl => "Play URL...",
        OptionsRow::Bookmarks => "Bookmarks...",
        OptionsRow::Preferences => "Preferences...",
        OptionsRow::FileInfo => "File info",
        OptionsRow::AddToList => "Add to list",
        OptionsRow::ExportList => "Export list...",
        OptionsRow::ImportList => "Import list...",
        OptionsRow::About => "About Nostalgia",
        OptionsRow::Close => "Close",
    }
}

/// Style for an options-menu row: the base chrome button look, with the menu's
/// row highlight laid over it while `selected` names this row.
pub(super) fn options_row_style(
    selected: bool,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style {
    let mut chrome = style::chrome_button_style(status);
    if selected {
        chrome.background = Some(theme::row_highlight().into());
        chrome.text_color = theme::playing_row_text();
    }
    chrome
}

/// Stacks the transient options menu over `base` through [`modal_overlay`]. The backdrop and Close
/// publish [`Message::ToggleOptions`]; toggle rows publish [`Message::OptionsChoice`] (so do the
/// 10 songs back/forward, Stop with fadeout, Back/Fwd 5 seconds, Start/End of list, Jump, and
/// Add to list rows), the Play URL row publishes [`Message::TogglePlayUrl`], the Bookmarks row
/// publishes [`Message::ToggleBookmarks`], the Export list row publishes
/// [`Message::ToggleExportList`], the Import list row publishes
/// [`Message::ToggleImportList`], and About publishes [`Message::ToggleAbout`].
/// Each row closes the menu through its existing handler. `selected` highlights
/// the keyboard row without changing the labels or mouse messages.
pub fn view_options_overlay<'a>(
    base: Element<'a, Message>,
    state: OptionsState,
    selected: usize,
) -> Element<'a, Message> {
    // The Options menu keeps its own tighter row pitch, so it starts from a
    // bare Column but shares the panels' tape heading.
    let mut content = Column::new()
        .spacing(OPTIONS_ROW_SPACING)
        .align_x(iced::alignment::Horizontal::Center)
        .push(panel_heading("OPTIONS"));
    for (index, row) in OptionsRow::ALL.into_iter().enumerate() {
        content = content.push(
            labeled_button(options_row_label(row, state), row.message())
                .padding(OPTIONS_ROW_PADDING)
                .style(move |_, status| options_row_style(index == selected, status)),
        );
    }

    // The stack forwards keyboard events to its base, including a focused
    // search input's Enter. Covered controls must not act behind this menu.
    modal_overlay(
        base.map(|_| Message::Ignored),
        content,
        Message::ToggleOptions,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_row_style_highlights_selection_in_each_status() {
        use iced::widget::button::Status;
        for status in [
            Status::Active,
            Status::Hovered,
            Status::Pressed,
            Status::Disabled,
        ] {
            assert_eq!(
                options_row_style(false, status),
                style::chrome_button_style(status)
            );
            let selected = options_row_style(true, status);
            assert_eq!(selected.background, Some(theme::row_highlight().into()));
            assert_eq!(selected.text_color, theme::playing_row_text());
        }
    }

    #[test]
    fn always_on_top_label_mirrors_the_flag() {
        assert_eq!(always_on_top_label(true), "Always on Top: On");
        assert_eq!(always_on_top_label(false), "Always on Top: Off");
    }

    #[test]
    fn time_label_names_the_readout_mode() {
        assert_eq!(time_label(true), "Time: Remaining");
        assert_eq!(time_label(false), "Time: Elapsed");
    }

    #[test]
    fn autoscroll_label_mirrors_the_flag() {
        assert_eq!(autoscroll_label(true), "Autoscroll song name: On");
        assert_eq!(autoscroll_label(false), "Autoscroll song name: Off");
    }

    #[test]
    fn visualizer_label_mirrors_the_flag() {
        assert_eq!(visualizer_label(true), "Visualizer: Shown");
        assert_eq!(visualizer_label(false), "Visualizer: Hidden");
    }

    #[test]
    fn visualization_window_label_mirrors_the_window_state() {
        assert_eq!(
            visualization_window_label(true),
            "Visualization window: Shown"
        );
        assert_eq!(
            visualization_window_label(false),
            "Visualization window: Hidden"
        );
    }

    #[test]
    fn playlist_window_label_mirrors_the_window_state() {
        assert_eq!(playlist_window_label(true), "Playlist window: Shown");
        assert_eq!(playlist_window_label(false), "Playlist window: Hidden");
    }

    #[test]
    fn equalizer_label_mirrors_the_flag() {
        assert_eq!(equalizer_label(true), "Equalizer: Shown");
        assert_eq!(equalizer_label(false), "Equalizer: Hidden");
    }

    #[test]
    fn repeat_and_shuffle_labels_mirror_their_flags() {
        assert_eq!(repeat_label(true), "Repeat: On");
        assert_eq!(repeat_label(false), "Repeat: Off");
        assert_eq!(shuffle_label(true), "Shuffle: On");
        assert_eq!(shuffle_label(false), "Shuffle: Off");
    }

    #[test]
    fn manual_advance_label_mirrors_the_flag() {
        assert_eq!(manual_advance_label(true), "Manual playlist advance: On");
        assert_eq!(manual_advance_label(false), "Manual playlist advance: Off");
    }

    #[test]
    fn stop_after_current_label_mirrors_the_flag() {
        assert_eq!(stop_after_current_label(true), "Stop after current: On");
        assert_eq!(stop_after_current_label(false), "Stop after current: Off");
    }

    #[test]
    fn library_label_mirrors_the_flag() {
        assert_eq!(library_label(true), "Library: Shown");
        assert_eq!(library_label(false), "Library: Hidden");
    }
}
