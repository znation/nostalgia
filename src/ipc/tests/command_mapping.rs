//! Pins the command inventory in both directions: each command's wire
//! line parsing back to it, and each command's player message.

use super::*;
use crate::test_support::command_message;

#[test]
fn every_command_parses_back_from_its_wire_line() {
    let commands = [
        Command::Play,
        Command::Pause,
        Command::Stop,
        Command::FadeStop,
        Command::Quit,
        Command::Next,
        Command::Previous,
        Command::NextAlbum,
        Command::PreviousAlbum,
        Command::FirstTrack,
        Command::LastTrack,
        Command::BackTen,
        Command::ForwardTen,
        Command::Back,
        Command::ReloadLibrary,
        Command::ClearCache,
        Command::NowPlaying,
        Command::Shade,
        Command::Unshade,
        Command::PlaylistWindow,
        Command::PlaylistWindowShade,
        Command::PlaylistWindowUnshade,
        Command::VisualizationWindow,
        Command::VisualizationFullscreen,
        Command::VisualizationWindowed,
        Command::EqualizerPanel,
        Command::LibraryPanel,
        Command::OptionsMenu,
        Command::SortMenu,
        Command::Sort(SortField::Name),
        Command::SortDescending(SortField::Name),
        Command::Sort(SortField::Artist),
        Command::SortDescending(SortField::Artist),
        Command::Sort(SortField::Album),
        Command::SortDescending(SortField::Album),
        Command::Sort(SortField::TrackNumber),
        Command::SortDescending(SortField::TrackNumber),
        Command::Sort(SortField::Length),
        Command::SortDescending(SortField::Length),
        Command::Sort(SortField::Year),
        Command::SortDescending(SortField::Year),
        Command::FileInfo,
        Command::SetNote("Great take".to_string()),
        Command::ClearNote,
        Command::SetTitleFormat("%a - %t".to_string()),
        Command::ClearTitleFormat,
        Command::SetSkin("/packs/classic.wsz".to_string()),
        Command::ClearSkin,
        Command::SetOutputDevice("Headphones".to_string()),
        Command::ClearOutputDevice,
        Command::Preferences,
        Command::SignOut,
        Command::JumpTime,
        Command::JumpFile,
        Command::About,
        Command::Bookmarks,
        Command::DeleteBookmark("https://radio.example/live".to_string()),
        Command::ClearBookmarks,
        Command::ResetKeys,
        Command::SetKey("next=j".to_string()),
        Command::Shuffle,
        Command::StopAfterCurrent,
        Command::ManualAdvance,
        Command::AlwaysOnTop,
        Command::TimeDisplay,
        Command::Autoscroll,
        Command::Volume(0),
        Command::Volume(42),
        Command::Volume(100),
        Command::Balance(0),
        Command::Balance(50),
        Command::Balance(100),
        Command::Seek(0),
        Command::Seek(42),
        Command::SeekBack,
        Command::SeekForward,
        Command::FadeOut(1),
        Command::FadeOut(10),
        Command::Visualizer(VisualizerMode::Spectrum),
        Command::Visualizer(VisualizerMode::Scope),
        Command::Visualizer(VisualizerMode::Off),
        Command::PlayUrl("https://example.com/live.mp3?token=a&format=%20raw".to_string()),
        Command::Bookmark("https://radio.example/live".to_string()),
        Command::OpenList("Morning Drive".to_string()),
        Command::PlayList("Morning Drive".to_string()),
        Command::AddToList("Morning Drive".to_string()),
        Command::AddCurrentToList("Morning Drive".to_string()),
        Command::AddAllToList("Morning Drive".to_string()),
        Command::AddAlbumToList("Morning Drive".to_string()),
        Command::AddArtistToList("Morning Drive".to_string()),
        Command::AddListToList("Morning Drive".to_string()),
        Command::AddGroupToList("Morning Drive".to_string()),
        Command::RenameList("Evening Drive".to_string()),
        Command::Search("echo".to_string()),
        Command::CatalogSearch("catalog hit".to_string()),
        Command::ClearSearch,
        Command::SaveList,
        Command::SaveListAs("Morning Drive".to_string()),
        Command::ExportList("/tmp/my list.txt".to_string()),
        Command::ImportList("/tmp/other list.txt".to_string()),
        Command::SavePreset,
        Command::SavePresetAs("My Studio".to_string()),
        Command::RemoveSelected,
        Command::PlayAlbum,
        Command::PlayArtist,
        Command::PlayGroup,
        Command::PlayNext,
        Command::RemoveAll,
        Command::RemoveDuplicates,
        Command::Crop,
        Command::EqProcessing,
        Command::EqAuto,
        Command::EqPreamp(-12),
        Command::EqPreamp(0),
        Command::EqPreamp(12),
        Command::EqBand(0, -12),
        Command::EqBand(3, -4),
        Command::EqBand(9, 12),
        Command::DeletePreset("My Studio".to_string()),
        Command::EqPreset("Full Bass & Treble".to_string()),
        Command::EqBands(-12),
        Command::EqBands(0),
        Command::EqBands(3),
        Command::EqBands(12),
        Command::RenamePreset("Fuzz Supreme".to_string()),
        Command::ReverseBrowse,
        Command::RandomizeBrowse,
        Command::MoveRowUp,
        Command::MoveRowDown,
        Command::MoveRowToTop,
        Command::MoveRowToBottom,
        Command::MoveListUp,
        Command::MoveListDown,
        Command::MoveListToTop,
        Command::MoveListToBottom,
        Command::DeleteList,
        Command::MoveSelectionUp,
        Command::MoveSelectionDown,
        Command::SelectRow(1),
        Command::SelectRow(12),
        Command::OpenSelected,
        Command::OpenBrowseContext,
        Command::Dismiss,
        Command::ScrollTop,
        Command::ScrollBottom,
        Command::ScrollPageUp,
        Command::ScrollPageDown,
        Command::VolumeUp,
        Command::VolumeDown,
        Command::BalanceLeft,
        Command::BalanceRight,
        Command::View(ViewName::AllSongs),
        Command::View(ViewName::AllAlbums),
        Command::View(ViewName::RecentlyAdded),
        Command::View(ViewName::RecentlyPlayed),
        Command::View(ViewName::Playlists),
        Command::View(ViewName::Genres),
        Command::View(ViewName::Years),
        Command::View(ViewName::Composers),
    ];
    for command in commands {
        assert_eq!(
            parse_line(&command.line()),
            Ok(command.clone()),
            "{command:?}"
        );
    }
}

#[test]
fn each_command_maps_to_its_player_message() {
    assert!(matches!(command_message(Command::Play), Message::Play));
    assert!(matches!(command_message(Command::Pause), Message::Pause));
    assert!(matches!(command_message(Command::Stop), Message::Stop));
    assert!(matches!(
        command_message(Command::FadeStop),
        Message::FadeOutAndStop
    ));
    assert!(matches!(
        command_message(Command::Quit),
        Message::CloseWindow
    ));
    assert!(matches!(command_message(Command::Next), Message::NextTrack));
    assert!(matches!(
        command_message(Command::Previous),
        Message::PreviousTrack
    ));
    assert!(matches!(
        command_message(Command::NextAlbum),
        Message::NextAlbum
    ));
    assert!(matches!(
        command_message(Command::PreviousAlbum),
        Message::PreviousAlbum
    ));
    assert!(matches!(
        command_message(Command::FirstTrack),
        Message::FirstTrack
    ));
    assert!(matches!(
        command_message(Command::LastTrack),
        Message::LastTrack
    ));
    assert!(matches!(
        command_message(Command::BackTen),
        Message::JumpTracksBack
    ));
    assert!(matches!(
        command_message(Command::ForwardTen),
        Message::JumpTracksForward
    ));
    assert!(matches!(command_message(Command::Back), Message::Back));
    assert!(matches!(
        command_message(Command::ReloadLibrary),
        Message::ReloadLibrary
    ));
    assert!(matches!(
        command_message(Command::ClearCache),
        Message::ClearCache
    ));
    assert!(matches!(
        command_message(Command::Shade),
        Message::SetWindowShade(true)
    ));
    assert!(matches!(
        command_message(Command::Unshade),
        Message::SetWindowShade(false)
    ));
    assert!(matches!(
        command_message(Command::PlaylistWindow),
        Message::TogglePlaylistWindow
    ));
    assert!(matches!(
        command_message(Command::PlaylistWindowShade),
        Message::SetPlaylistWindowShade(true)
    ));
    assert!(matches!(
        command_message(Command::PlaylistWindowUnshade),
        Message::SetPlaylistWindowShade(false)
    ));
    assert!(matches!(
        command_message(Command::VisualizationWindow),
        Message::ToggleVisualizationWindow
    ));
    assert!(matches!(
        command_message(Command::VisualizationFullscreen),
        Message::SetVisualizationFullscreen(true)
    ));
    assert!(matches!(
        command_message(Command::VisualizationWindowed),
        Message::SetVisualizationFullscreen(false)
    ));
    assert!(matches!(
        command_message(Command::EqualizerPanel),
        Message::ToggleEqualizerPanel
    ));
    assert!(matches!(
        command_message(Command::LibraryPanel),
        Message::ToggleLibraryPanel
    ));
    assert!(matches!(
        command_message(Command::OptionsMenu),
        Message::ToggleOptions
    ));
    assert!(matches!(
        command_message(Command::SortMenu),
        Message::ToggleSortMenu
    ));
    assert!(matches!(
        command_message(Command::Sort(SortField::Artist)),
        Message::SortFieldRemote(UiSortField::Artist, UiSortOrder::Ascending)
    ));
    assert!(matches!(
        command_message(Command::SortDescending(SortField::Year)),
        Message::SortFieldRemote(UiSortField::Year, UiSortOrder::Descending)
    ));
    assert!(matches!(
        command_message(Command::FileInfo),
        Message::ToggleFileInfo
    ));
    let note = "Great take".to_string();
    match command_message(Command::SetNote(note.clone())) {
        Message::SetNoteRemote(selected) => assert_eq!(selected, note),
        other => panic!("set-note mapped to {other:?}"),
    }
    assert!(matches!(
        command_message(Command::ClearNote),
        Message::ClearNoteRemote
    ));
    let format = "%a - %t".to_string();
    match command_message(Command::SetTitleFormat(format.clone())) {
        Message::SetTitleFormatRemote(selected) => assert_eq!(selected, format),
        other => panic!("set-title-format mapped to {other:?}"),
    }
    assert!(matches!(
        command_message(Command::ClearTitleFormat),
        Message::ClearTitleFormatRemote
    ));
    let skin = "/packs/classic.wsz".to_string();
    match command_message(Command::SetSkin(skin.clone())) {
        Message::SetSkinRemote(selected) => assert_eq!(selected, skin),
        other => panic!("set-skin mapped to {other:?}"),
    }
    assert!(matches!(
        command_message(Command::ClearSkin),
        Message::ClearSkinRemote
    ));
    let device = "Headphones".to_string();
    match command_message(Command::SetOutputDevice(device.clone())) {
        Message::SetOutputDeviceRemote(selected) => assert_eq!(selected, device),
        other => panic!("set-output-device mapped to {other:?}"),
    }
    assert!(matches!(
        command_message(Command::ClearOutputDevice),
        Message::SetOutputDeviceRemote(ref name) if name.is_empty()
    ));
    assert!(matches!(
        command_message(Command::Preferences),
        Message::TogglePreferences
    ));
    assert!(matches!(
        command_message(Command::SignOut),
        Message::SignOutRemote
    ));
    assert!(matches!(
        command_message(Command::JumpTime),
        Message::ToggleJumpTime
    ));
    assert!(matches!(
        command_message(Command::JumpFile),
        Message::ToggleJumpFile
    ));
    assert!(matches!(
        command_message(Command::About),
        Message::ToggleAbout
    ));
    assert!(matches!(
        command_message(Command::Bookmarks),
        Message::ToggleBookmarks
    ));
    let url = "https://radio.example/live".to_string();
    match command_message(Command::DeleteBookmark(url.clone())) {
        Message::DeleteBookmarkRemote(selected) => assert_eq!(selected, url),
        other => panic!("delete-bookmark mapped to {other:?}"),
    }
    assert!(matches!(
        command_message(Command::ClearBookmarks),
        Message::ClearBookmarksRemote
    ));
    assert!(matches!(
        command_message(Command::ResetKeys),
        Message::ResetKeysRemote
    ));
    let pair = "next=j".to_string();
    match command_message(Command::SetKey(pair.clone())) {
        Message::SetKeyRemote(selected) => assert_eq!(selected, pair),
        other => panic!("set-key mapped to {other:?}"),
    }
    assert!(matches!(
        command_message(Command::Repeat),
        Message::ToggleRepeat
    ));
    assert!(matches!(
        command_message(Command::Shuffle),
        Message::ToggleShuffle
    ));
    assert!(matches!(
        command_message(Command::StopAfterCurrent),
        Message::ToggleStopAfterCurrent
    ));
    assert!(matches!(
        command_message(Command::ManualAdvance),
        Message::ToggleManualAdvance
    ));
    assert!(matches!(
        command_message(Command::AlwaysOnTop),
        Message::ToggleAlwaysOnTop
    ));
    assert!(matches!(
        command_message(Command::TimeDisplay),
        Message::ToggleTimeDisplay
    ));
    assert!(matches!(
        command_message(Command::Autoscroll),
        Message::ToggleAutoscroll
    ));
    match command_message(Command::Volume(25)) {
        Message::SetVolume(volume) => assert_eq!(volume, 0.25),
        other => panic!("volume mapped to {other:?}"),
    }
    for (level, expected) in [(0, -1.0), (50, 0.0), (100, 1.0)] {
        match command_message(Command::Balance(level)) {
            Message::BalanceChange(balance) => assert_eq!(balance, expected),
            other => panic!("balance mapped to {other:?}"),
        }
    }
    match command_message(Command::Seek(42)) {
        Message::RemoteSeek(seconds) => assert_eq!(seconds, 42),
        other => panic!("seek mapped to {other:?}"),
    }
    assert!(matches!(
        command_message(Command::SeekBack),
        Message::SeekBackward
    ));
    assert!(matches!(
        command_message(Command::SeekForward),
        Message::SeekForward
    ));
    match command_message(Command::FadeOut(3)) {
        Message::RemoteFadeOut(seconds) => assert_eq!(seconds, 3),
        other => panic!("fade-out mapped to {other:?}"),
    }
    for mode in [
        VisualizerMode::Spectrum,
        VisualizerMode::Scope,
        VisualizerMode::Off,
    ] {
        assert!(
            matches!(command_message(Command::Visualizer(mode)), Message::SetVisualizerMode(selected) if selected == mode),
            "{mode:?}"
        );
    }
    let url = "https://example.com/live.mp3".to_string();
    match command_message(Command::PlayUrl(url.clone())) {
        Message::PlayUrlRemote(selected) => assert_eq!(selected, url),
        other => panic!("play-url mapped to {other:?}"),
    }
    let url = "https://radio.example/live".to_string();
    match command_message(Command::Bookmark(url.clone())) {
        Message::BookmarkStreamUrl(selected) => assert_eq!(selected, url),
        other => panic!("bookmark mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match command_message(Command::OpenList(name.clone())) {
        Message::OpenSavedList(selected) => assert_eq!(selected, name),
        other => panic!("open-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match command_message(Command::PlayList(name.clone())) {
        Message::PlaySavedList(selected) => assert_eq!(selected, name),
        other => panic!("play-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match command_message(Command::AddToList(name.clone())) {
        Message::AddSelectedToList(selected) => assert_eq!(selected, name),
        other => panic!("add-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match command_message(Command::AddCurrentToList(name.clone())) {
        Message::AddCurrentToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-current-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match command_message(Command::AddAllToList(name.clone())) {
        Message::AddAllToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-all-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match command_message(Command::AddAlbumToList(name.clone())) {
        Message::AddAlbumToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-album-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match command_message(Command::AddArtistToList(name.clone())) {
        Message::AddArtistToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-artist-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match command_message(Command::AddListToList(name.clone())) {
        Message::AddListToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-list-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match command_message(Command::AddGroupToList(name.clone())) {
        Message::AddGroupToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-group-to-list mapped to {other:?}"),
    }
    let name = "Evening Drive".to_string();
    match command_message(Command::RenameList(name.clone())) {
        Message::RenameSelectedSavedListTo(selected) => assert_eq!(selected, name),
        other => panic!("rename-list mapped to {other:?}"),
    }
    match command_message(Command::Search("echo".to_string())) {
        Message::SearchRemote(query) => assert_eq!(query, "echo"),
        other => panic!("search mapped to {other:?}"),
    }
    match command_message(Command::CatalogSearch("catalog hit".to_string())) {
        Message::CatalogSearchRemote(query) => assert_eq!(query, "catalog hit"),
        other => panic!("catalog-search mapped to {other:?}"),
    }
    assert!(matches!(
        command_message(Command::ClearSearch),
        Message::ClearSearch
    ));
    assert!(matches!(
        command_message(Command::SaveList),
        Message::ToggleSaveList
    ));
    let name = "Morning Drive".to_string();
    match command_message(Command::SaveListAs(name.clone())) {
        Message::SaveListAsRemote(selected) => assert_eq!(selected, name),
        other => panic!("save-list-as mapped to {other:?}"),
    }
    let path = "/tmp/my list.txt".to_string();
    match command_message(Command::ExportList(path.clone())) {
        Message::ExportListRemote(selected) => assert_eq!(selected, path),
        other => panic!("export-list mapped to {other:?}"),
    }
    let path = "/tmp/other list.txt".to_string();
    match command_message(Command::ImportList(path.clone())) {
        Message::ImportListRemote(selected) => assert_eq!(selected, path),
        other => panic!("import-list mapped to {other:?}"),
    }
    assert!(matches!(
        command_message(Command::SavePreset),
        Message::ToggleSavePreset
    ));
    let name = "My Studio".to_string();
    match command_message(Command::SavePresetAs(name.clone())) {
        Message::SavePresetAsRemote(selected) => assert_eq!(selected, name),
        other => panic!("save-preset-as mapped to {other:?}"),
    }
    assert!(matches!(
        command_message(Command::RemoveSelected),
        Message::RemoveSelectedBrowse
    ));
    assert!(matches!(
        command_message(Command::PlayAlbum),
        Message::PlayAlbumSelected
    ));
    assert!(matches!(
        command_message(Command::PlayArtist),
        Message::PlayArtistSelected
    ));
    assert!(matches!(
        command_message(Command::PlayGroup),
        Message::PlayGroupSelected
    ));
    assert!(matches!(
        command_message(Command::PlayNext),
        Message::PlayNextSelected
    ));
    assert!(matches!(
        command_message(Command::RemoveAll),
        Message::RemoveAllBrowse
    ));
    assert!(matches!(
        command_message(Command::RemoveDuplicates),
        Message::RemoveDuplicatesBrowse
    ));
    assert!(matches!(
        command_message(Command::Crop),
        Message::CropBrowse
    ));
    assert!(matches!(
        command_message(Command::EqProcessing),
        Message::ToggleEqualizer
    ));
    assert!(matches!(
        command_message(Command::EqAuto),
        Message::ToggleEqAuto
    ));
    match command_message(Command::EqPreamp(-3)) {
        Message::EqPreampRemote(gain) => assert_eq!(gain, -3.0),
        other => panic!("eq-preamp mapped to {other:?}"),
    }
    match command_message(Command::EqBand(3, -4)) {
        Message::EqBandRemote(band, gain) => {
            assert_eq!(band, 3);
            assert_eq!(gain, -4.0);
        }
        other => panic!("eq-band mapped to {other:?}"),
    }
    match command_message(Command::DeletePreset("My Studio".to_string())) {
        Message::DeleteNamedPreset(name) => assert_eq!(name, "My Studio"),
        other => panic!("delete-preset mapped to {other:?}"),
    }
    match command_message(Command::EqPreset("Full Bass & Treble".to_string())) {
        Message::ApplyNamedEqPreset(name) => assert_eq!(name, "Full Bass & Treble"),
        other => panic!("eq-preset mapped to {other:?}"),
    }
    match command_message(Command::EqBands(3)) {
        Message::EqBandsSetAll(gain) => assert_eq!(gain, 3.0),
        other => panic!("eq-bands mapped to {other:?}"),
    }
    match command_message(Command::RenamePreset("Fuzz Supreme".to_string())) {
        Message::RenameAppliedPreset(name) => assert_eq!(name, "Fuzz Supreme"),
        other => panic!("rename-preset mapped to {other:?}"),
    }
    assert!(matches!(
        command_message(Command::ReverseBrowse),
        Message::ReverseBrowse
    ));
    assert!(matches!(
        command_message(Command::RandomizeBrowse),
        Message::RandomizeBrowse
    ));
    assert!(matches!(
        command_message(Command::MoveRowUp),
        Message::MoveSelectedRowUp
    ));
    assert!(matches!(
        command_message(Command::MoveRowDown),
        Message::MoveSelectedRowDown
    ));
    assert!(matches!(
        command_message(Command::MoveRowToTop),
        Message::MoveSelectedRowToTop
    ));
    assert!(matches!(
        command_message(Command::MoveRowToBottom),
        Message::MoveSelectedRowToBottom
    ));
    assert!(matches!(
        command_message(Command::MoveListUp),
        Message::MoveSelectedSavedListUp
    ));
    assert!(matches!(
        command_message(Command::MoveListDown),
        Message::MoveSelectedSavedListDown
    ));
    assert!(matches!(
        command_message(Command::MoveListToTop),
        Message::MoveSelectedSavedListToTop
    ));
    assert!(matches!(
        command_message(Command::MoveListToBottom),
        Message::MoveSelectedSavedListToBottom
    ));
    assert!(matches!(
        command_message(Command::DeleteList),
        Message::DeleteSelectedSavedList
    ));
    assert!(matches!(
        command_message(Command::MoveSelectionUp),
        Message::MoveBrowseSelectionUp
    ));
    assert!(matches!(
        command_message(Command::MoveSelectionDown),
        Message::MoveBrowseSelectionDown
    ));
    assert!(matches!(
        command_message(Command::SelectRow(3)),
        Message::SelectRowRemote(3)
    ));
    assert!(matches!(
        command_message(Command::OpenSelected),
        Message::OpenSelected
    ));
    assert!(matches!(
        command_message(Command::OpenBrowseContext),
        Message::OpenBrowseContext
    ));
    assert!(matches!(
        command_message(Command::Dismiss),
        Message::EscapePressed
    ));
    assert!(matches!(
        command_message(Command::ScrollTop),
        Message::ScrollBrowseToTop
    ));
    assert!(matches!(
        command_message(Command::ScrollBottom),
        Message::ScrollBrowseToBottom
    ));
    assert!(matches!(
        command_message(Command::ScrollPageUp),
        Message::ScrollBrowsePageUp
    ));
    assert!(matches!(
        command_message(Command::ScrollPageDown),
        Message::ScrollBrowsePageDown
    ));
    assert!(matches!(
        command_message(Command::VolumeUp),
        Message::VolumeUp
    ));
    assert!(matches!(
        command_message(Command::VolumeDown),
        Message::VolumeDown
    ));
    assert!(matches!(
        command_message(Command::BalanceLeft),
        Message::BalanceLeft
    ));
    assert!(matches!(
        command_message(Command::BalanceRight),
        Message::BalanceRight
    ));
    assert!(matches!(
        command_message(Command::View(ViewName::AllSongs)),
        Message::ShowAllSongs
    ));
    assert!(matches!(
        command_message(Command::View(ViewName::AllAlbums)),
        Message::ShowAllAlbums
    ));
    assert!(matches!(
        command_message(Command::View(ViewName::RecentlyAdded)),
        Message::ShowRecentlyAdded
    ));
    assert!(matches!(
        command_message(Command::View(ViewName::RecentlyPlayed)),
        Message::ShowRecentlyPlayed
    ));
    assert!(matches!(
        command_message(Command::View(ViewName::Playlists)),
        Message::ShowPlaylists
    ));
    assert!(matches!(
        command_message(Command::View(ViewName::Genres)),
        Message::ShowGenres
    ));
    assert!(matches!(
        command_message(Command::View(ViewName::Years)),
        Message::ShowYears
    ));
    assert!(matches!(
        command_message(Command::View(ViewName::Composers)),
        Message::ShowComposers
    ));
    // The read-only query is the one command with no action message: it is
    // answered through its reply channel, and `is_query` names exactly it.
    assert!(Command::NowPlaying.message().is_none());
    assert!(Command::NowPlaying.is_query());
    assert!(!Command::Play.is_query());
    assert!(!Command::Quit.is_query());
    assert!(!Command::View(ViewName::Composers).is_query());
}
