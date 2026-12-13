//! Tests for the remote-control protocol, socket path, client transport, and
//! listener transport.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use super::*;
use crate::settings::VisualizerMode;
use crate::ui::Message;
use crate::ui::{SortField as UiSortField, SortOrder as UiSortOrder};

mod connection_io;
mod failure_reports;
mod remainder_commands;
mod socket_path;
mod value_validation;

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

#[test]
fn sort_fields_round_trip_and_refuse_unknown_words() {
    for field in SortField::ALL {
        assert_eq!(
            parse_line(&format!("sort {}", field.key())),
            Ok(Command::Sort(field)),
            "{}",
            field.key()
        );
        assert_eq!(
            parse_line(&format!("sort-desc {}", field.key())),
            Ok(Command::SortDescending(field)),
            "{}",
            field.key()
        );
    }
    for line in ["sort", "sort tempo", "sort-desc tempo", "sort artist desc"] {
        let message = parse_line(line).expect_err(line);
        assert!(!message.is_empty(), "{line:?}");
    }
    for line in ["sort", "sort tempo", "sort-desc tempo", "sort artist desc"] {
        let message = parse_line(line).expect_err(line);
        for word in ["name", "artist", "album", "track", "length", "year"] {
            assert!(message.contains(word), "{line:?}: {message}");
        }
    }
}

#[test]
fn a_view_name_is_one_of_the_eight_roots() {
    for name in ViewName::ALL {
        assert_eq!(
            parse_line(&format!("view {}", name.key())),
            Ok(Command::View(name)),
            "{}",
            name.key()
        );
    }
    for line in ["view", "view songs", "view Genres", "view genres extra"] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
}

#[test]
fn a_trailing_newline_and_surrounding_whitespace_are_ignored() {
    assert_eq!(parse_line("  next\r\n"), Ok(Command::Next));
    assert_eq!(parse_line("volume\t55\n"), Ok(Command::Volume(55)));
}

// `visualization-fullscreen` and `visualization-windowed` take no argument, so
// trailing text is refused by the same extra-argument check as the other
// no-argument window commands.
#[test]
fn visualization_mode_commands_take_no_argument() {
    for (name, command) in [
        ("visualization-fullscreen", Command::VisualizationFullscreen),
        ("visualization-windowed", Command::VisualizationWindowed),
    ] {
        assert_eq!(parse_line(name), Ok(command));
        assert_eq!(
            parse_line(&format!("{name} extra")),
            Err(format!("unexpected argument \"extra\" after \"{name}\"")),
            "{name}"
        );
    }
}

// A URL with a control character is refused at the listener too, not just
// by the CLI client: the socket is reachable by any local process, and the
// acceptance reply echoes the URL. The line carries one command and the URL
// is taken whole, so a control character inside it (rather than in the
// surrounding whitespace `trim` removes) would reach the UI raw; a newline
// would split the line. Leading and trailing whitespace is still trimmed
// from an ordinary URL.
#[test]
fn a_play_url_with_an_embedded_control_character_is_refused() {
    for line in [
        "play-url https://example.com/a\tb",
        "play-url https://example.com/a\rb",
        "play-url https://example.com/a\u{7f}b",
        "play-url https://example.com/a\0b",
    ] {
        assert_eq!(
            parse_line(line),
            Err("play-url takes a URL with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("play-url\thttps://example.com/a b\r\n"),
        Ok(Command::PlayUrl("https://example.com/a b".to_string()))
    );
}
// The listener's read is bounded by the command cap: a line one byte over
// it is refused before parsing, and one that fits at the new, larger cap is
// accepted, so the cap raised for `play-url` still bounds the read.
#[cfg(unix)]
#[test]
fn a_command_line_over_the_cap_is_refused() {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let path = test_socket_path();
    let receiver = spawn_listener(&path).expect("the test listener should start");

    let mut stream = UnixStream::connect(&path).expect("the listener should be reachable");
    // Exactly one byte over the cap with no newline: the listener consumes
    // all of it, refuses it, and closes with nothing unread, so the reply
    // is not discarded by a connection reset.
    let over_cap = "x".repeat(MAX_COMMAND_BYTES + 1);
    stream
        .write_all(over_cap.as_bytes())
        .expect("the command line should be written");
    let mut reply = String::new();
    stream
        .read_to_string(&mut reply)
        .expect("the listener should reply");
    assert_eq!(
        reply,
        format!(
            "error: the command line is over the {MAX_COMMAND_BYTES}-byte remote-control limit\n"
        )
    );
    assert!(
        receiver.recv_timeout(Duration::from_millis(200)).is_err(),
        "a refused line must not deliver a message"
    );

    let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
}

// The client refuses a line the listener could not accept before it touches
// the socket, naming the size and the cap; a line exactly at the cap still
// reaches the connect attempt, so the boundary matches the listener's own.
#[cfg(unix)]
#[test]
fn a_command_line_over_the_cap_is_refused_before_connecting() {
    let path = test_socket_path();
    let prefix = "search ".len();
    let at_cap = Command::Search("x".repeat(MAX_COMMAND_BYTES - 1 - prefix));
    assert_eq!(at_cap.line().len() + 1, MAX_COMMAND_BYTES);
    let failure = send(&path, at_cap).expect_err("no listener should answer");
    assert!(
        matches!(failure, SendFailure::Unreachable(_)),
        "{failure:?}"
    );

    let over_cap = Command::Search("x".repeat(MAX_COMMAND_BYTES - prefix));
    assert_eq!(over_cap.line().len() + 1, MAX_COMMAND_BYTES + 1);
    let failure = send(&path, over_cap).expect_err("an over-cap line should be refused");
    match &failure {
        SendFailure::Oversized { bytes } => assert_eq!(*bytes, MAX_COMMAND_BYTES + 1),
        other => panic!("expected an oversized refusal, got {other:?}"),
    }
    let report = failure.report(&path);
    assert!(
        report.contains(&format!("{}-byte wire line", MAX_COMMAND_BYTES + 1)),
        "{report}"
    );
    assert!(
        report.contains(&format!("{MAX_COMMAND_BYTES}-byte remote-control limit")),
        "{report}"
    );
    assert!(!report.contains("no running player"), "{report}");
}

// through the real listener: the command reaches the UI with its URL
// intact, and the client accepts the `ok` reply that echoes the whole line
// because the reply cap fits it.
#[cfg(unix)]
#[test]
fn a_long_play_url_round_trips_through_the_listener() {
    use std::time::Duration;

    let path = test_socket_path();
    let receiver = spawn_listener(&path).expect("the test listener should start");
    let url = format!("https://example.com/live.mp3?q={}", "x".repeat(100));
    assert!(url.len() > 64 && url.len() < MAX_COMMAND_BYTES);

    send(&path, Command::PlayUrl(url.clone())).expect("the listener should accept the URL");
    match receiver.recv_timeout(Duration::from_millis(200)) {
        Ok(Message::PlayUrlRemote(selected)) => assert_eq!(selected, url),
        other => panic!("expected the URL message, got {other:?}"),
    }

    let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
}

// A quit is acknowledged before its close message is queued: `send`
// returning Ok proves the listener wrote `ok quit`, and the message then
// reaches the UI through the same `Message::CloseWindow` the title bar's
// `✕` publishes.
#[cfg(unix)]
#[test]
fn a_quit_command_is_acknowledged_and_reaches_the_player() {
    use std::time::Duration;

    let path = test_socket_path();
    let receiver = spawn_listener(&path).expect("the test listener should start");

    send(&path, Command::Quit).expect("the listener should accept quit");
    match receiver.recv_timeout(Duration::from_millis(200)) {
        Ok(Message::CloseWindow) => {}
        other => panic!("expected the close message, got {other:?}"),
    }

    let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
}

#[test]
fn an_accepted_reply_is_not_a_refusal() {
    assert_eq!(refusal("ok next\n", &Command::Next), None);
    assert_eq!(refusal("ok fade-stop\n", &Command::FadeStop), None);
    assert_eq!(refusal("  ok volume 25\r\n", &Command::Volume(25)), None);
    assert_eq!(refusal("ok balance 50\n", &Command::Balance(50)), None);
    assert_eq!(refusal("ok volume-up\n", &Command::VolumeUp), None);
    assert_eq!(refusal("ok volume-down\n", &Command::VolumeDown), None);
    assert_eq!(refusal("ok balance-left\n", &Command::BalanceLeft), None);
    assert_eq!(refusal("ok balance-right\n", &Command::BalanceRight), None);
    assert_eq!(
        refusal("ok stop-after-current\n", &Command::StopAfterCurrent),
        None
    );
    assert_eq!(
        refusal("ok manual-advance\n", &Command::ManualAdvance),
        None
    );
    assert_eq!(refusal("ok time-display\n", &Command::TimeDisplay), None);
    assert_eq!(refusal("ok autoscroll\n", &Command::Autoscroll), None);
    assert_eq!(refusal("ok first-track\n", &Command::FirstTrack), None);
    assert_eq!(refusal("ok last-track\n", &Command::LastTrack), None);
    assert_eq!(refusal("ok back-10\n", &Command::BackTen), None);
    assert_eq!(refusal("ok forward-10\n", &Command::ForwardTen), None);
    assert_eq!(refusal("ok back\n", &Command::Back), None);
    assert_eq!(refusal("ok clear-search\n", &Command::ClearSearch), None);
    assert_eq!(
        refusal("ok reload-library\n", &Command::ReloadLibrary),
        None
    );
    assert_eq!(refusal("ok options\n", &Command::OptionsMenu), None);
    assert_eq!(refusal("ok sort-menu\n", &Command::SortMenu), None);
    assert_eq!(refusal("ok file-info\n", &Command::FileInfo), None);
    assert_eq!(
        refusal(
            "ok set-note Great take\n",
            &Command::SetNote("Great take".to_string())
        ),
        None
    );
    assert_eq!(refusal("ok clear-note\n", &Command::ClearNote), None);
    assert_eq!(
        refusal(
            "ok set-title-format %a - %t\n",
            &Command::SetTitleFormat("%a - %t".to_string())
        ),
        None
    );
    assert_eq!(
        refusal("ok clear-title-format\n", &Command::ClearTitleFormat),
        None
    );
    assert_eq!(
        refusal(
            "ok set-output-device Headphones\n",
            &Command::SetOutputDevice("Headphones".to_string())
        ),
        None
    );
    assert_eq!(
        refusal("ok clear-output-device\n", &Command::ClearOutputDevice),
        None
    );
    assert_eq!(
        refusal(
            "ok visualization-fullscreen\n",
            &Command::VisualizationFullscreen
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok visualization-windowed\n",
            &Command::VisualizationWindowed
        ),
        None
    );
    assert_eq!(refusal("ok preferences\n", &Command::Preferences), None);
    assert_eq!(refusal("ok jump-time\n", &Command::JumpTime), None);
    assert_eq!(refusal("ok jump-file\n", &Command::JumpFile), None);
    assert_eq!(refusal("ok about\n", &Command::About), None);
    assert_eq!(refusal("ok bookmarks\n", &Command::Bookmarks), None);
    assert_eq!(
        refusal("ok clear-bookmarks\n", &Command::ClearBookmarks),
        None
    );
    assert_eq!(
        refusal(
            "ok delete-bookmark https://radio.example/live\n",
            &Command::DeleteBookmark("https://radio.example/live".to_string())
        ),
        None
    );
    assert_eq!(refusal("ok save-list\n", &Command::SaveList), None);
    assert_eq!(refusal("ok save-preset\n", &Command::SavePreset), None);
    assert_eq!(
        refusal(
            "ok save-preset-as My Studio\n",
            &Command::SavePresetAs("My Studio".to_string())
        ),
        None
    );
    assert_eq!(
        refusal("ok remove-selected\n", &Command::RemoveSelected),
        None
    );
    assert_eq!(refusal("ok play-group\n", &Command::PlayGroup), None);
    assert_eq!(refusal("ok remove-all\n", &Command::RemoveAll), None);
    assert_eq!(
        refusal("ok remove-duplicates\n", &Command::RemoveDuplicates),
        None
    );
    assert_eq!(refusal("ok crop\n", &Command::Crop), None);
    assert_eq!(refusal("ok eq-processing\n", &Command::EqProcessing), None);
    assert_eq!(refusal("ok eq-auto\n", &Command::EqAuto), None);
    assert_eq!(
        refusal("ok reverse-browse\n", &Command::ReverseBrowse),
        None
    );
    assert_eq!(
        refusal("ok randomize-browse\n", &Command::RandomizeBrowse),
        None
    );
    assert_eq!(refusal("ok move-row-up\n", &Command::MoveRowUp), None);
    assert_eq!(refusal("ok move-row-down\n", &Command::MoveRowDown), None);
    assert_eq!(
        refusal("ok move-row-to-top\n", &Command::MoveRowToTop),
        None
    );
    assert_eq!(
        refusal("ok move-row-to-bottom\n", &Command::MoveRowToBottom),
        None
    );
    assert_eq!(refusal("ok move-list-up\n", &Command::MoveListUp), None);
    assert_eq!(refusal("ok move-list-down\n", &Command::MoveListDown), None);
    assert_eq!(
        refusal("ok move-list-to-top\n", &Command::MoveListToTop),
        None
    );
    assert_eq!(
        refusal("ok move-list-to-bottom\n", &Command::MoveListToBottom),
        None
    );
    assert_eq!(refusal("ok delete-list\n", &Command::DeleteList), None);
    assert_eq!(refusal("ok open-selected\n", &Command::OpenSelected), None);
    assert_eq!(
        refusal("ok open-browse-context\n", &Command::OpenBrowseContext),
        None
    );
    assert_eq!(refusal("ok dismiss\n", &Command::Dismiss), None);
    assert_eq!(refusal("ok scroll-top\n", &Command::ScrollTop), None);
    assert_eq!(refusal("ok scroll-bottom\n", &Command::ScrollBottom), None);
    assert_eq!(refusal("ok scroll-page-up\n", &Command::ScrollPageUp), None);
    assert_eq!(
        refusal("ok scroll-page-down\n", &Command::ScrollPageDown),
        None
    );
    assert_eq!(
        refusal("ok move-selection-up\n", &Command::MoveSelectionUp),
        None
    );
    assert_eq!(
        refusal("ok move-selection-down\n", &Command::MoveSelectionDown),
        None
    );
    assert_eq!(refusal("ok select-row 3\n", &Command::SelectRow(3)), None);
    assert_eq!(
        refusal("ok view genres\n", &Command::View(ViewName::Genres)),
        None
    );
    assert_eq!(
        refusal("ok search echo\n", &Command::Search("echo".to_string())),
        None
    );
    assert_eq!(
        refusal(
            "ok catalog-search catalog hit\n",
            &Command::CatalogSearch("catalog hit".to_string())
        ),
        None
    );
    assert_eq!(refusal("ok seek 42\n", &Command::Seek(42)), None);
    assert_eq!(refusal("ok seek-back\n", &Command::SeekBack), None);
    assert_eq!(refusal("ok seek-forward\n", &Command::SeekForward), None);
    assert_eq!(refusal("ok fade-out 3\n", &Command::FadeOut(3)), None);
    assert_eq!(
        refusal(
            "ok visualizer scope\n",
            &Command::Visualizer(VisualizerMode::Scope)
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok play-url https://example.com/live?x=1\n",
            &Command::PlayUrl("https://example.com/live?x=1".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok add-current-to-list Morning Drive\n",
            &Command::AddCurrentToList("Morning Drive".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok add-all-to-list Morning Drive\n",
            &Command::AddAllToList("Morning Drive".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok add-album-to-list Morning Drive\n",
            &Command::AddAlbumToList("Morning Drive".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok add-artist-to-list Morning Drive\n",
            &Command::AddArtistToList("Morning Drive".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok add-list-to-list Morning Drive\n",
            &Command::AddListToList("Morning Drive".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok add-group-to-list Morning Drive\n",
            &Command::AddGroupToList("Morning Drive".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok open-list Morning Drive\n",
            &Command::OpenList("Morning Drive".to_string())
        ),
        None
    );
    assert_eq!(
        refusal(
            "ok play-list Morning Drive\n",
            &Command::PlayList("Morning Drive".to_string())
        ),
        None
    );
}

/// A fresh test directory named for this process and a counter, so
/// concurrent test runs on the shared host cannot collide on a socket path.
#[cfg(unix)]
fn test_socket_path() -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let unique = NEXT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir()
        .join(format!(
            "nostalgia-ipc-test-{}-{unique}",
            std::process::id()
        ))
        .join(SOCKET_FILE_NAME)
}

/// A fresh socket path whose directory is created with `mode`, for tests that
/// start from an existing socket directory (a fake or stale player's, or one
/// another account left writable) instead of letting the listener create it.
#[cfg(unix)]
fn test_socket_path_with_dir_mode(mode: u32) -> PathBuf {
    let path = test_socket_path();
    let parent = path.parent().expect("the test path has a directory");
    std::fs::create_dir_all(parent).expect("the test directory should be created");
    crate::test_support::set_mode(parent, mode);
    path
}
