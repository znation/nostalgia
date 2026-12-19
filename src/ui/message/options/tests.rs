use super::*;

#[test]
fn options_rows_map_to_mouse_messages_in_draw_order() {
    let messages = OptionsRow::ALL.map(OptionsRow::message);
    assert!(matches!(
        messages,
        [
            Message::OptionsChoice(OptionsChoice::AlwaysOnTop),
            Message::OptionsChoice(OptionsChoice::TimeDisplay),
            Message::OptionsChoice(OptionsChoice::Autoscroll),
            Message::OptionsChoice(OptionsChoice::Visualizer),
            Message::OptionsChoice(OptionsChoice::VisualizationWindow),
            Message::OptionsChoice(OptionsChoice::PlaylistWindow),
            Message::OptionsChoice(OptionsChoice::EqualizerPanel),
            Message::OptionsChoice(OptionsChoice::LibraryPanel),
            Message::OptionsChoice(OptionsChoice::FadeOutAndStop),
            Message::OptionsChoice(OptionsChoice::StopAfterCurrent),
            Message::OptionsChoice(OptionsChoice::Repeat),
            Message::OptionsChoice(OptionsChoice::Shuffle),
            Message::OptionsChoice(OptionsChoice::ManualAdvance),
            Message::OptionsChoice(OptionsChoice::JumpTracksBack),
            Message::OptionsChoice(OptionsChoice::JumpTracksForward),
            Message::OptionsChoice(OptionsChoice::SeekBackward),
            Message::OptionsChoice(OptionsChoice::SeekForward),
            Message::OptionsChoice(OptionsChoice::StartOfList),
            Message::OptionsChoice(OptionsChoice::EndOfList),
            Message::OptionsChoice(OptionsChoice::JumpTime),
            Message::OptionsChoice(OptionsChoice::JumpFile),
            Message::TogglePlayUrl,
            Message::ToggleBookmarks,
            Message::TogglePreferences,
            Message::OptionsChoice(OptionsChoice::FileInfo),
            Message::OptionsChoice(OptionsChoice::AddToList),
            Message::ToggleExportList,
            Message::ToggleImportList,
            Message::ToggleAbout,
            Message::ToggleOptions,
        ]
    ));
}
