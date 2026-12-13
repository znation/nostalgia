//! Pins the command inventory in both directions: each command's wire
//! line parsing back to it, and each command's player message.

use super::*;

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
        Command::JumpTime,
        Command::JumpFile,
        Command::About,
        Command::Bookmarks,
        Command::DeleteBookmark("https://radio.example/live".to_string()),
        Command::ClearBookmarks,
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
    assert!(matches!(Command::Play.message(), Message::Play));
    assert!(matches!(Command::Pause.message(), Message::Pause));
    assert!(matches!(Command::Stop.message(), Message::Stop));
    assert!(matches!(
        Command::FadeStop.message(),
        Message::FadeOutAndStop
    ));
    assert!(matches!(Command::Quit.message(), Message::CloseWindow));
    assert!(matches!(Command::Next.message(), Message::NextTrack));
    assert!(matches!(
        Command::Previous.message(),
        Message::PreviousTrack
    ));
    assert!(matches!(Command::NextAlbum.message(), Message::NextAlbum));
    assert!(matches!(
        Command::PreviousAlbum.message(),
        Message::PreviousAlbum
    ));
    assert!(matches!(Command::FirstTrack.message(), Message::FirstTrack));
    assert!(matches!(Command::LastTrack.message(), Message::LastTrack));
    assert!(matches!(
        Command::BackTen.message(),
        Message::JumpTracksBack
    ));
    assert!(matches!(
        Command::ForwardTen.message(),
        Message::JumpTracksForward
    ));
    assert!(matches!(Command::Back.message(), Message::Back));
    assert!(matches!(
        Command::ReloadLibrary.message(),
        Message::ReloadLibrary
    ));
    assert!(matches!(
        Command::Shade.message(),
        Message::SetWindowShade(true)
    ));
    assert!(matches!(
        Command::Unshade.message(),
        Message::SetWindowShade(false)
    ));
    assert!(matches!(
        Command::PlaylistWindow.message(),
        Message::TogglePlaylistWindow
    ));
    assert!(matches!(
        Command::PlaylistWindowShade.message(),
        Message::SetPlaylistWindowShade(true)
    ));
    assert!(matches!(
        Command::PlaylistWindowUnshade.message(),
        Message::SetPlaylistWindowShade(false)
    ));
    assert!(matches!(
        Command::VisualizationWindow.message(),
        Message::ToggleVisualizationWindow
    ));
    assert!(matches!(
        Command::VisualizationFullscreen.message(),
        Message::SetVisualizationFullscreen(true)
    ));
    assert!(matches!(
        Command::VisualizationWindowed.message(),
        Message::SetVisualizationFullscreen(false)
    ));
    assert!(matches!(
        Command::EqualizerPanel.message(),
        Message::ToggleEqualizerPanel
    ));
    assert!(matches!(
        Command::LibraryPanel.message(),
        Message::ToggleLibraryPanel
    ));
    assert!(matches!(
        Command::OptionsMenu.message(),
        Message::ToggleOptions
    ));
    assert!(matches!(
        Command::SortMenu.message(),
        Message::ToggleSortMenu
    ));
    assert!(matches!(
        Command::Sort(SortField::Artist).message(),
        Message::SortFieldRemote(UiSortField::Artist, UiSortOrder::Ascending)
    ));
    assert!(matches!(
        Command::SortDescending(SortField::Year).message(),
        Message::SortFieldRemote(UiSortField::Year, UiSortOrder::Descending)
    ));
    assert!(matches!(
        Command::FileInfo.message(),
        Message::ToggleFileInfo
    ));
    let note = "Great take".to_string();
    match Command::SetNote(note.clone()).message() {
        Message::SetNoteRemote(selected) => assert_eq!(selected, note),
        other => panic!("set-note mapped to {other:?}"),
    }
    assert!(matches!(
        Command::ClearNote.message(),
        Message::ClearNoteRemote
    ));
    let format = "%a - %t".to_string();
    match Command::SetTitleFormat(format.clone()).message() {
        Message::SetTitleFormatRemote(selected) => assert_eq!(selected, format),
        other => panic!("set-title-format mapped to {other:?}"),
    }
    assert!(matches!(
        Command::ClearTitleFormat.message(),
        Message::ClearTitleFormatRemote
    ));
    let skin = "/packs/classic.wsz".to_string();
    match Command::SetSkin(skin.clone()).message() {
        Message::SetSkinRemote(selected) => assert_eq!(selected, skin),
        other => panic!("set-skin mapped to {other:?}"),
    }
    assert!(matches!(
        Command::ClearSkin.message(),
        Message::ClearSkinRemote
    ));
    let device = "Headphones".to_string();
    match Command::SetOutputDevice(device.clone()).message() {
        Message::SetOutputDeviceRemote(selected) => assert_eq!(selected, device),
        other => panic!("set-output-device mapped to {other:?}"),
    }
    assert!(matches!(
        Command::ClearOutputDevice.message(),
        Message::SetOutputDeviceRemote(ref name) if name.is_empty()
    ));
    assert!(matches!(
        Command::Preferences.message(),
        Message::TogglePreferences
    ));
    assert!(matches!(
        Command::JumpTime.message(),
        Message::ToggleJumpTime
    ));
    assert!(matches!(
        Command::JumpFile.message(),
        Message::ToggleJumpFile
    ));
    assert!(matches!(Command::About.message(), Message::ToggleAbout));
    assert!(matches!(
        Command::Bookmarks.message(),
        Message::ToggleBookmarks
    ));
    let url = "https://radio.example/live".to_string();
    match Command::DeleteBookmark(url.clone()).message() {
        Message::DeleteBookmarkRemote(selected) => assert_eq!(selected, url),
        other => panic!("delete-bookmark mapped to {other:?}"),
    }
    assert!(matches!(
        Command::ClearBookmarks.message(),
        Message::ClearBookmarksRemote
    ));
    assert!(matches!(Command::Repeat.message(), Message::ToggleRepeat));
    assert!(matches!(Command::Shuffle.message(), Message::ToggleShuffle));
    assert!(matches!(
        Command::StopAfterCurrent.message(),
        Message::ToggleStopAfterCurrent
    ));
    assert!(matches!(
        Command::ManualAdvance.message(),
        Message::ToggleManualAdvance
    ));
    assert!(matches!(
        Command::AlwaysOnTop.message(),
        Message::ToggleAlwaysOnTop
    ));
    assert!(matches!(
        Command::TimeDisplay.message(),
        Message::ToggleTimeDisplay
    ));
    assert!(matches!(
        Command::Autoscroll.message(),
        Message::ToggleAutoscroll
    ));
    match Command::Volume(25).message() {
        Message::VolumeChange(volume) => assert_eq!(volume, 0.25),
        other => panic!("volume mapped to {other:?}"),
    }
    for (level, expected) in [(0, -1.0), (50, 0.0), (100, 1.0)] {
        match Command::Balance(level).message() {
            Message::BalanceChange(balance) => assert_eq!(balance, expected),
            other => panic!("balance mapped to {other:?}"),
        }
    }
    match Command::Seek(42).message() {
        Message::RemoteSeek(seconds) => assert_eq!(seconds, 42),
        other => panic!("seek mapped to {other:?}"),
    }
    assert!(matches!(Command::SeekBack.message(), Message::SeekBackward));
    assert!(matches!(
        Command::SeekForward.message(),
        Message::SeekForward
    ));
    match Command::FadeOut(3).message() {
        Message::RemoteFadeOut(seconds) => assert_eq!(seconds, 3),
        other => panic!("fade-out mapped to {other:?}"),
    }
    for mode in [
        VisualizerMode::Spectrum,
        VisualizerMode::Scope,
        VisualizerMode::Off,
    ] {
        assert!(
            matches!(Command::Visualizer(mode).message(), Message::SetVisualizerMode(selected) if selected == mode),
            "{mode:?}"
        );
    }
    let url = "https://example.com/live.mp3".to_string();
    match Command::PlayUrl(url.clone()).message() {
        Message::PlayUrlRemote(selected) => assert_eq!(selected, url),
        other => panic!("play-url mapped to {other:?}"),
    }
    let url = "https://radio.example/live".to_string();
    match Command::Bookmark(url.clone()).message() {
        Message::BookmarkStreamUrl(selected) => assert_eq!(selected, url),
        other => panic!("bookmark mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::OpenList(name.clone()).message() {
        Message::OpenSavedList(selected) => assert_eq!(selected, name),
        other => panic!("open-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::PlayList(name.clone()).message() {
        Message::PlaySavedList(selected) => assert_eq!(selected, name),
        other => panic!("play-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::AddToList(name.clone()).message() {
        Message::AddSelectedToList(selected) => assert_eq!(selected, name),
        other => panic!("add-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::AddCurrentToList(name.clone()).message() {
        Message::AddCurrentToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-current-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::AddAllToList(name.clone()).message() {
        Message::AddAllToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-all-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::AddAlbumToList(name.clone()).message() {
        Message::AddAlbumToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-album-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::AddArtistToList(name.clone()).message() {
        Message::AddArtistToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-artist-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::AddListToList(name.clone()).message() {
        Message::AddListToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-list-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::AddGroupToList(name.clone()).message() {
        Message::AddGroupToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-group-to-list mapped to {other:?}"),
    }
    let name = "Evening Drive".to_string();
    match Command::RenameList(name.clone()).message() {
        Message::RenameSelectedSavedListTo(selected) => assert_eq!(selected, name),
        other => panic!("rename-list mapped to {other:?}"),
    }
    match Command::Search("echo".to_string()).message() {
        Message::SearchRemote(query) => assert_eq!(query, "echo"),
        other => panic!("search mapped to {other:?}"),
    }
    match Command::CatalogSearch("catalog hit".to_string()).message() {
        Message::CatalogSearchRemote(query) => assert_eq!(query, "catalog hit"),
        other => panic!("catalog-search mapped to {other:?}"),
    }
    assert!(matches!(
        Command::ClearSearch.message(),
        Message::ClearSearch
    ));
    assert!(matches!(
        Command::SaveList.message(),
        Message::ToggleSaveList
    ));
    let name = "Morning Drive".to_string();
    match Command::SaveListAs(name.clone()).message() {
        Message::SaveListAsRemote(selected) => assert_eq!(selected, name),
        other => panic!("save-list-as mapped to {other:?}"),
    }
    assert!(matches!(
        Command::SavePreset.message(),
        Message::ToggleSavePreset
    ));
    let name = "My Studio".to_string();
    match Command::SavePresetAs(name.clone()).message() {
        Message::SavePresetAsRemote(selected) => assert_eq!(selected, name),
        other => panic!("save-preset-as mapped to {other:?}"),
    }
    assert!(matches!(
        Command::RemoveSelected.message(),
        Message::RemoveSelectedBrowse
    ));
    assert!(matches!(
        Command::PlayAlbum.message(),
        Message::PlayAlbumSelected
    ));
    assert!(matches!(
        Command::PlayArtist.message(),
        Message::PlayArtistSelected
    ));
    assert!(matches!(
        Command::PlayGroup.message(),
        Message::PlayGroupSelected
    ));
    assert!(matches!(
        Command::PlayNext.message(),
        Message::PlayNextSelected
    ));
    assert!(matches!(
        Command::RemoveAll.message(),
        Message::RemoveAllBrowse
    ));
    assert!(matches!(
        Command::RemoveDuplicates.message(),
        Message::RemoveDuplicatesBrowse
    ));
    assert!(matches!(Command::Crop.message(), Message::CropBrowse));
    assert!(matches!(
        Command::EqProcessing.message(),
        Message::ToggleEqualizer
    ));
    assert!(matches!(Command::EqAuto.message(), Message::ToggleEqAuto));
    match Command::EqPreamp(-3).message() {
        Message::EqPreampRemote(gain) => assert_eq!(gain, -3.0),
        other => panic!("eq-preamp mapped to {other:?}"),
    }
    match Command::EqBand(3, -4).message() {
        Message::EqBandRemote(band, gain) => {
            assert_eq!(band, 3);
            assert_eq!(gain, -4.0);
        }
        other => panic!("eq-band mapped to {other:?}"),
    }
    match Command::DeletePreset("My Studio".to_string()).message() {
        Message::DeleteNamedPreset(name) => assert_eq!(name, "My Studio"),
        other => panic!("delete-preset mapped to {other:?}"),
    }
    match Command::EqPreset("Full Bass & Treble".to_string()).message() {
        Message::ApplyNamedEqPreset(name) => assert_eq!(name, "Full Bass & Treble"),
        other => panic!("eq-preset mapped to {other:?}"),
    }
    match Command::EqBands(3).message() {
        Message::EqBandsSetAll(gain) => assert_eq!(gain, 3.0),
        other => panic!("eq-bands mapped to {other:?}"),
    }
    match Command::RenamePreset("Fuzz Supreme".to_string()).message() {
        Message::RenameAppliedPreset(name) => assert_eq!(name, "Fuzz Supreme"),
        other => panic!("rename-preset mapped to {other:?}"),
    }
    assert!(matches!(
        Command::ReverseBrowse.message(),
        Message::ReverseBrowse
    ));
    assert!(matches!(
        Command::RandomizeBrowse.message(),
        Message::RandomizeBrowse
    ));
    assert!(matches!(
        Command::MoveRowUp.message(),
        Message::MoveSelectedRowUp
    ));
    assert!(matches!(
        Command::MoveRowDown.message(),
        Message::MoveSelectedRowDown
    ));
    assert!(matches!(
        Command::MoveRowToTop.message(),
        Message::MoveSelectedRowToTop
    ));
    assert!(matches!(
        Command::MoveRowToBottom.message(),
        Message::MoveSelectedRowToBottom
    ));
    assert!(matches!(
        Command::MoveListUp.message(),
        Message::MoveSelectedSavedListUp
    ));
    assert!(matches!(
        Command::MoveListDown.message(),
        Message::MoveSelectedSavedListDown
    ));
    assert!(matches!(
        Command::MoveListToTop.message(),
        Message::MoveSelectedSavedListToTop
    ));
    assert!(matches!(
        Command::MoveListToBottom.message(),
        Message::MoveSelectedSavedListToBottom
    ));
    assert!(matches!(
        Command::DeleteList.message(),
        Message::DeleteSelectedSavedList
    ));
    assert!(matches!(
        Command::MoveSelectionUp.message(),
        Message::MoveBrowseSelectionUp
    ));
    assert!(matches!(
        Command::MoveSelectionDown.message(),
        Message::MoveBrowseSelectionDown
    ));
    assert!(matches!(
        Command::SelectRow(3).message(),
        Message::SelectRowRemote(3)
    ));
    assert!(matches!(
        Command::OpenSelected.message(),
        Message::OpenSelected
    ));
    assert!(matches!(
        Command::OpenBrowseContext.message(),
        Message::OpenBrowseContext
    ));
    assert!(matches!(Command::Dismiss.message(), Message::EscapePressed));
    assert!(matches!(
        Command::ScrollTop.message(),
        Message::ScrollBrowseToTop
    ));
    assert!(matches!(
        Command::ScrollBottom.message(),
        Message::ScrollBrowseToBottom
    ));
    assert!(matches!(
        Command::ScrollPageUp.message(),
        Message::ScrollBrowsePageUp
    ));
    assert!(matches!(
        Command::ScrollPageDown.message(),
        Message::ScrollBrowsePageDown
    ));
    assert!(matches!(Command::VolumeUp.message(), Message::VolumeUp));
    assert!(matches!(Command::VolumeDown.message(), Message::VolumeDown));
    assert!(matches!(
        Command::BalanceLeft.message(),
        Message::BalanceLeft
    ));
    assert!(matches!(
        Command::BalanceRight.message(),
        Message::BalanceRight
    ));
    assert!(matches!(
        Command::View(ViewName::AllSongs).message(),
        Message::ShowAllSongs
    ));
    assert!(matches!(
        Command::View(ViewName::AllAlbums).message(),
        Message::ShowAllAlbums
    ));
    assert!(matches!(
        Command::View(ViewName::RecentlyAdded).message(),
        Message::ShowRecentlyAdded
    ));
    assert!(matches!(
        Command::View(ViewName::RecentlyPlayed).message(),
        Message::ShowRecentlyPlayed
    ));
    assert!(matches!(
        Command::View(ViewName::Playlists).message(),
        Message::ShowPlaylists
    ));
    assert!(matches!(
        Command::View(ViewName::Genres).message(),
        Message::ShowGenres
    ));
    assert!(matches!(
        Command::View(ViewName::Years).message(),
        Message::ShowYears
    ));
    assert!(matches!(
        Command::View(ViewName::Composers).message(),
        Message::ShowComposers
    ));
}
