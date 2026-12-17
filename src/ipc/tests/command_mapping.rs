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
    assert!(matches!(
        Command::Play
            .message()
            .expect("action commands map to a player message"),
        Message::Play
    ));
    assert!(matches!(
        Command::Pause
            .message()
            .expect("action commands map to a player message"),
        Message::Pause
    ));
    assert!(matches!(
        Command::Stop
            .message()
            .expect("action commands map to a player message"),
        Message::Stop
    ));
    assert!(matches!(
        Command::FadeStop
            .message()
            .expect("action commands map to a player message"),
        Message::FadeOutAndStop
    ));
    assert!(matches!(
        Command::Quit
            .message()
            .expect("action commands map to a player message"),
        Message::CloseWindow
    ));
    assert!(matches!(
        Command::Next
            .message()
            .expect("action commands map to a player message"),
        Message::NextTrack
    ));
    assert!(matches!(
        Command::Previous
            .message()
            .expect("action commands map to a player message"),
        Message::PreviousTrack
    ));
    assert!(matches!(
        Command::NextAlbum
            .message()
            .expect("action commands map to a player message"),
        Message::NextAlbum
    ));
    assert!(matches!(
        Command::PreviousAlbum
            .message()
            .expect("action commands map to a player message"),
        Message::PreviousAlbum
    ));
    assert!(matches!(
        Command::FirstTrack
            .message()
            .expect("action commands map to a player message"),
        Message::FirstTrack
    ));
    assert!(matches!(
        Command::LastTrack
            .message()
            .expect("action commands map to a player message"),
        Message::LastTrack
    ));
    assert!(matches!(
        Command::BackTen
            .message()
            .expect("action commands map to a player message"),
        Message::JumpTracksBack
    ));
    assert!(matches!(
        Command::ForwardTen
            .message()
            .expect("action commands map to a player message"),
        Message::JumpTracksForward
    ));
    assert!(matches!(
        Command::Back
            .message()
            .expect("action commands map to a player message"),
        Message::Back
    ));
    assert!(matches!(
        Command::ReloadLibrary
            .message()
            .expect("action commands map to a player message"),
        Message::ReloadLibrary
    ));
    assert!(matches!(
        Command::ClearCache
            .message()
            .expect("action commands map to a player message"),
        Message::ClearCache
    ));
    assert!(matches!(
        Command::Shade
            .message()
            .expect("action commands map to a player message"),
        Message::SetWindowShade(true)
    ));
    assert!(matches!(
        Command::Unshade
            .message()
            .expect("action commands map to a player message"),
        Message::SetWindowShade(false)
    ));
    assert!(matches!(
        Command::PlaylistWindow
            .message()
            .expect("action commands map to a player message"),
        Message::TogglePlaylistWindow
    ));
    assert!(matches!(
        Command::PlaylistWindowShade
            .message()
            .expect("action commands map to a player message"),
        Message::SetPlaylistWindowShade(true)
    ));
    assert!(matches!(
        Command::PlaylistWindowUnshade
            .message()
            .expect("action commands map to a player message"),
        Message::SetPlaylistWindowShade(false)
    ));
    assert!(matches!(
        Command::VisualizationWindow
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleVisualizationWindow
    ));
    assert!(matches!(
        Command::VisualizationFullscreen
            .message()
            .expect("action commands map to a player message"),
        Message::SetVisualizationFullscreen(true)
    ));
    assert!(matches!(
        Command::VisualizationWindowed
            .message()
            .expect("action commands map to a player message"),
        Message::SetVisualizationFullscreen(false)
    ));
    assert!(matches!(
        Command::EqualizerPanel
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleEqualizerPanel
    ));
    assert!(matches!(
        Command::LibraryPanel
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleLibraryPanel
    ));
    assert!(matches!(
        Command::OptionsMenu
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleOptions
    ));
    assert!(matches!(
        Command::SortMenu
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleSortMenu
    ));
    assert!(matches!(
        Command::Sort(SortField::Artist)
            .message()
            .expect("action commands map to a player message"),
        Message::SortFieldRemote(UiSortField::Artist, UiSortOrder::Ascending)
    ));
    assert!(matches!(
        Command::SortDescending(SortField::Year)
            .message()
            .expect("action commands map to a player message"),
        Message::SortFieldRemote(UiSortField::Year, UiSortOrder::Descending)
    ));
    assert!(matches!(
        Command::FileInfo
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleFileInfo
    ));
    let note = "Great take".to_string();
    match Command::SetNote(note.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::SetNoteRemote(selected) => assert_eq!(selected, note),
        other => panic!("set-note mapped to {other:?}"),
    }
    assert!(matches!(
        Command::ClearNote
            .message()
            .expect("action commands map to a player message"),
        Message::ClearNoteRemote
    ));
    let format = "%a - %t".to_string();
    match Command::SetTitleFormat(format.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::SetTitleFormatRemote(selected) => assert_eq!(selected, format),
        other => panic!("set-title-format mapped to {other:?}"),
    }
    assert!(matches!(
        Command::ClearTitleFormat
            .message()
            .expect("action commands map to a player message"),
        Message::ClearTitleFormatRemote
    ));
    let skin = "/packs/classic.wsz".to_string();
    match Command::SetSkin(skin.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::SetSkinRemote(selected) => assert_eq!(selected, skin),
        other => panic!("set-skin mapped to {other:?}"),
    }
    assert!(matches!(
        Command::ClearSkin
            .message()
            .expect("action commands map to a player message"),
        Message::ClearSkinRemote
    ));
    let device = "Headphones".to_string();
    match Command::SetOutputDevice(device.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::SetOutputDeviceRemote(selected) => assert_eq!(selected, device),
        other => panic!("set-output-device mapped to {other:?}"),
    }
    assert!(matches!(
        Command::ClearOutputDevice.message().expect("action commands map to a player message"),
        Message::SetOutputDeviceRemote(ref name) if name.is_empty()
    ));
    assert!(matches!(
        Command::Preferences
            .message()
            .expect("action commands map to a player message"),
        Message::TogglePreferences
    ));
    assert!(matches!(
        Command::SignOut
            .message()
            .expect("action commands map to a player message"),
        Message::SignOutRemote
    ));
    assert!(matches!(
        Command::JumpTime
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleJumpTime
    ));
    assert!(matches!(
        Command::JumpFile
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleJumpFile
    ));
    assert!(matches!(
        Command::About
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleAbout
    ));
    assert!(matches!(
        Command::Bookmarks
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleBookmarks
    ));
    let url = "https://radio.example/live".to_string();
    match Command::DeleteBookmark(url.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::DeleteBookmarkRemote(selected) => assert_eq!(selected, url),
        other => panic!("delete-bookmark mapped to {other:?}"),
    }
    assert!(matches!(
        Command::ClearBookmarks
            .message()
            .expect("action commands map to a player message"),
        Message::ClearBookmarksRemote
    ));
    assert!(matches!(
        Command::ResetKeys
            .message()
            .expect("action commands map to a player message"),
        Message::ResetKeysRemote
    ));
    assert!(matches!(
        Command::Repeat
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleRepeat
    ));
    assert!(matches!(
        Command::Shuffle
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleShuffle
    ));
    assert!(matches!(
        Command::StopAfterCurrent
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleStopAfterCurrent
    ));
    assert!(matches!(
        Command::ManualAdvance
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleManualAdvance
    ));
    assert!(matches!(
        Command::AlwaysOnTop
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleAlwaysOnTop
    ));
    assert!(matches!(
        Command::TimeDisplay
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleTimeDisplay
    ));
    assert!(matches!(
        Command::Autoscroll
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleAutoscroll
    ));
    match Command::Volume(25)
        .message()
        .expect("action commands map to a player message")
    {
        Message::SetVolume(volume) => assert_eq!(volume, 0.25),
        other => panic!("volume mapped to {other:?}"),
    }
    for (level, expected) in [(0, -1.0), (50, 0.0), (100, 1.0)] {
        match Command::Balance(level)
            .message()
            .expect("action commands map to a player message")
        {
            Message::BalanceChange(balance) => assert_eq!(balance, expected),
            other => panic!("balance mapped to {other:?}"),
        }
    }
    match Command::Seek(42)
        .message()
        .expect("action commands map to a player message")
    {
        Message::RemoteSeek(seconds) => assert_eq!(seconds, 42),
        other => panic!("seek mapped to {other:?}"),
    }
    assert!(matches!(
        Command::SeekBack
            .message()
            .expect("action commands map to a player message"),
        Message::SeekBackward
    ));
    assert!(matches!(
        Command::SeekForward
            .message()
            .expect("action commands map to a player message"),
        Message::SeekForward
    ));
    match Command::FadeOut(3)
        .message()
        .expect("action commands map to a player message")
    {
        Message::RemoteFadeOut(seconds) => assert_eq!(seconds, 3),
        other => panic!("fade-out mapped to {other:?}"),
    }
    for mode in [
        VisualizerMode::Spectrum,
        VisualizerMode::Scope,
        VisualizerMode::Off,
    ] {
        assert!(
            matches!(Command::Visualizer(mode).message().expect("action commands map to a player message"), Message::SetVisualizerMode(selected) if selected == mode),
            "{mode:?}"
        );
    }
    let url = "https://example.com/live.mp3".to_string();
    match Command::PlayUrl(url.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::PlayUrlRemote(selected) => assert_eq!(selected, url),
        other => panic!("play-url mapped to {other:?}"),
    }
    let url = "https://radio.example/live".to_string();
    match Command::Bookmark(url.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::BookmarkStreamUrl(selected) => assert_eq!(selected, url),
        other => panic!("bookmark mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::OpenList(name.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::OpenSavedList(selected) => assert_eq!(selected, name),
        other => panic!("open-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::PlayList(name.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::PlaySavedList(selected) => assert_eq!(selected, name),
        other => panic!("play-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::AddToList(name.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::AddSelectedToList(selected) => assert_eq!(selected, name),
        other => panic!("add-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::AddCurrentToList(name.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::AddCurrentToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-current-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::AddAllToList(name.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::AddAllToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-all-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::AddAlbumToList(name.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::AddAlbumToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-album-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::AddArtistToList(name.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::AddArtistToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-artist-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::AddListToList(name.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::AddListToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-list-to-list mapped to {other:?}"),
    }
    let name = "Morning Drive".to_string();
    match Command::AddGroupToList(name.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::AddGroupToListRemote(selected) => assert_eq!(selected, name),
        other => panic!("add-group-to-list mapped to {other:?}"),
    }
    let name = "Evening Drive".to_string();
    match Command::RenameList(name.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::RenameSelectedSavedListTo(selected) => assert_eq!(selected, name),
        other => panic!("rename-list mapped to {other:?}"),
    }
    match Command::Search("echo".to_string())
        .message()
        .expect("action commands map to a player message")
    {
        Message::SearchRemote(query) => assert_eq!(query, "echo"),
        other => panic!("search mapped to {other:?}"),
    }
    match Command::CatalogSearch("catalog hit".to_string())
        .message()
        .expect("action commands map to a player message")
    {
        Message::CatalogSearchRemote(query) => assert_eq!(query, "catalog hit"),
        other => panic!("catalog-search mapped to {other:?}"),
    }
    assert!(matches!(
        Command::ClearSearch
            .message()
            .expect("action commands map to a player message"),
        Message::ClearSearch
    ));
    assert!(matches!(
        Command::SaveList
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleSaveList
    ));
    let name = "Morning Drive".to_string();
    match Command::SaveListAs(name.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::SaveListAsRemote(selected) => assert_eq!(selected, name),
        other => panic!("save-list-as mapped to {other:?}"),
    }
    assert!(matches!(
        Command::SavePreset
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleSavePreset
    ));
    let name = "My Studio".to_string();
    match Command::SavePresetAs(name.clone())
        .message()
        .expect("action commands map to a player message")
    {
        Message::SavePresetAsRemote(selected) => assert_eq!(selected, name),
        other => panic!("save-preset-as mapped to {other:?}"),
    }
    assert!(matches!(
        Command::RemoveSelected
            .message()
            .expect("action commands map to a player message"),
        Message::RemoveSelectedBrowse
    ));
    assert!(matches!(
        Command::PlayAlbum
            .message()
            .expect("action commands map to a player message"),
        Message::PlayAlbumSelected
    ));
    assert!(matches!(
        Command::PlayArtist
            .message()
            .expect("action commands map to a player message"),
        Message::PlayArtistSelected
    ));
    assert!(matches!(
        Command::PlayGroup
            .message()
            .expect("action commands map to a player message"),
        Message::PlayGroupSelected
    ));
    assert!(matches!(
        Command::PlayNext
            .message()
            .expect("action commands map to a player message"),
        Message::PlayNextSelected
    ));
    assert!(matches!(
        Command::RemoveAll
            .message()
            .expect("action commands map to a player message"),
        Message::RemoveAllBrowse
    ));
    assert!(matches!(
        Command::RemoveDuplicates
            .message()
            .expect("action commands map to a player message"),
        Message::RemoveDuplicatesBrowse
    ));
    assert!(matches!(
        Command::Crop
            .message()
            .expect("action commands map to a player message"),
        Message::CropBrowse
    ));
    assert!(matches!(
        Command::EqProcessing
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleEqualizer
    ));
    assert!(matches!(
        Command::EqAuto
            .message()
            .expect("action commands map to a player message"),
        Message::ToggleEqAuto
    ));
    match Command::EqPreamp(-3)
        .message()
        .expect("action commands map to a player message")
    {
        Message::EqPreampRemote(gain) => assert_eq!(gain, -3.0),
        other => panic!("eq-preamp mapped to {other:?}"),
    }
    match Command::EqBand(3, -4)
        .message()
        .expect("action commands map to a player message")
    {
        Message::EqBandRemote(band, gain) => {
            assert_eq!(band, 3);
            assert_eq!(gain, -4.0);
        }
        other => panic!("eq-band mapped to {other:?}"),
    }
    match Command::DeletePreset("My Studio".to_string())
        .message()
        .expect("action commands map to a player message")
    {
        Message::DeleteNamedPreset(name) => assert_eq!(name, "My Studio"),
        other => panic!("delete-preset mapped to {other:?}"),
    }
    match Command::EqPreset("Full Bass & Treble".to_string())
        .message()
        .expect("action commands map to a player message")
    {
        Message::ApplyNamedEqPreset(name) => assert_eq!(name, "Full Bass & Treble"),
        other => panic!("eq-preset mapped to {other:?}"),
    }
    match Command::EqBands(3)
        .message()
        .expect("action commands map to a player message")
    {
        Message::EqBandsSetAll(gain) => assert_eq!(gain, 3.0),
        other => panic!("eq-bands mapped to {other:?}"),
    }
    match Command::RenamePreset("Fuzz Supreme".to_string())
        .message()
        .expect("action commands map to a player message")
    {
        Message::RenameAppliedPreset(name) => assert_eq!(name, "Fuzz Supreme"),
        other => panic!("rename-preset mapped to {other:?}"),
    }
    assert!(matches!(
        Command::ReverseBrowse
            .message()
            .expect("action commands map to a player message"),
        Message::ReverseBrowse
    ));
    assert!(matches!(
        Command::RandomizeBrowse
            .message()
            .expect("action commands map to a player message"),
        Message::RandomizeBrowse
    ));
    assert!(matches!(
        Command::MoveRowUp
            .message()
            .expect("action commands map to a player message"),
        Message::MoveSelectedRowUp
    ));
    assert!(matches!(
        Command::MoveRowDown
            .message()
            .expect("action commands map to a player message"),
        Message::MoveSelectedRowDown
    ));
    assert!(matches!(
        Command::MoveRowToTop
            .message()
            .expect("action commands map to a player message"),
        Message::MoveSelectedRowToTop
    ));
    assert!(matches!(
        Command::MoveRowToBottom
            .message()
            .expect("action commands map to a player message"),
        Message::MoveSelectedRowToBottom
    ));
    assert!(matches!(
        Command::MoveListUp
            .message()
            .expect("action commands map to a player message"),
        Message::MoveSelectedSavedListUp
    ));
    assert!(matches!(
        Command::MoveListDown
            .message()
            .expect("action commands map to a player message"),
        Message::MoveSelectedSavedListDown
    ));
    assert!(matches!(
        Command::MoveListToTop
            .message()
            .expect("action commands map to a player message"),
        Message::MoveSelectedSavedListToTop
    ));
    assert!(matches!(
        Command::MoveListToBottom
            .message()
            .expect("action commands map to a player message"),
        Message::MoveSelectedSavedListToBottom
    ));
    assert!(matches!(
        Command::DeleteList
            .message()
            .expect("action commands map to a player message"),
        Message::DeleteSelectedSavedList
    ));
    assert!(matches!(
        Command::MoveSelectionUp
            .message()
            .expect("action commands map to a player message"),
        Message::MoveBrowseSelectionUp
    ));
    assert!(matches!(
        Command::MoveSelectionDown
            .message()
            .expect("action commands map to a player message"),
        Message::MoveBrowseSelectionDown
    ));
    assert!(matches!(
        Command::SelectRow(3)
            .message()
            .expect("action commands map to a player message"),
        Message::SelectRowRemote(3)
    ));
    assert!(matches!(
        Command::OpenSelected
            .message()
            .expect("action commands map to a player message"),
        Message::OpenSelected
    ));
    assert!(matches!(
        Command::OpenBrowseContext
            .message()
            .expect("action commands map to a player message"),
        Message::OpenBrowseContext
    ));
    assert!(matches!(
        Command::Dismiss
            .message()
            .expect("action commands map to a player message"),
        Message::EscapePressed
    ));
    assert!(matches!(
        Command::ScrollTop
            .message()
            .expect("action commands map to a player message"),
        Message::ScrollBrowseToTop
    ));
    assert!(matches!(
        Command::ScrollBottom
            .message()
            .expect("action commands map to a player message"),
        Message::ScrollBrowseToBottom
    ));
    assert!(matches!(
        Command::ScrollPageUp
            .message()
            .expect("action commands map to a player message"),
        Message::ScrollBrowsePageUp
    ));
    assert!(matches!(
        Command::ScrollPageDown
            .message()
            .expect("action commands map to a player message"),
        Message::ScrollBrowsePageDown
    ));
    assert!(matches!(
        Command::VolumeUp
            .message()
            .expect("action commands map to a player message"),
        Message::VolumeUp
    ));
    assert!(matches!(
        Command::VolumeDown
            .message()
            .expect("action commands map to a player message"),
        Message::VolumeDown
    ));
    assert!(matches!(
        Command::BalanceLeft
            .message()
            .expect("action commands map to a player message"),
        Message::BalanceLeft
    ));
    assert!(matches!(
        Command::BalanceRight
            .message()
            .expect("action commands map to a player message"),
        Message::BalanceRight
    ));
    assert!(matches!(
        Command::View(ViewName::AllSongs)
            .message()
            .expect("action commands map to a player message"),
        Message::ShowAllSongs
    ));
    assert!(matches!(
        Command::View(ViewName::AllAlbums)
            .message()
            .expect("action commands map to a player message"),
        Message::ShowAllAlbums
    ));
    assert!(matches!(
        Command::View(ViewName::RecentlyAdded)
            .message()
            .expect("action commands map to a player message"),
        Message::ShowRecentlyAdded
    ));
    assert!(matches!(
        Command::View(ViewName::RecentlyPlayed)
            .message()
            .expect("action commands map to a player message"),
        Message::ShowRecentlyPlayed
    ));
    assert!(matches!(
        Command::View(ViewName::Playlists)
            .message()
            .expect("action commands map to a player message"),
        Message::ShowPlaylists
    ));
    assert!(matches!(
        Command::View(ViewName::Genres)
            .message()
            .expect("action commands map to a player message"),
        Message::ShowGenres
    ));
    assert!(matches!(
        Command::View(ViewName::Years)
            .message()
            .expect("action commands map to a player message"),
        Message::ShowYears
    ));
    assert!(matches!(
        Command::View(ViewName::Composers)
            .message()
            .expect("action commands map to a player message"),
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
