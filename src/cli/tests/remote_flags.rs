//! Every remote flag parses to its command.

use super::*;

#[test]
fn remote_flags_parse_to_their_commands() {
    assert_eq!(run(&["--play"]), CliAction::Remote(Command::Play));
    assert_eq!(run(&["--pause"]), CliAction::Remote(Command::Pause));
    assert_eq!(run(&["--stop"]), CliAction::Remote(Command::Stop));
    assert_eq!(run(&["--fade-stop"]), CliAction::Remote(Command::FadeStop));
    assert_eq!(run(&["--next"]), CliAction::Remote(Command::Next));
    assert_eq!(run(&["--prev"]), CliAction::Remote(Command::Previous));
    assert_eq!(
        run(&["--next-album"]),
        CliAction::Remote(Command::NextAlbum)
    );
    assert_eq!(
        run(&["--prev-album"]),
        CliAction::Remote(Command::PreviousAlbum)
    );
    assert_eq!(
        run(&["--first-track"]),
        CliAction::Remote(Command::FirstTrack)
    );
    assert_eq!(
        run(&["--last-track"]),
        CliAction::Remote(Command::LastTrack)
    );
    assert_eq!(run(&["--back-10"]), CliAction::Remote(Command::BackTen));
    assert_eq!(
        run(&["--forward-10"]),
        CliAction::Remote(Command::ForwardTen)
    );
    assert_eq!(run(&["--back"]), CliAction::Remote(Command::Back));
    assert_eq!(
        run(&["--clear-search"]),
        CliAction::Remote(Command::ClearSearch)
    );
    assert_eq!(
        run(&["--play-list", "Morning Drive"]),
        CliAction::Remote(Command::PlayList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--reload-library"]),
        CliAction::Remote(Command::ReloadLibrary)
    );
    assert_eq!(
        run(&["--clear-cache"]),
        CliAction::Remote(Command::ClearCache)
    );
    assert_eq!(
        run(&["--now-playing"]),
        CliAction::Remote(Command::NowPlaying)
    );
    assert_eq!(run(&["--shade"]), CliAction::Remote(Command::Shade));
    assert_eq!(run(&["--unshade"]), CliAction::Remote(Command::Unshade));
    assert_eq!(
        run(&["--playlist-window"]),
        CliAction::Remote(Command::PlaylistWindow)
    );
    assert_eq!(
        run(&["--playlist-window-shade"]),
        CliAction::Remote(Command::PlaylistWindowShade)
    );
    assert_eq!(
        run(&["--playlist-window-unshade"]),
        CliAction::Remote(Command::PlaylistWindowUnshade)
    );
    assert_eq!(
        run(&["--visualization-window"]),
        CliAction::Remote(Command::VisualizationWindow)
    );
    assert_eq!(
        run(&["--visualization-fullscreen"]),
        CliAction::Remote(Command::VisualizationFullscreen)
    );
    assert_eq!(
        run(&["--visualization-windowed"]),
        CliAction::Remote(Command::VisualizationWindowed)
    );
    assert_eq!(
        run(&["--equalizer"]),
        CliAction::Remote(Command::EqualizerPanel)
    );
    assert_eq!(
        run(&["--eq-processing"]),
        CliAction::Remote(Command::EqProcessing)
    );
    assert_eq!(run(&["--eq-auto"]), CliAction::Remote(Command::EqAuto));
    assert_eq!(
        run(&["--eq-preset", "Full Bass & Treble"]),
        CliAction::Remote(Command::EqPreset("Full Bass & Treble".to_string()))
    );
    assert_eq!(
        run(&["--rename-preset", "Fuzz Supreme"]),
        CliAction::Remote(Command::RenamePreset("Fuzz Supreme".to_string()))
    );
    assert_eq!(
        run(&["--reverse-browse"]),
        CliAction::Remote(Command::ReverseBrowse)
    );
    assert_eq!(
        run(&["--randomize-browse"]),
        CliAction::Remote(Command::RandomizeBrowse)
    );
    assert_eq!(
        run(&["--move-row-up"]),
        CliAction::Remote(Command::MoveRowUp)
    );
    assert_eq!(
        run(&["--move-row-down"]),
        CliAction::Remote(Command::MoveRowDown)
    );
    assert_eq!(
        run(&["--move-row-to-top"]),
        CliAction::Remote(Command::MoveRowToTop)
    );
    assert_eq!(
        run(&["--move-row-to-bottom"]),
        CliAction::Remote(Command::MoveRowToBottom)
    );
    assert_eq!(
        run(&["--move-list-up"]),
        CliAction::Remote(Command::MoveListUp)
    );
    assert_eq!(
        run(&["--move-list-down"]),
        CliAction::Remote(Command::MoveListDown)
    );
    assert_eq!(
        run(&["--move-list-to-top"]),
        CliAction::Remote(Command::MoveListToTop)
    );
    assert_eq!(
        run(&["--move-list-to-bottom"]),
        CliAction::Remote(Command::MoveListToBottom)
    );
    assert_eq!(
        run(&["--delete-list"]),
        CliAction::Remote(Command::DeleteList)
    );
    assert_eq!(
        run(&["--rename-list", "Morning Drive"]),
        CliAction::Remote(Command::RenameList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--add-all-to-list", "Morning Drive"]),
        CliAction::Remote(Command::AddAllToList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--add-current-to-list", "Morning Drive"]),
        CliAction::Remote(Command::AddCurrentToList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--add-album-to-list", "Morning Drive"]),
        CliAction::Remote(Command::AddAlbumToList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--add-artist-to-list", "Morning Drive"]),
        CliAction::Remote(Command::AddArtistToList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--add-list-to-list", "Morning Drive"]),
        CliAction::Remote(Command::AddListToList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--add-group-to-list", "Morning Drive"]),
        CliAction::Remote(Command::AddGroupToList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--move-selection-up"]),
        CliAction::Remote(Command::MoveSelectionUp)
    );
    assert_eq!(
        run(&["--move-selection-down"]),
        CliAction::Remote(Command::MoveSelectionDown)
    );
    assert_eq!(
        run(&["--open-selected"]),
        CliAction::Remote(Command::OpenSelected)
    );
    assert_eq!(
        run(&["--open-browse-context"]),
        CliAction::Remote(Command::OpenBrowseContext)
    );
    assert_eq!(
        run(&["--scroll-top"]),
        CliAction::Remote(Command::ScrollTop)
    );
    assert_eq!(
        run(&["--scroll-bottom"]),
        CliAction::Remote(Command::ScrollBottom)
    );
    assert_eq!(
        run(&["--scroll-page-up"]),
        CliAction::Remote(Command::ScrollPageUp)
    );
    assert_eq!(
        run(&["--scroll-page-down"]),
        CliAction::Remote(Command::ScrollPageDown)
    );
    for name in ViewName::ALL {
        assert_eq!(
            run(&["--view", name.key()]),
            CliAction::Remote(Command::View(name)),
            "{}",
            name.key()
        );
    }
    assert_eq!(
        run(&["--library"]),
        CliAction::Remote(Command::LibraryPanel)
    );
    assert_eq!(run(&["--options"]), CliAction::Remote(Command::OptionsMenu));
    assert_eq!(run(&["--sort-menu"]), CliAction::Remote(Command::SortMenu));
    assert_eq!(run(&["--save-list"]), CliAction::Remote(Command::SaveList));
    assert_eq!(
        run(&["--save-list-as", "  Morning Drive  "]),
        CliAction::Remote(Command::SaveListAs("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--save-preset"]),
        CliAction::Remote(Command::SavePreset)
    );
    assert_eq!(
        run(&["--save-preset-as", "My Studio"]),
        CliAction::Remote(Command::SavePresetAs("My Studio".to_string()))
    );
    assert_eq!(
        run(&["--delete-preset", "My Studio"]),
        CliAction::Remote(Command::DeletePreset("My Studio".to_string()))
    );
    assert_eq!(
        run(&["--remove-selected"]),
        CliAction::Remote(Command::RemoveSelected)
    );
    assert_eq!(
        run(&["--play-album"]),
        CliAction::Remote(Command::PlayAlbum)
    );
    assert_eq!(
        run(&["--play-artist"]),
        CliAction::Remote(Command::PlayArtist)
    );
    assert_eq!(
        run(&["--play-group"]),
        CliAction::Remote(Command::PlayGroup)
    );
    assert_eq!(run(&["--play-next"]), CliAction::Remote(Command::PlayNext));
    assert_eq!(
        run(&["--remove-all"]),
        CliAction::Remote(Command::RemoveAll)
    );
    assert_eq!(
        run(&["--remove-duplicates"]),
        CliAction::Remote(Command::RemoveDuplicates)
    );
    assert_eq!(run(&["--crop"]), CliAction::Remote(Command::Crop));
    assert_eq!(run(&["--file-info"]), CliAction::Remote(Command::FileInfo));
    assert_eq!(
        run(&["--set-note", "Great take"]),
        CliAction::Remote(Command::SetNote("Great take".to_string()))
    );
    assert_eq!(
        run(&["--clear-note"]),
        CliAction::Remote(Command::ClearNote)
    );
    assert_eq!(
        run(&["--set-title-format", "%a - %t"]),
        CliAction::Remote(Command::SetTitleFormat("%a - %t".to_string()))
    );
    assert_eq!(
        run(&["--clear-title-format"]),
        CliAction::Remote(Command::ClearTitleFormat)
    );
    assert_eq!(
        run(&["--set-output-device", "Headphones"]),
        CliAction::Remote(Command::SetOutputDevice("Headphones".to_string()))
    );
    assert_eq!(
        run(&["--clear-output-device"]),
        CliAction::Remote(Command::ClearOutputDevice)
    );
    assert_eq!(
        run(&["--set-skin", "/packs/classic.wsz"]),
        CliAction::Remote(Command::SetSkin("/packs/classic.wsz".to_string()))
    );
    assert_eq!(
        run(&["--clear-skin"]),
        CliAction::Remote(Command::ClearSkin)
    );
    assert_eq!(
        run(&["--preferences"]),
        CliAction::Remote(Command::Preferences)
    );
    assert_eq!(run(&["--sign-out"]), CliAction::Remote(Command::SignOut));
    assert_eq!(run(&["--jump-time"]), CliAction::Remote(Command::JumpTime));
    assert_eq!(run(&["--jump-file"]), CliAction::Remote(Command::JumpFile));
    assert_eq!(run(&["--about"]), CliAction::Remote(Command::About));
    assert_eq!(run(&["--bookmarks"]), CliAction::Remote(Command::Bookmarks));
    assert_eq!(
        run(&["--clear-bookmarks"]),
        CliAction::Remote(Command::ClearBookmarks)
    );
    assert_eq!(
        run(&["--reset-keys"]),
        CliAction::Remote(Command::ResetKeys)
    );
    assert_eq!(
        run(&["--set-key", "next=j"]),
        CliAction::Remote(Command::SetKey("next=j".to_string()))
    );
    assert_eq!(
        run(&["--bookmark", "https://radio.example/live"]),
        CliAction::Remote(Command::Bookmark("https://radio.example/live".to_string()))
    );
    assert_eq!(
        run(&["--delete-bookmark", "https://radio.example/live"]),
        CliAction::Remote(Command::DeleteBookmark(
            "https://radio.example/live".to_string()
        ))
    );
    assert_eq!(run(&["--repeat"]), CliAction::Remote(Command::Repeat));
    assert_eq!(run(&["--shuffle"]), CliAction::Remote(Command::Shuffle));
    assert_eq!(
        run(&["--stop-after-current"]),
        CliAction::Remote(Command::StopAfterCurrent)
    );
    assert_eq!(
        run(&["--manual-advance"]),
        CliAction::Remote(Command::ManualAdvance)
    );
    assert_eq!(
        run(&["--always-on-top"]),
        CliAction::Remote(Command::AlwaysOnTop)
    );
    assert_eq!(
        run(&["--time-display"]),
        CliAction::Remote(Command::TimeDisplay)
    );
    assert_eq!(
        run(&["--autoscroll"]),
        CliAction::Remote(Command::Autoscroll)
    );
    assert_eq!(run(&["--volume-up"]), CliAction::Remote(Command::VolumeUp));
    assert_eq!(
        run(&["--volume-down"]),
        CliAction::Remote(Command::VolumeDown)
    );
    assert_eq!(
        run(&["--balance-left"]),
        CliAction::Remote(Command::BalanceLeft)
    );
    assert_eq!(
        run(&["--balance-right"]),
        CliAction::Remote(Command::BalanceRight)
    );
    assert_eq!(run(&["--seek-back"]), CliAction::Remote(Command::SeekBack));
    assert_eq!(
        run(&["--select-row", "1"]),
        CliAction::Remote(Command::SelectRow(1))
    );
    assert_eq!(
        run(&["--select-row", "3"]),
        CliAction::Remote(Command::SelectRow(3))
    );
    assert_eq!(
        run(&["--seek-forward"]),
        CliAction::Remote(Command::SeekForward)
    );
    assert_eq!(
        run(&["--search", "echo"]),
        CliAction::Remote(Command::Search("echo".to_string()))
    );
    assert_eq!(
        run(&["--catalog-search", "catalog hit"]),
        CliAction::Remote(Command::CatalogSearch("catalog hit".to_string()))
    );
}

// The query flag takes no argument: an argument after it is the existing
// extra-argument report naming both the flag and the argument, never an
// unrecognized-argument report, and a near miss names --now-playing as the
// likely intended flag through the existing suggestion machinery.
#[test]
fn the_now_playing_flag_takes_no_argument_and_is_suggested_on_a_near_miss() {
    assert_eq!(
        run(&["--now-playing", "extra"]),
        CliAction::ExtraArgument {
            flag: "--now-playing".into(),
            extra: "extra".into(),
        }
    );
    let text = unrecognized_text("--now-plaiing");
    assert!(text.contains("did you mean \"--now-playing\""), "{text}");
    assert_eq!(text.lines().count(), 2);
}
