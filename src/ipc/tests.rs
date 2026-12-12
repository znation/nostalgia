//! Tests for the remote-control protocol, socket path, client failures, and
//! listener transport.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use super::*;
use crate::settings::VisualizerMode;
use crate::ui::Message;
use crate::ui::{SortField as UiSortField, SortOrder as UiSortOrder};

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

// `play-url` takes the whole remainder as the URL, trimmed, so a URL that
// carries spaces, a query's `?`/`&`, or a percent escape round-trips
// intact; a bare or blank one is refused rather than playing an empty box.
#[test]
fn a_play_url_line_without_a_url_is_refused() {
    for line in ["play-url", "play-url   ", "play-url\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("play-url needs a URL".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  play-url  https://example.com/a b?x=1&y=%20 \n"),
        Ok(Command::PlayUrl(
            "https://example.com/a b?x=1&y=%20".to_string()
        ))
    );
    assert_eq!(
        parse_line("play-urlx"),
        Err("unknown command \"play-urlx\"".to_string())
    );
}

// `bookmark` takes the whole remainder as the URL, trimmed, with the same
// refusals as `play-url`. The one-word `bookmarks` panel toggle still parses
// because the remainder form needs whitespace after the name.
#[test]
fn a_bookmark_line_without_a_url_is_refused() {
    for line in ["bookmark", "bookmark   ", "bookmark\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("bookmark needs a URL".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  bookmark  https://radio.example/live \n"),
        Ok(Command::Bookmark("https://radio.example/live".to_string()))
    );
    assert_eq!(parse_line("bookmarks"), Ok(Command::Bookmarks));
    assert_eq!(
        parse_line("bookmarkx"),
        Err("unknown command \"bookmarkx\"".to_string())
    );
}

// A control character inside a bookmark URL would split the one-command line
// or ride the acceptance echo raw, so the listener refuses it, not just the
// CLI client; surrounding whitespace is still trimmed.
#[test]
fn a_bookmark_with_an_embedded_control_character_is_refused() {
    for line in [
        "bookmark https://example.com/a\tb",
        "bookmark https://example.com/a\rb",
        "bookmark https://example.com/a\u{7f}b",
        "bookmark https://example.com/a\0b",
    ] {
        assert_eq!(
            parse_line(line),
            Err("bookmark takes a URL with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("bookmark\thttps://example.com/a b\r\n"),
        Ok(Command::Bookmark("https://example.com/a b".to_string()))
    );
}

// `open-list` takes the whole remainder as the saved list's name, trimmed, so
// a name with spaces and punctuation survives; a bare or blank one is refused
// rather than opening nothing, and a control character would split the line.
#[test]
fn an_open_list_line_without_a_name_is_refused() {
    for line in ["open-list", "open-list   ", "open-list\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("open-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "open-list Morning\tDrive",
        "open-list Morning\rDrive",
        "open-list Morning\u{7f}Drive",
        "open-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("open-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  open-list  Morning Drive? \n"),
        Ok(Command::OpenList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("open-listx"),
        Err("unknown command \"open-listx\"".to_string())
    );
}

// `play-list` takes the whole remainder as the saved list's name, trimmed, so
// a name with spaces and punctuation survives; a bare or blank one is refused
// rather than playing nothing, and a control character would split the line.
#[test]
fn a_play_list_line_without_a_name_is_refused() {
    for line in ["play-list", "play-list   ", "play-list\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("play-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "play-list Morning\tDrive",
        "play-list Morning\rDrive",
        "play-list Morning\u{7f}Drive",
        "play-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("play-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  play-list  Morning Drive? \n"),
        Ok(Command::PlayList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("play-listx"),
        Err("unknown command \"play-listx\"".to_string())
    );
}

// `delete-bookmark` takes the whole remainder as the URL, trimmed, so a URL
// with spaces or a query survives; a bare or blank one is refused rather than
// deleting nothing, and a control character would split the line.
#[test]
fn a_delete_bookmark_line_without_a_url_is_refused() {
    for line in [
        "delete-bookmark",
        "delete-bookmark   ",
        "delete-bookmark\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("delete-bookmark needs a URL".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "delete-bookmark https://radio.example/\tlive",
        "delete-bookmark https://radio.example/\rlive",
        "delete-bookmark https://radio.example/\u{7f}live",
        "delete-bookmark https://radio.example/\0live",
    ] {
        assert_eq!(
            parse_line(line),
            Err("delete-bookmark takes a URL with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  delete-bookmark  https://radio.example/live?x=1 \n"),
        Ok(Command::DeleteBookmark(
            "https://radio.example/live?x=1".to_string()
        ))
    );
    assert_eq!(
        parse_line("delete-bookmarkx"),
        Err("unknown command \"delete-bookmarkx\"".to_string())
    );
}

// `rename-list` takes the whole remainder as the saved list's new name,
// trimmed, so a name with spaces and punctuation survives; a bare or blank
// one is refused rather than renaming nothing, and a control character would
// split the line.
#[test]
fn a_rename_list_line_without_a_name_is_refused() {
    for line in ["rename-list", "rename-list   ", "rename-list\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("rename-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "rename-list Morning\tDrive",
        "rename-list Morning\rDrive",
        "rename-list Morning\u{7f}Drive",
        "rename-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("rename-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  rename-list  Commute \n"),
        Ok(Command::RenameList("Commute".to_string()))
    );
    assert_eq!(
        parse_line("rename-listx"),
        Err("unknown command \"rename-listx\"".to_string())
    );
}

// `save-list-as` takes the whole remainder as the saved list's name, trimmed,
// so a name with spaces and punctuation survives; a bare or blank one is
// refused rather than saving nothing, and a control character would split the
// line.
#[test]
fn a_save_list_as_line_without_a_name_is_refused() {
    for line in ["save-list-as", "save-list-as   ", "save-list-as\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("save-list-as needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "save-list-as Morning\tDrive",
        "save-list-as Morning\rDrive",
        "save-list-as Morning\u{7f}Drive",
        "save-list-as Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("save-list-as takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  save-list-as  Morning Drive \n"),
        Ok(Command::SaveListAs("Morning Drive".to_string()))
    );
    assert_eq!(
        parse_line("save-list-asx"),
        Err("unknown command \"save-list-asx\"".to_string())
    );
    assert_eq!(parse_line("save-list"), Ok(Command::SaveList));
}

// `save-preset-as` takes the whole remainder as the preset name, trimmed, so a
// name with spaces and punctuation survives; a bare or blank one is refused
// rather than saving nothing, and a control character would split the line.
#[test]
fn a_save_preset_as_line_without_a_name_is_refused() {
    for line in [
        "save-preset-as",
        "save-preset-as   ",
        "save-preset-as\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("save-preset-as needs a preset name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "save-preset-as My\tStudio",
        "save-preset-as My\rStudio",
        "save-preset-as My\u{7f}Studio",
        "save-preset-as My\0Studio",
    ] {
        assert_eq!(
            parse_line(line),
            Err("save-preset-as takes a preset name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  save-preset-as  My Studio \n"),
        Ok(Command::SavePresetAs("My Studio".to_string()))
    );
    assert_eq!(
        parse_line("save-preset-asx"),
        Err("unknown command \"save-preset-asx\"".to_string())
    );
    assert_eq!(parse_line("save-preset"), Ok(Command::SavePreset));
}

// `set-note` takes the whole remainder as the note, trimmed, so spaces and
// punctuation survive; a bare or blank one is refused rather than deleting a
// note, and a control character would split the line. `clear-note` takes no
// argument.
#[test]
fn a_set_note_line_without_a_note_is_refused() {
    for line in ["set-note", "set-note   ", "set-note\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("set-note needs a note".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "set-note Great\ttake",
        "set-note Great\rtake",
        "set-note Great\u{7f}take",
        "set-note Great\0take",
    ] {
        assert_eq!(
            parse_line(line),
            Err("set-note takes a note with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  set-note  Great take! \n"),
        Ok(Command::SetNote("Great take!".to_string()))
    );
    assert_eq!(
        parse_line("set-notex"),
        Err("unknown command \"set-notex\"".to_string())
    );
    assert_eq!(parse_line("clear-note"), Ok(Command::ClearNote));
    assert_eq!(
        parse_line("clear-note extra"),
        Err("unexpected argument \"extra\" after \"clear-note\"".to_string())
    );
}

// `set-title-format` takes the whole remainder as the format, trimmed, so
// tokens and their surrounding spaces survive; a bare or blank one is refused
// rather than clearing the format, and a control character would split the
// line. `clear-title-format` takes no argument.
#[test]
fn a_set_title_format_line_without_a_format_is_refused() {
    for line in [
        "set-title-format",
        "set-title-format   ",
        "set-title-format\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("set-title-format needs a format".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "set-title-format %a\t- %t",
        "set-title-format %a\r- %t",
        "set-title-format %a\u{7f}- %t",
        "set-title-format %a\0- %t",
    ] {
        assert_eq!(
            parse_line(line),
            Err("set-title-format takes a format with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  set-title-format  %a - %t \n"),
        Ok(Command::SetTitleFormat("%a - %t".to_string()))
    );
    assert_eq!(
        parse_line("set-title-formatx"),
        Err("unknown command \"set-title-formatx\"".to_string())
    );
    assert_eq!(
        parse_line("clear-title-format"),
        Ok(Command::ClearTitleFormat)
    );
    assert_eq!(
        parse_line("clear-title-format extra"),
        Err("unexpected argument \"extra\" after \"clear-title-format\"".to_string())
    );
}

// `set-skin` takes the whole remainder as the pack path, trimmed, so a path's
// spaces survive; a bare or blank one is refused rather than clearing the
// saved pack, and a control character would split the line. `clear-skin`
// takes no argument.
#[test]
fn a_set_skin_line_without_a_path_is_refused() {
    for line in ["set-skin", "set-skin   ", "set-skin\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("set-skin needs a skin pack path".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "set-skin /packs\tclassic.wsz",
        "set-skin /packs\rclassic.wsz",
        "set-skin /packs\u{7f}classic.wsz",
        "set-skin /packs\0classic.wsz",
    ] {
        assert_eq!(
            parse_line(line),
            Err("set-skin takes a skin pack path with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  set-skin  /packs/classic pack.wsz \n"),
        Ok(Command::SetSkin("/packs/classic pack.wsz".to_string()))
    );
    assert_eq!(
        parse_line("set-skinx"),
        Err("unknown command \"set-skinx\"".to_string())
    );
    assert_eq!(parse_line("clear-skin"), Ok(Command::ClearSkin));
    assert_eq!(
        parse_line("clear-skin extra"),
        Err("unexpected argument \"extra\" after \"clear-skin\"".to_string())
    );
}

// `set-output-device` takes the whole remainder as the device name, trimmed,
// so a name's internal spaces survive; a bare or blank one is refused rather
// than selecting the host default, and a control character would split the
// line. `clear-output-device` takes no argument.
#[test]
fn a_set_output_device_line_without_a_device_is_refused() {
    for line in [
        "set-output-device",
        "set-output-device   ",
        "set-output-device\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("set-output-device needs a device name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "set-output-device Head\tphones",
        "set-output-device Head\rphones",
        "set-output-device Head\u{7f}phones",
        "set-output-device Head\0phones",
    ] {
        assert_eq!(
            parse_line(line),
            Err("set-output-device takes a device name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  set-output-device  Headphones \n"),
        Ok(Command::SetOutputDevice("Headphones".to_string()))
    );
    assert_eq!(
        parse_line("set-output-devicex"),
        Err("unknown command \"set-output-devicex\"".to_string())
    );
    assert_eq!(
        parse_line("clear-output-device"),
        Ok(Command::ClearOutputDevice)
    );
    assert_eq!(
        parse_line("clear-output-device extra"),
        Err("unexpected argument \"extra\" after \"clear-output-device\"".to_string())
    );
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

// `eq-preset` takes the whole remainder as the preset name, trimmed, so a
// built-in name with spaces and punctuation survives; a bare or blank one is
// refused rather than applying nothing, and a control character would split
// the line.
#[test]
fn an_eq_preset_line_without_a_name_is_refused() {
    for line in ["eq-preset", "eq-preset   ", "eq-preset\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("eq-preset needs a preset name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "eq-preset Rock\tPop",
        "eq-preset Rock\rPop",
        "eq-preset Rock\u{7f}Pop",
        "eq-preset Rock\0Pop",
    ] {
        assert_eq!(
            parse_line(line),
            Err("eq-preset takes a preset name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  eq-preset  Full Bass & Treble \n"),
        Ok(Command::EqPreset("Full Bass & Treble".to_string()))
    );
    assert_eq!(
        parse_line("eq-presetx"),
        Err("unknown command \"eq-presetx\"".to_string())
    );
}

// `rename-preset` takes the whole remainder as the new preset name, trimmed,
// so a name with spaces and punctuation survives; a bare or blank one is
// refused rather than renaming to nothing, and a control character would split
// the line.
#[test]
fn a_rename_preset_line_without_a_name_is_refused() {
    for line in ["rename-preset", "rename-preset   ", "rename-preset\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("rename-preset needs a preset name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "rename-preset Fuzz\tSupreme",
        "rename-preset Fuzz\rSupreme",
        "rename-preset Fuzz\u{7f}Supreme",
        "rename-preset Fuzz\0Supreme",
    ] {
        assert_eq!(
            parse_line(line),
            Err("rename-preset takes a preset name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  rename-preset  Fuzz Supreme \n"),
        Ok(Command::RenamePreset("Fuzz Supreme".to_string()))
    );
    assert_eq!(
        parse_line("rename-presetx"),
        Err("unknown command \"rename-presetx\"".to_string())
    );
}

// `delete-preset` takes the whole remainder as the preset name, trimmed, so a
// saved custom's name with spaces and punctuation survives; a bare or blank
// one is refused rather than deleting nothing, and a control character would
// split the line.
#[test]
fn a_delete_preset_line_without_a_name_is_refused() {
    for line in ["delete-preset", "delete-preset   ", "delete-preset\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("delete-preset needs a preset name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "delete-preset My\tStudio",
        "delete-preset My\rStudio",
        "delete-preset My\u{7f}Studio",
        "delete-preset My\0Studio",
    ] {
        assert_eq!(
            parse_line(line),
            Err("delete-preset takes a preset name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  delete-preset  My Studio \n"),
        Ok(Command::DeletePreset("My Studio".to_string()))
    );
    assert_eq!(
        parse_line("delete-presetx"),
        Err("unknown command \"delete-presetx\"".to_string())
    );
}

// `add-to-list` takes the whole remainder as the saved list's name, trimmed,
// so a name with spaces and punctuation survives; a bare or blank one is
// refused rather than appending nothing, and a control character would split
// the line.
#[test]
fn an_add_to_list_line_without_a_name_is_refused() {
    for line in ["add-to-list", "add-to-list   ", "add-to-list\t\r\n"] {
        assert_eq!(
            parse_line(line),
            Err("add-to-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "add-to-list Morning\tDrive",
        "add-to-list Morning\rDrive",
        "add-to-list Morning\u{7f}Drive",
        "add-to-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-to-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  add-to-list  Morning Drive? \n"),
        Ok(Command::AddToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("add-to-listx"),
        Err("unknown command \"add-to-listx\"".to_string())
    );
}
// `add-current-to-list` follows `add-to-list`'s remainder rule: the whole
// trimmed remainder is the saved list's name, so spaces and punctuation
// survive; a bare or blank name, or one with a control character, is refused.
#[test]
fn an_add_current_to_list_line_without_a_name_is_refused() {
    for line in [
        "add-current-to-list",
        "add-current-to-list   ",
        "add-current-to-list\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-current-to-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "add-current-to-list Morning\tDrive",
        "add-current-to-list Morning\rDrive",
        "add-current-to-list Morning\u{7f}Drive",
        "add-current-to-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err(
                "add-current-to-list takes a saved list name with no control characters"
                    .to_string()
            ),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  add-current-to-list  Morning Drive? \n"),
        Ok(Command::AddCurrentToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("add-current-to-listx"),
        Err("unknown command \"add-current-to-listx\"".to_string())
    );
}
// `add-all-to-list` takes the whole remainder as the saved list's name,
// trimmed, exactly like `add-to-list`; a bare or blank one is refused rather
// than appending nothing, and a control character would split the line.
#[test]
fn an_add_all_to_list_line_without_a_name_is_refused() {
    for line in [
        "add-all-to-list",
        "add-all-to-list   ",
        "add-all-to-list\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-all-to-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "add-all-to-list Morning\tDrive",
        "add-all-to-list Morning\rDrive",
        "add-all-to-list Morning\u{7f}Drive",
        "add-all-to-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-all-to-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  add-all-to-list  Morning Drive? \n"),
        Ok(Command::AddAllToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("add-all-to-listx"),
        Err("unknown command \"add-all-to-listx\"".to_string())
    );
}
// `add-album-to-list` takes the whole remainder as the saved list's name,
// trimmed, exactly like `add-all-to-list`; a bare or blank one is refused
// rather than appending nothing, and a control character would split the line.
#[test]
fn an_add_album_to_list_line_without_a_name_is_refused() {
    for line in [
        "add-album-to-list",
        "add-album-to-list   ",
        "add-album-to-list\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-album-to-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "add-album-to-list Morning\tDrive",
        "add-album-to-list Morning\rDrive",
        "add-album-to-list Morning\u{7f}Drive",
        "add-album-to-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-album-to-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  add-album-to-list  Morning Drive? \n"),
        Ok(Command::AddAlbumToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("add-album-to-listx"),
        Err("unknown command \"add-album-to-listx\"".to_string())
    );
}
// `add-artist-to-list` takes the whole remainder as the saved list's name,
// trimmed, exactly like `add-album-to-list`; a bare or blank one is refused
// rather than appending nothing, and a control character would split the line.
#[test]
fn an_add_artist_to_list_line_without_a_name_is_refused() {
    for line in [
        "add-artist-to-list",
        "add-artist-to-list   ",
        "add-artist-to-list\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-artist-to-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "add-artist-to-list Morning\tDrive",
        "add-artist-to-list Morning\rDrive",
        "add-artist-to-list Morning\u{7f}Drive",
        "add-artist-to-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err(
                "add-artist-to-list takes a saved list name with no control characters".to_string()
            ),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  add-artist-to-list  Morning Drive? \n"),
        Ok(Command::AddArtistToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("add-artist-to-listx"),
        Err("unknown command \"add-artist-to-listx\"".to_string())
    );
}
// `add-list-to-list` likewise treats the whole trimmed remainder as the saved
// list's name: a bare or blank one is refused rather than appending nothing,
// and a control character would split the line.
#[test]
fn an_add_list_to_list_line_without_a_name_is_refused() {
    for line in [
        "add-list-to-list",
        "add-list-to-list   ",
        "add-list-to-list\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-list-to-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "add-list-to-list Morning\tDrive",
        "add-list-to-list Morning\rDrive",
        "add-list-to-list Morning\u{7f}Drive",
        "add-list-to-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-list-to-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  add-list-to-list  Morning Drive? \n"),
        Ok(Command::AddListToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("add-list-to-listx"),
        Err("unknown command \"add-list-to-listx\"".to_string())
    );
}
// `add-group-to-list` takes the whole remainder as the saved list's name,
// trimmed, exactly like `add-artist-to-list`; a bare or blank one is refused
// rather than appending nothing, and a control character would split the line.
#[test]
fn an_add_group_to_list_line_without_a_name_is_refused() {
    for line in [
        "add-group-to-list",
        "add-group-to-list   ",
        "add-group-to-list\t\r\n",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-group-to-list needs a saved list name".to_string()),
            "{line:?}"
        );
    }
    for line in [
        "add-group-to-list Morning\tDrive",
        "add-group-to-list Morning\rDrive",
        "add-group-to-list Morning\u{7f}Drive",
        "add-group-to-list Morning\0Drive",
    ] {
        assert_eq!(
            parse_line(line),
            Err("add-group-to-list takes a saved list name with no control characters".to_string()),
            "{line:?}"
        );
    }
    assert_eq!(
        parse_line("  add-group-to-list  Morning Drive? \n"),
        Ok(Command::AddGroupToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        parse_line("add-group-to-listx"),
        Err("unknown command \"add-group-to-listx\"".to_string())
    );
}
// A search query takes the whole remainder, trimmed, so its internal spaces
// and punctuation survive; a bare or blank one is refused rather than
// submitting an empty box, and a control character would split the line.
#[test]
fn a_search_line_without_a_query_is_refused() {
    for line in [
        "search",
        "search   ",
        "search\t\r\n",
        "catalog-search",
        "catalog-search   ",
        "catalog-search\t\r\n",
        "search echo\tart",
        "search echo\nart",
        "search echo\u{7f}art",
        "search echo\0art",
        "catalog-search echo\tart",
        "catalog-search echo\nart",
        "catalog-search echo\u{7f}art",
        "catalog-search echo\0art",
    ] {
        assert!(parse_line(line).is_err(), "{line:?} must be refused");
    }
    assert_eq!(
        parse_line("  search  far away? \n"),
        Ok(Command::Search("far away?".to_string()))
    );
    assert_eq!(
        parse_line("catalog-search  catalog hit\r\n"),
        Ok(Command::CatalogSearch("catalog hit".to_string()))
    );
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
    assert_eq!(reply, "error: the command line is too long\n");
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
fn an_out_of_range_or_malformed_volume_is_refused() {
    for line in [
        "volume",
        "volume 101",
        "volume 255",
        "volume -1",
        "volume loud",
        "volume 12.5",
        "volume 50 60",
    ] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
}

#[test]
fn a_malformed_balance_is_refused() {
    for line in [
        "balance",
        "balance 101",
        "balance 255",
        "balance -1",
        "balance centered",
        "balance 12.5",
        "balance 50 60",
    ] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
}

// `eq-band`'s wire spelling is one-based while the command stores the
// zero-based slider index, so index 3 (the `600HZ` slider) renders as band 4.
#[test]
fn an_eq_band_line_is_one_based() {
    assert_eq!(Command::EqBand(3, -4).line(), "eq-band 4 -4");
    assert_eq!(Command::EqBand(0, -12).line(), "eq-band 1 -12");
    assert_eq!(Command::EqBand(9, 12).line(), "eq-band 10 12");
}

#[test]
fn an_eq_gain_or_band_out_of_range_or_malformed_is_refused() {
    assert_eq!(
        parse_line("eq-preamp"),
        Err("eq-preamp needs a gain in whole decibels from -12 to 12".to_string())
    );
    assert_eq!(
        parse_line("eq-preamp 13"),
        Err("eq-preamp gain \"13\" is not a whole number from -12 to 12".to_string())
    );
    assert_eq!(
        parse_line("eq-preamp -13"),
        Err("eq-preamp gain \"-13\" is not a whole number from -12 to 12".to_string())
    );
    assert_eq!(
        parse_line("eq-preamp loud"),
        Err("eq-preamp gain \"loud\" is not a whole number from -12 to 12".to_string())
    );
    assert_eq!(
        parse_line("eq-preamp 3 extra"),
        Err("unexpected argument \"extra\" after \"eq-preamp\"".to_string())
    );

    assert_eq!(
        parse_line("eq-band"),
        Err("eq-band needs a band number from 1 to 10 and a gain from -12 to 12".to_string())
    );
    assert_eq!(
        parse_line("eq-band 4"),
        Err("eq-band needs a band number from 1 to 10 and a gain from -12 to 12".to_string())
    );
    assert_eq!(
        parse_line("eq-band 0 3"),
        Err("eq-band band \"0\" is not a whole number from 1 to 10".to_string())
    );
    assert_eq!(
        parse_line("eq-band 11 3"),
        Err("eq-band band \"11\" is not a whole number from 1 to 10".to_string())
    );
    assert_eq!(
        parse_line("eq-band 4 13"),
        Err("eq-band gain \"13\" is not a whole number from -12 to 12".to_string())
    );
    assert_eq!(
        parse_line("eq-band 4 -13"),
        Err("eq-band gain \"-13\" is not a whole number from -12 to 12".to_string())
    );
    assert_eq!(
        parse_line("eq-band 4 loud"),
        Err("eq-band gain \"loud\" is not a whole number from -12 to 12".to_string())
    );
    assert_eq!(
        parse_line("eq-band 4 3 extra"),
        Err("unexpected argument \"extra\" after \"eq-band\"".to_string())
    );
}

#[test]
fn a_malformed_seek_is_refused() {
    for line in ["seek", "seek -1", "seek 1.5", "seek 42 43", "seek soon"] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
}

#[test]
fn a_malformed_fade_out_is_refused() {
    for line in [
        "fade-out",
        "fade-out 0",
        "fade-out 11",
        "fade-out 1.5",
        "fade-out soon",
        "fade-out 3 4",
    ] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
}

#[test]
fn an_eq_bands_gain_outside_or_not_a_whole_number_is_refused() {
    for line in ["eq-bands", "eq-bands 13", "eq-bands -13", "eq-bands 1.5"] {
        let reason = parse_line(line).expect_err(line);
        assert!(
            reason.contains("-12") && reason.contains("12"),
            "{line:?}: {reason}"
        );
    }
    assert!(parse_line("eq-bands 3 4").is_err());
}

#[test]
fn a_visualizer_mode_is_one_of_the_three_saved_words() {
    for (word, mode) in [
        ("spectrum", VisualizerMode::Spectrum),
        ("scope", VisualizerMode::Scope),
        ("off", VisualizerMode::Off),
    ] {
        assert_eq!(
            parse_line(&format!("visualizer {word}")),
            Ok(Command::Visualizer(mode)),
            "{word}"
        );
    }
    for line in [
        "visualizer",
        "visualizer loud",
        "visualizer Scope",
        "visualizer scope extra",
    ] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
}

#[test]
fn an_unknown_or_malformed_line_is_refused() {
    for line in [
        "",
        "  ",
        "PLAY",
        "play now",
        "nextt",
        "shade on",
        "quit now",
        "stop-after-current on",
        "fade-stop on",
        "manual-advance now",
        "equalizer on",
        "eq-processing on",
        "eq-auto on",
        "library on",
        "options now",
        "sort-menu now",
        "file-info now",
        "preferences now",
        "jump-time now",
        "jump-file now",
        "about now",
        "bookmarks now",
        "clear-bookmarks now",
        "time-display remaining",
        "autoscroll on",
        "seek-back now",
        "seek-forward 5",
        "first-track now",
        "last-track now",
        "back-10 now",
        "forward-10 3",
        "back now",
        "clear-search now",
        "reload-library now",
        "save-list now",
        "save-preset now",
        "remove-selected now",
        "play-album now",
        "play-artist now",
        "play-group now",
        "play-next now",
        "remove-all now",
        "remove-duplicates now",
        "crop now",
        "reverse-browse now",
        "randomize-browse now",
        "move-row-up now",
        "move-row-down now",
        "move-row-to-top now",
        "move-row-to-bottom now",
        "move-list-up now",
        "move-list-down now",
        "move-list-to-top now",
        "move-list-to-bottom now",
        "delete-list now",
        "move-selection-up now",
        "move-selection-down now",
        "select-row",
        "select-row 0",
        "select-row -1",
        "select-row 1.5",
        "select-row x",
        "select-row 2 extra",
        "open-selected now",
        "open-browse-context now",
        "scroll-top now",
        "scroll-bottom now",
        "scroll-page-up now",
        "scroll-page-down now",
        "volume-up now",
        "volume-down now",
        "balance-left now",
        "balance-right now",
        "view",
        "view songs",
        "view Genres",
        "view genres extra",
        "searchx",
        "catalog-searchx",
    ] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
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

#[test]
fn a_reply_other_than_acceptance_is_reported_as_refused() {
    assert_eq!(
        refusal("error: unknown command \"dance\"\n", &Command::Play),
        Some("unknown command \"dance\"".to_string())
    );
    assert_eq!(
        refusal("", &Command::Play),
        Some("the player closed the connection without a reply".to_string())
    );
    let unexpected = refusal("hello\n", &Command::Play).expect("hello is not an acceptance");
    assert!(unexpected.contains("\"hello\""), "{unexpected}");
}

#[test]
fn a_refusal_reason_escapes_terminal_controls() {
    // The reply comes from whatever owns the socket, which may not be this
    // program's listener. A control or direction-override character in it
    // must read as text instead of reaching the terminal raw.
    let reason = refusal("error: \u{1b}[2Jowned \u{202e}txet\n", &Command::Play)
        .expect("an error reply is not an acceptance");
    assert!(!reason.contains('\u{1b}'), "{reason:?}");
    assert!(!reason.contains('\u{202e}'), "{reason:?}");
    assert!(reason.contains("\\u{1b}"), "{reason:?}");
    assert!(reason.contains("owned"), "{reason:?}");
}

#[test]
fn a_refusal_report_does_not_claim_no_player_answered() {
    let path = Path::new("/run/user/1000/nostalgia.sock");
    let report =
        SendFailure::Refused("the player is not accepting commands".to_string()).report(path);
    assert!(report.contains("did not accept the command"), "{report}");
    assert!(
        report.contains(path.to_str().expect("a UTF-8 path")),
        "{report}"
    );
    assert!(!report.contains("no running player"), "{report}");
}

#[test]
fn an_unsafe_destination_report_does_not_claim_no_player_answered() {
    let path = Path::new("/tmp/shared/nostalgia.sock");
    let report = SendFailure::Unsafe(std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        "the socket path's directory is writable by another account",
    ))
    .report(path);
    assert!(report.contains("refusing to send a command"), "{report}");
    assert!(
        report.contains(path.to_str().expect("a UTF-8 path")),
        "{report}"
    );
    assert!(!report.contains("no running player"), "{report}");
}

#[test]
fn an_unreachable_report_names_the_socket_and_the_io_error() {
    let path = Path::new("/run/user/1000/nostalgia.sock");
    let report = SendFailure::Unreachable(std::io::Error::new(
        std::io::ErrorKind::ConnectionRefused,
        "connection refused",
    ))
    .report(path);
    assert!(report.contains("no running player answered"), "{report}");
    assert!(
        report.contains(path.to_str().expect("a UTF-8 path")),
        "{report}"
    );
    assert!(report.contains("connection refused"), "{report}");
}

#[test]
fn an_unanswered_report_names_the_socket_and_says_the_command_may_have_run() {
    let path = Path::new("/run/user/1000/nostalgia.sock");
    let report = SendFailure::Unanswered(std::io::Error::new(
        std::io::ErrorKind::TimedOut,
        "the player did not finish its reply within 5s",
    ))
    .report(path);
    assert!(
        report.contains("did not acknowledge the command"),
        "{report}"
    );
    assert!(report.contains("may still have been applied"), "{report}");
    assert!(
        report.contains(path.to_str().expect("a UTF-8 path")),
        "{report}"
    );
    assert!(!report.contains("no running player"), "{report}");
    assert!(!report.contains("did not accept"), "{report}");
}

#[test]
fn a_client_failure_report_escapes_terminal_controls_in_the_socket_path() {
    let path = Path::new("/run/user/1000/nostalgia\u{1b}[31m\n.sock");
    let failures = [
        SendFailure::Unreachable(std::io::Error::new(
            std::io::ErrorKind::ConnectionRefused,
            "connection refused",
        )),
        SendFailure::Unanswered(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "the player did not finish its reply within 5s",
        )),
        SendFailure::Refused("the player is not accepting commands".to_string()),
        SendFailure::Unsafe(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "the socket directory is writable by another account",
        )),
        SendFailure::Oversized {
            bytes: MAX_COMMAND_BYTES + 1,
        },
    ];

    for failure in failures {
        let report = failure.report(path);
        assert!(!report.contains('\u{1b}'), "{report:?}");
        assert!(!report.contains('\n'), "{report:?}");
        assert!(report.contains("\\u{1b}[31m\\n"), "{report:?}");
    }
}

#[cfg(unix)]
#[test]
fn a_duplicate_listener_error_escapes_terminal_controls_in_the_socket_path() {
    let path = test_socket_path().with_file_name("nostalgia\u{1b}[31m\n.sock");
    let receiver = spawn_listener(&path).expect("the test listener should start");

    let error = spawn_listener(&path).expect_err("a second listener must be refused");

    let report = error.to_string();
    assert!(!report.contains('\u{1b}'), "{report:?}");
    assert!(!report.contains('\n'), "{report:?}");
    assert!(report.contains("\\u{1b}[31m\\n"), "{report:?}");
    let _ = std::fs::remove_dir_all(path.parent().expect("a test socket has a parent"));
    drop(receiver);
}

#[test]
fn the_unresolved_socket_path_report_names_the_variables_that_resolve_one() {
    let report = unresolved_socket_path_report();
    assert!(
        report.contains("no remote-control socket path could be resolved"),
        "{report}"
    );
    for variable in [
        "XDG_RUNTIME_DIR",
        "NOSTALGIA_SETTINGS_PATH",
        "XDG_CONFIG_HOME",
        "HOME",
    ] {
        assert!(report.contains(variable), "{report}");
    }
    assert!(!report.contains("no running player"), "{report}");
}

#[test]
fn the_listener_unresolved_socket_path_report_names_the_same_variables() {
    let report = listener_unresolved_socket_path_report();
    assert!(report.starts_with("remote control is off:"), "{report}");
    assert!(report.contains("then restart"), "{report}");
    for variable in [
        "XDG_RUNTIME_DIR",
        "NOSTALGIA_SETTINGS_PATH",
        "XDG_CONFIG_HOME",
        "HOME",
    ] {
        assert!(report.contains(variable), "{report}");
    }
    assert!(!report.contains("no player is reachable"), "{report}");
    assert!(!report.contains("no running player"), "{report}");
}

#[test]
fn the_runtime_directory_wins_when_it_is_absolute() {
    let path = socket_path(
        Some(OsString::from("/run/user/1000")),
        Some(Path::new("/home/user/.config/nostalgia/settings.ini")),
    );
    assert_eq!(path, Some(PathBuf::from("/run/user/1000/nostalgia.sock")));
}

#[test]
fn a_relative_or_empty_runtime_directory_falls_back_to_the_settings_file() {
    let settings = Path::new("/home/user/.config/nostalgia/settings.ini");
    assert_eq!(
        socket_path(Some(OsString::from("run/user/1000")), Some(settings)),
        Some(PathBuf::from("/home/user/.config/nostalgia/nostalgia.sock"))
    );
    assert_eq!(
        socket_path(Some(OsString::new()), Some(settings)),
        Some(PathBuf::from("/home/user/.config/nostalgia/nostalgia.sock"))
    );
}

#[test]
fn no_runtime_directory_and_no_settings_path_resolve_no_socket() {
    assert_eq!(socket_path(None, None), None);
    assert_eq!(socket_path(None, Some(Path::new("settings.ini"))), None);
}

// The listener can create the settings directory before the first save
// when the socket falls back beside the settings file. Under a permissive
// umask `create_dir_all` would leave it group-writable, and the later save
// then refuses to write a token-bearing file into it; the listener must
// build the tree owner-only like the save and the browse cache do.
#[cfg(unix)]
#[test]
fn a_listener_created_socket_directory_is_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    let path = test_socket_path();
    let parent = path.parent().expect("the test path has a directory");
    let receiver = spawn_listener(&path).expect("the test listener should start");
    let mode = std::fs::metadata(parent)
        .expect("the socket directory should exist")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o700, "the socket directory must be owner-only");

    let _ = std::fs::remove_dir_all(parent);
    drop(receiver);
}

// `create_owner_only_dir` leaves an existing directory's mode alone, so a
// legacy group-writable settings directory (the same one the save refuses)
// stays writable by another account. That account could replace the socket
// path before `bind`'s path-based `set_permissions` follows it, or listen on
// the path itself. The listener must refuse to bind there and leave no socket
// behind, not trust a directory another account controls.
#[cfg(unix)]
#[test]
fn a_listener_refuses_a_socket_directory_other_accounts_can_write() {
    use std::os::unix::fs::PermissionsExt;

    let path = test_socket_path();
    let parent = path.parent().expect("the test path has a directory");
    std::fs::create_dir_all(parent).expect("the test directory should be created");
    std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o777))
        .expect("the test directory should become group- and world-writable");

    let error = spawn_listener(&path).expect_err("a shared directory must be refused");
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    assert!(
        error
            .to_string()
            .contains("writable by group or other accounts"),
        "{error}"
    );
    assert!(
        std::fs::symlink_metadata(&path).is_err(),
        "a refused listener must not leave a socket behind"
    );

    let _ = std::fs::remove_dir_all(parent);
}

// `bind` creates the socket with the umask's mode and chmods it to `0600`
// only afterwards. In a directory group or other accounts can search, one of
// them can connect during that window and keep the descriptor after the
// chmod, so the socket must not be bound there even though the directory is
// not writable by those accounts.
#[cfg(unix)]
#[test]
fn a_listener_refuses_a_socket_directory_other_accounts_can_search() {
    use std::os::unix::fs::PermissionsExt;

    let path = test_socket_path();
    let parent = path.parent().expect("the test path has a directory");
    std::fs::create_dir_all(parent).expect("the test directory should be created");
    std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o755))
        .expect("the test directory should become group- and world-searchable");

    let error = spawn_listener(&path).expect_err("a searchable directory must be refused");
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    assert!(
        error
            .to_string()
            .contains("reachable by group or other accounts"),
        "{error}"
    );
    assert!(
        std::fs::symlink_metadata(&path).is_err(),
        "a refused listener must not leave a socket behind"
    );

    let _ = std::fs::remove_dir_all(parent);
}

// The listener's directory guard runs the settings save's whole-path check,
// not just the final directory's mode. A link planted in a group-writable
// ancestor can point at a private directory, whose own `0700` mode reveals
// nothing; binding through it would create the socket wherever the other
// account pointed. Refuse it and leave the target directory untouched.
#[cfg(unix)]
#[test]
fn a_listener_refuses_a_socket_path_through_a_group_writable_ancestor() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let test_path = test_socket_path();
    let root = test_path
        .parent()
        .expect("the test path has a directory")
        .to_path_buf();
    let private = root.join("private");
    let shared = root.join("shared");
    std::fs::create_dir_all(&private).expect("the private directory should be created");
    std::fs::create_dir_all(&shared).expect("the shared directory should be created");
    for (directory, mode) in [(&root, 0o700), (&private, 0o700), (&shared, 0o775)] {
        let mut permissions = std::fs::metadata(directory)
            .expect("the test directory should exist")
            .permissions();
        permissions.set_mode(mode);
        std::fs::set_permissions(directory, permissions)
            .expect("the test directory mode should be set");
    }
    let link = shared.join("config");
    symlink(&private, &link).expect("the directory link should be created");
    let path = link.join(SOCKET_FILE_NAME);

    let error = spawn_listener(&path).expect_err("a writable ancestor must be refused");
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    assert!(
        error.to_string().contains("or a directory above it"),
        "{error}"
    );
    assert!(
        std::fs::symlink_metadata(private.join(SOCKET_FILE_NAME)).is_err(),
        "a refused listener must not create a socket through the link"
    );
    assert!(
        std::fs::symlink_metadata(&link).is_ok(),
        "the refused listener must leave the planted link alone"
    );

    let _ = std::fs::remove_dir_all(&root);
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

#[cfg(unix)]
#[test]
fn a_socket_round_trip_delivers_the_mapped_message() {
    use std::time::Duration;

    let path = test_socket_path();
    let receiver = spawn_listener(&path).expect("the test listener should start");

    send(&path, Command::Next).expect("the listener should accept next");
    let message = receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the listener should deliver a message");
    assert!(matches!(message, Message::NextTrack));

    let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
}

#[cfg(unix)]
#[test]
fn an_accept_failure_reports_once_per_streak_and_pauses_before_retrying() {
    use std::os::unix::net::UnixStream;

    use crate::ipc::unix::serve_connections;

    let (sender, receiver) = std::sync::mpsc::channel();
    let (server, mut client) = UnixStream::pair().expect("the test streams should pair");
    std::io::Write::write_all(&mut client, b"next\n").expect("the command line should be written");
    let connections = vec![
        Err(io::Error::from(io::ErrorKind::Other)),
        Err(io::Error::from(io::ErrorKind::Interrupted)),
        Err(io::Error::from(io::ErrorKind::Other)),
        Ok(server),
        Err(io::Error::from(io::ErrorKind::Other)),
    ];
    let mut reports = 0;
    let mut pauses = 0;
    serve_connections(connections, &sender, |_| reports += 1, || pauses += 1);
    assert!(matches!(receiver.try_recv(), Ok(Message::NextTrack)));
    // Two failure streaks, separated by the accepted connection: the
    // second error before it and the interrupted call between them are
    // one report, and the error after it starts a new streak.
    assert_eq!(reports, 2);
    // Every failure, interrupted or not, pauses before the next accept,
    // so no accept-error path can spin the listener thread.
    assert_eq!(pauses, 4);
}

#[cfg(unix)]
#[test]
fn a_slow_client_is_bounded_by_one_deadline_for_the_whole_line() {
    use std::os::unix::net::UnixStream;
    use std::time::{Duration, Instant};

    use crate::ipc::unix::read_line_within;

    let (server, mut client) = UnixStream::pair().expect("the test streams should pair");
    // One byte every 20ms with no newline: each read completes well inside
    // the 100ms deadline, so a per-read timeout would keep resetting and
    // eventually accept the 10-byte line. Only a single deadline for the
    // whole line bounds this client.
    let writer = std::thread::spawn(move || {
        for _ in 0..10 {
            if std::io::Write::write_all(&mut client, b"x").is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    });

    let started = Instant::now();
    let error = read_line_within(&server, Duration::from_millis(100))
        .expect_err("a client that never finishes its line must time out");
    assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "the whole line must be bounded by its deadline, not by each read"
    );
    writer.join().expect("the slow writer should finish");
}

// The client's reply read is the mirror of the listener's line read: an owner
// of the socket path that answers with a byte just before every per-read
// timeout must not hold a `--flag` invocation past one whole-reply deadline.
// Each byte lands well inside the 100ms budget, so only a single deadline for
// the whole reply bounds this server; a per-read timeout would read the
// ten-byte reply to EOF and report it as a refusal instead.
#[cfg(unix)]
#[test]
fn a_byte_dripping_reply_is_bounded_by_one_client_deadline() {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;
    use std::time::{Duration, Instant};

    let path = test_socket_path();
    let parent = path.parent().expect("the test path has a directory");
    std::fs::create_dir_all(parent).expect("the test directory should be created");
    std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700))
        .expect("the test directory should be owner-only");
    let listener = UnixListener::bind(&path).expect("the fake player should bind");
    let writer = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("the client should connect");
        for _ in 0..10 {
            if stream.write_all(b"x").is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    });

    let started = Instant::now();
    let failure = crate::ipc::unix::send_within(&path, Command::Play, Duration::from_millis(100))
        .expect_err("a server that never finishes its reply must time out");
    match &failure {
        SendFailure::Unanswered(error) => assert_eq!(error.kind(), io::ErrorKind::TimedOut),
        other => panic!("expected a timeout, got {other:?}"),
    }
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "the whole reply must be bounded by its deadline, not by each read"
    );
    writer.join().expect("the slow writer should finish");

    let _ = std::fs::remove_dir_all(parent);
}

// A reply that arrives but is not UTF-8 is a reply the client cannot classify,
// so it must not be reported as a player that never answered: the command was
// written and may have been applied.
#[cfg(unix)]
#[test]
fn an_unreadable_reply_is_reported_as_unanswered_not_as_no_player() {
    use std::io::{Read, Write};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;
    use std::time::Duration;

    let path = test_socket_path();
    let parent = path.parent().expect("the test path has a directory");
    std::fs::create_dir_all(parent).expect("the test directory should be created");
    std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700))
        .expect("the test directory should be owner-only");
    let listener = UnixListener::bind(&path).expect("the fake player should bind");
    let writer = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("the client should connect");
        let mut command = vec![0u8; Command::Play.line().len() + 1];
        stream
            .read_exact(&mut command)
            .expect("the command line should be read");
        stream
            .write_all(b"\xff\n")
            .expect("the unreadable reply should be written");
    });

    let failure = crate::ipc::unix::send_within(&path, Command::Play, Duration::from_millis(500))
        .expect_err("a non-UTF-8 reply cannot be accepted");
    match &failure {
        SendFailure::Unanswered(error) => {
            assert_eq!(error.kind(), io::ErrorKind::InvalidData)
        }
        other => panic!("expected an unanswered failure, got {other:?}"),
    }
    let report = failure.report(&path);
    assert!(
        report.contains("did not acknowledge the command"),
        "{report}"
    );
    assert!(!report.contains("no running player"), "{report}");
    writer.join().expect("the fake player should finish");

    let _ = std::fs::remove_dir_all(parent);
}

// The listener refuses to bind in a directory another account can write or
// search, but a client started with a different `XDG_RUNTIME_DIR` could still
// connect to a socket bound there and hand its command to that account. The
// client must apply the listener's directory rule before it connects: refuse
// the destination and leave the foreign listener's accept queue empty. The
// nonblocking accept is what proves no connection was made, so a check that
// ran after `connect` (too late) would fail here.
#[cfg(unix)]
#[test]
fn a_client_refuses_a_socket_in_a_directory_another_account_can_control() {
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;
    use std::time::Duration;

    let path = test_socket_path();
    let parent = path.parent().expect("the test path has a directory");
    std::fs::create_dir_all(parent).expect("the test directory should be created");
    std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o777))
        .expect("the test directory should be shared");
    let listener = UnixListener::bind(&path).expect("the fake player should bind");
    listener
        .set_nonblocking(true)
        .expect("the fake player should poll for connections");

    let failure = crate::ipc::unix::send_within(&path, Command::Play, Duration::from_millis(100))
        .expect_err("a socket in a shared directory must be refused");
    match &failure {
        SendFailure::Unsafe(error) => assert_eq!(error.kind(), io::ErrorKind::PermissionDenied),
        other => panic!("expected an unsafe-destination refusal, got {other:?}"),
    }
    match listener.accept() {
        Err(error) => assert_eq!(
            error.kind(),
            io::ErrorKind::WouldBlock,
            "the shared listener must see no connection"
        ),
        Ok(_) => panic!("the client must not connect to a socket in a shared directory"),
    }

    let _ = std::fs::remove_dir_all(parent);
}

#[cfg(unix)]
#[test]
fn a_garbled_line_gets_an_error_reply_and_delivers_nothing() {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let path = test_socket_path();
    let receiver = spawn_listener(&path).expect("the test listener should start");

    let mut stream = UnixStream::connect(&path).expect("the listener should be reachable");
    stream
        .write_all(b"dance\n")
        .expect("the command line should be written");
    let mut reply = String::new();
    stream
        .read_to_string(&mut reply)
        .expect("the listener should reply");
    assert!(reply.starts_with("error:"), "{reply:?}");
    assert!(
        receiver.recv_timeout(Duration::from_millis(200)).is_err(),
        "a refused line must not deliver a message"
    );

    let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
}

#[cfg(unix)]
#[test]
fn a_refusal_from_a_running_player_is_not_reported_as_no_player() {
    let path = test_socket_path();
    let receiver = spawn_listener(&path).expect("the test listener should start");
    // Dropping the channel leaves the listener running with nowhere to
    // deliver the command, so its next reply is a refusal.
    drop(receiver);

    let failure = send(&path, Command::Play).expect_err("the listener should refuse");
    match &failure {
        SendFailure::Refused(reason) => {
            assert!(reason.contains("not accepting commands"), "{reason}");
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert!(!failure.report(&path).contains("no running player"));

    let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
}

#[cfg(unix)]
#[test]
fn sending_with_no_listener_is_an_error() {
    let path = test_socket_path();
    let failure = send(&path, Command::Play).expect_err("no listener should fail");
    assert!(matches!(failure, SendFailure::Unreachable(_)));
}

// Two launches starting while a dead player's socket is still on disk both
// probe it as stale. Without serialization, the second removes the socket the
// first has just bound, so the first player listens on an unlinked path and no
// client can reach it. Both launches are driven to the replacement point; the
// one that loses must report a live player, and the surviving path must still
// accept a connection.
#[cfg(unix)]
#[test]
fn two_launches_replacing_the_same_stale_socket_leave_one_live_listener() {
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::sync::{Arc, Barrier};
    use std::time::Duration;

    let path = test_socket_path();
    let parent = path.parent().expect("the test path has a directory");
    std::fs::create_dir_all(parent).expect("the test directory should be created");
    std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700))
        .expect("the test directory should be owner-only");
    let stale = UnixListener::bind(&path).expect("the stale socket should bind");
    // Dropping the listener closes it but leaves the socket file behind, as a
    // player that exited without cleaning up does.
    drop(stale);

    let replacement_point = Arc::new(Barrier::new(2));
    let launch = |barrier: Arc<Barrier>, delay: Duration| {
        let path = path.clone();
        std::thread::spawn(move || {
            crate::ipc::unix::bind_with_hook(&path, || {
                barrier.wait();
                // Let the other launch finish the old probe-remove-bind first,
                // so the unlocked replacement removes its freshly bound socket
                // every run instead of only when the scheduler interleaves them.
                std::thread::sleep(delay);
            })
        })
    };
    let first = launch(Arc::clone(&replacement_point), Duration::ZERO);
    let second = launch(replacement_point, Duration::from_millis(500));
    let results = [
        first.join().expect("the first launch should finish"),
        second.join().expect("the second launch should finish"),
    ];

    let mut winners = Vec::new();
    let mut failures = Vec::new();
    for result in results {
        match result {
            Ok(listener) => winners.push(listener),
            Err(error) => failures.push(error.to_string()),
        }
    }
    assert_eq!(
        winners.len(),
        1,
        "exactly one launch must keep a listening socket; losses: {failures:?}"
    );
    assert_eq!(failures.len(), 1, "one launch must lose: {failures:?}");
    assert!(
        failures[0].contains("another player is already listening at"),
        "the losing launch must refuse because a live player owns the socket: {failures:?}"
    );
    assert!(
        UnixStream::connect(&path).is_ok(),
        "the socket path must reach the launch that kept its listener"
    );
    drop(winners.pop());
    let _ = std::fs::remove_dir_all(path.parent().expect("the test path has a directory"));
}
