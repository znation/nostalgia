use super::*;

/// The options overlay over a blank full-space base, so its layout is measured
/// against the same window limits as the root view. `all_on` selects the
/// on/remaining/shown labels; `false` selects off/elapsed/hidden. Row 0 is
/// highlighted.
pub(super) fn options_overlay_element(all_on: bool) -> Element<'static, Message> {
    options_overlay_element_selected(all_on, 0)
}

/// Like [`options_overlay_element`], naming the highlighted row's index.
fn options_overlay_element_selected(all_on: bool, selected: usize) -> Element<'static, Message> {
    let base: Element<'static, Message> = fill_base();
    let state = super::super::OptionsState {
        always_on_top: all_on,
        time_remaining: all_on,
        autoscroll: all_on,
        visualizer_visible: all_on,
        visualization_window_visible: all_on,
        playlist_window_visible: all_on,
        eq_panel_visible: all_on,
        library_panel_visible: all_on,
        stop_after_current: all_on,
        repeat: all_on,
        shuffle: all_on,
        manual_advance: all_on,
    };
    super::super::view_options_overlay(base, state, selected)
}

// The `selected` argument must move the highlight to exactly that row: the two
// highlighted rows draw differently between the two overlays, while every other
// row draws identically. A label's glyph bounds are used so the comparison reads
// the selected row's white text against an ordinary row's chrome text.
#[test]
fn options_overlay_highlights_only_the_selected_row() {
    let rows = [
        "Always on Top: Off",
        "Time: Elapsed",
        "Autoscroll song name: Off",
        "Visualizer: Hidden",
        "Visualization window: Hidden",
        "Playlist window: Hidden",
        "Equalizer: Hidden",
        "Library: Hidden",
        "Stop with fadeout",
        "Stop after current: Off",
        "Repeat: Off",
        "Shuffle: Off",
        "Manual playlist advance: Off",
        "10 songs back",
        "10 songs forward",
        "Back 5 seconds",
        "Fwd 5 seconds",
        "Start of list",
        "End of list",
        "Jump to time",
        "Jump to file",
        "Play URL...",
        "Bookmarks...",
        "Preferences...",
        "File info",
        "Add to list",
        "Export list...",
        "Import list...",
        "About Nostalgia",
        "Close",
    ];
    assert_eq!(rows.len(), OptionsRow::ALL.len());

    let mut renderer = layout_capture::headless_renderer();
    let mut first = options_overlay_element_selected(false, 0);
    let (first_capture, first_pixels) =
        layout_capture::capture_text_and_pixels(&mut first, &mut renderer, &iced::Theme::Dark);
    let mut second = options_overlay_element_selected(false, rows.len() - 1);
    let (second_capture, second_pixels) =
        layout_capture::capture_text_and_pixels(&mut second, &mut renderer, &iced::Theme::Dark);

    for (index, label) in rows.into_iter().enumerate() {
        let first_bounds = first_capture.find(label);
        let second_bounds = second_capture.find(label);
        assert_eq!(
            first_bounds, second_bounds,
            "the highlight must not move or resize {label:?}"
        );
        let highlighted = index == 0 || index == rows.len() - 1;
        if highlighted {
            assert_ne!(
                first_pixels.region(first_bounds),
                second_pixels.region(second_bounds),
                "row {index} ({label:?}) must draw differently when it is the selected row"
            );
        } else {
            assert_eq!(
                first_pixels.region(first_bounds),
                second_pixels.region(second_bounds),
                "row {index} ({label:?}) must draw identically while unselected in both overlays"
            );
        }
    }
}

#[test]
fn options_overlay_draws_each_row_with_its_state() {
    let cases = [
        (
            false,
            [
                "Always on Top: Off",
                "Time: Elapsed",
                "Autoscroll song name: Off",
                "Visualizer: Hidden",
                "Visualization window: Hidden",
                "Playlist window: Hidden",
                "Equalizer: Hidden",
                "Library: Hidden",
                "Stop with fadeout",
                "Stop after current: Off",
                "Repeat: Off",
                "Shuffle: Off",
                "Manual playlist advance: Off",
            ],
        ),
        (
            true,
            [
                "Always on Top: On",
                "Time: Remaining",
                "Autoscroll song name: On",
                "Visualizer: Shown",
                "Visualization window: Shown",
                "Playlist window: Shown",
                "Equalizer: Shown",
                "Library: Shown",
                "Stop with fadeout",
                "Stop after current: On",
                "Repeat: On",
                "Shuffle: On",
                "Manual playlist advance: On",
            ],
        ),
    ];
    for (all_on, rows) in cases {
        let mut element = options_overlay_element(all_on);
        let capture =
            layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
        let texts: Vec<&str> = capture.texts().collect();
        for expected in ["OPTIONS"].into_iter().chain(rows).chain([
            "10 songs back",
            "10 songs forward",
            "Back 5 seconds",
            "Fwd 5 seconds",
            "Start of list",
            "End of list",
            "Jump to time",
            "Jump to file",
            "Play URL...",
            "File info",
            "Add to list",
            "Export list...",
            "Import list...",
            "About Nostalgia",
            "Close",
        ]) {
            assert!(
                texts.contains(&expected),
                "the options overlay must draw {expected:?} (all_on: {all_on}): {texts:?}"
            );
        }
    }
}

// The menu's compact row pitch must keep every row, heading through Close,
// fully inside the default 1024×768 main window instead of squeezing the lower
// rows to zero height.
#[test]
fn options_overlay_fits_every_row_in_the_main_window() {
    let mut element = options_overlay_element(false);
    let capture =
        layout_capture::capture_text_in_window(&mut element, &layout_capture::headless_renderer());
    assert_eq!(capture.size(), iced::Size::new(1024.0, 768.0));
    for (text, bounds) in capture.fragments() {
        assert!(
            bounds.y >= 0.0 && bounds.height > 0.0 && bounds.y + bounds.height <= 768.0,
            "{text:?} must be fully inside the 1024×768 window: {bounds:?}"
        );
    }
    capture.find("Close");
}

// A press on each row publishes that choice's message; Close and the backdrop
// each dismiss the menu with one ToggleOptions; a press on the panel's own
// text chrome is swallowed with Ignored, so the menu stays open.
#[test]
fn options_overlay_publishes_each_choice_and_closes_from_close_and_backdrop() {
    let mut renderer = layout_capture::headless_renderer();
    for label in [
        "Always on Top: Off",
        "Time: Elapsed",
        "Autoscroll song name: Off",
        "Visualizer: Hidden",
        "Visualization window: Hidden",
        "Playlist window: Hidden",
        "Equalizer: Hidden",
        "Library: Hidden",
        "Stop with fadeout",
        "Stop after current: Off",
        "Repeat: Off",
        "Shuffle: Off",
        "Manual playlist advance: Off",
        "10 songs back",
        "10 songs forward",
        "Back 5 seconds",
        "Fwd 5 seconds",
        "Start of list",
        "End of list",
        "Jump to time",
        "Jump to file",
        "Play URL...",
        "Preferences...",
        "File info",
        "Add to list",
        "Export list...",
        "Import list...",
        "About Nostalgia",
        "Close",
        "OPTIONS",
        "BACKDROP",
    ] {
        let messages = click_text(options_overlay_element(false), &mut renderer, label);
        let toggles = messages
            .iter()
            .filter(|message| matches!(message, Message::ToggleOptions))
            .count();
        match label {
            "Always on Top: Off" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::AlwaysOnTop)
                )),
                "the always-on-top row must publish its choice: {messages:?}"
            ),
            "Time: Elapsed" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::TimeDisplay)
                )),
                "the time row must publish its choice: {messages:?}"
            ),
            "Autoscroll song name: Off" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::Autoscroll)
                )),
                "the autoscroll row must publish its choice: {messages:?}"
            ),
            "Visualizer: Hidden" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::Visualizer)
                )),
                "the visualizer row must publish its choice: {messages:?}"
            ),
            "Visualization window: Hidden" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::VisualizationWindow)
                )),
                "the visualization window row must publish its choice: {messages:?}"
            ),
            "Playlist window: Hidden" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::PlaylistWindow)
                )),
                "the playlist window row must publish its choice: {messages:?}"
            ),
            "Equalizer: Hidden" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::EqualizerPanel)
                )),
                "the equalizer row must publish its choice: {messages:?}"
            ),
            "Library: Hidden" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::LibraryPanel)
                )),
                "the library row must publish its choice: {messages:?}"
            ),
            "Stop with fadeout" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::FadeOutAndStop)
                )),
                "the stop-with-fadeout row must publish its choice: {messages:?}"
            ),
            "Stop after current: Off" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::StopAfterCurrent)
                )),
                "the stop-after-current row must publish its choice: {messages:?}"
            ),
            "Repeat: Off" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::Repeat)
                )),
                "the repeat row must publish its choice: {messages:?}"
            ),
            "Shuffle: Off" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::Shuffle)
                )),
                "the shuffle row must publish its choice: {messages:?}"
            ),
            "Manual playlist advance: Off" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::ManualAdvance)
                )),
                "the manual-advance row must publish its choice: {messages:?}"
            ),
            "10 songs back" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::JumpTracksBack)
                )),
                "the ten-songs-back row must publish its choice: {messages:?}"
            ),
            "10 songs forward" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::JumpTracksForward)
                )),
                "the ten-songs-forward row must publish its choice: {messages:?}"
            ),
            "Back 5 seconds" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::SeekBackward)
                )),
                "the back-5-seconds row must publish its choice: {messages:?}"
            ),
            "Fwd 5 seconds" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::SeekForward)
                )),
                "the fwd-5-seconds row must publish its choice: {messages:?}"
            ),
            "Start of list" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::StartOfList)
                )),
                "the start-of-list row must publish its choice: {messages:?}"
            ),
            "End of list" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::EndOfList)
                )),
                "the end-of-list row must publish its choice: {messages:?}"
            ),
            "Jump to time" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::JumpTime)
                )),
                "the jump-to-time row must publish its choice: {messages:?}"
            ),
            "Jump to file" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::JumpFile)
                )),
                "the jump-to-file row must publish its choice: {messages:?}"
            ),
            "File info" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::FileInfo)
                )),
                "the file-info row must publish its choice: {messages:?}"
            ),
            "Add to list" => assert!(
                messages.iter().any(|message| matches!(
                    message,
                    Message::OptionsChoice(OptionsChoice::AddToList)
                )),
                "the add-to-list row must publish its choice: {messages:?}"
            ),
            "Export list..." => assert!(
                messages
                    .iter()
                    .any(|message| matches!(message, Message::ToggleExportList)),
                "the export-list row must publish ToggleExportList: {messages:?}"
            ),
            "Import list..." => assert!(
                messages
                    .iter()
                    .any(|message| matches!(message, Message::ToggleImportList)),
                "the import-list row must publish ToggleImportList: {messages:?}"
            ),
            "Play URL..." => assert!(
                messages
                    .iter()
                    .any(|message| matches!(message, Message::TogglePlayUrl)),
                "the Play URL row must publish TogglePlayUrl: {messages:?}"
            ),
            "Preferences..." => assert!(
                messages
                    .iter()
                    .any(|message| matches!(message, Message::TogglePreferences)),
                "the Preferences row must publish TogglePreferences: {messages:?}"
            ),
            "About Nostalgia" => assert!(
                messages
                    .iter()
                    .any(|message| matches!(message, Message::ToggleAbout)),
                "the About row must publish ToggleAbout: {messages:?}"
            ),
            "OPTIONS" => {
                assert_eq!(
                    toggles, 0,
                    "the panel's chrome must not dismiss it: {messages:?}"
                );
                assert_eq!(
                    messages.len(),
                    1,
                    "the panel must publish exactly one message: {messages:?}"
                );
                assert!(
                    matches!(messages.first(), Some(Message::Ignored)),
                    "the panel must swallow the press with Ignored: {messages:?}"
                );
            }
            _ => assert_eq!(
                toggles, 1,
                "{label} must publish exactly one ToggleOptions: {messages:?}"
            ),
        }
    }
}
