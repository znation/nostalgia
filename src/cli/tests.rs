use std::ffi::OsString;

use crate::ipc::{Command, SortField, ViewName};
use crate::settings::VisualizerMode;

use super::*;

fn run(args: &[&str]) -> CliAction {
    parse(args.iter().map(OsString::from))
}

#[test]
fn no_arguments_runs_the_player() {
    assert_eq!(run(&[]), CliAction::Run);
}

#[test]
fn version_flags_print_the_version() {
    assert_eq!(run(&["--version"]), CliAction::PrintVersion);
    assert_eq!(run(&["-V"]), CliAction::PrintVersion);
}

#[test]
fn help_flags_print_the_help() {
    assert_eq!(run(&["--help"]), CliAction::PrintHelp);
    assert_eq!(run(&["-h"]), CliAction::PrintHelp);
}

#[test]
fn an_unknown_argument_is_unrecognized() {
    assert_eq!(run(&["--hlep"]), CliAction::Unrecognized("--hlep".into()));
    assert_eq!(
        run(&["song.mp3"]),
        CliAction::Unrecognized("song.mp3".into())
    );
}

#[test]
fn a_second_argument_is_extra_not_unrecognized() {
    assert_eq!(
        run(&["--help", "--version"]),
        CliAction::ExtraArgument {
            flag: "--help".into(),
            extra: "--version".into(),
        }
    );
    assert_eq!(
        run(&["-V", "extra"]),
        CliAction::ExtraArgument {
            flag: "-V".into(),
            extra: "extra".into(),
        }
    );
}

#[cfg(unix)]
#[test]
fn a_non_utf8_argument_is_reported_lossily() {
    use std::os::unix::ffi::OsStringExt;
    let arg = OsString::from_vec(vec![0x66, 0xff]);
    assert_eq!(
        parse([arg]),
        CliAction::Unrecognized("f\u{FFFD}".to_string())
    );
}

#[test]
fn version_text_names_the_package_version() {
    assert_eq!(
        VERSION_TEXT,
        format!("nostalgia {}", env!("CARGO_PKG_VERSION"))
    );
}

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
    assert_eq!(run(&["--jump-time"]), CliAction::Remote(Command::JumpTime));
    assert_eq!(run(&["--jump-file"]), CliAction::Remote(Command::JumpFile));
    assert_eq!(run(&["--about"]), CliAction::Remote(Command::About));
    assert_eq!(run(&["--bookmarks"]), CliAction::Remote(Command::Bookmarks));
    assert_eq!(
        run(&["--clear-bookmarks"]),
        CliAction::Remote(Command::ClearBookmarks)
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

#[test]
fn quit_flag_parses_to_the_quit_command() {
    assert_eq!(run(&["--quit"]), CliAction::Remote(Command::Quit));
}

#[test]
fn dismiss_flag_parses_to_the_dismiss_command() {
    assert_eq!(run(&["--dismiss"]), CliAction::Remote(Command::Dismiss));
}

#[test]
fn volume_takes_a_whole_number_from_zero_to_one_hundred() {
    assert_eq!(
        run(&["--volume", "0"]),
        CliAction::Remote(Command::Volume(0))
    );
    assert_eq!(
        run(&["--volume", "100"]),
        CliAction::Remote(Command::Volume(100))
    );
    for value in ["101", "-1", "loud", "12.5"] {
        assert_eq!(
            run(&["--volume", value]),
            CliAction::VolumeArgument(Some(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(run(&["--volume"]), CliAction::VolumeArgument(None));
}

#[test]
fn balance_takes_a_whole_number_from_zero_to_one_hundred() {
    assert_eq!(
        run(&["--balance", "0"]),
        CliAction::Remote(Command::Balance(0))
    );
    assert_eq!(
        run(&["--balance", "50"]),
        CliAction::Remote(Command::Balance(50))
    );
    assert_eq!(
        run(&["--balance", "100"]),
        CliAction::Remote(Command::Balance(100))
    );
    for value in ["101", "255", "-1", "center", "12.5"] {
        assert_eq!(
            run(&["--balance", value]),
            CliAction::BalanceArgument(Some(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(run(&["--balance"]), CliAction::BalanceArgument(None));
}

#[test]
fn eq_preamp_takes_a_whole_number_of_decibels_from_minus_twelve_to_twelve() {
    assert_eq!(
        run(&["--eq-preamp", "-12"]),
        CliAction::Remote(Command::EqPreamp(-12))
    );
    assert_eq!(
        run(&["--eq-preamp", "0"]),
        CliAction::Remote(Command::EqPreamp(0))
    );
    assert_eq!(
        run(&["--eq-preamp", "12"]),
        CliAction::Remote(Command::EqPreamp(12))
    );
    for value in ["13", "-13", "loud", "3.5"] {
        assert_eq!(
            run(&["--eq-preamp", value]),
            CliAction::EqPreampArgument(Some(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(run(&["--eq-preamp"]), CliAction::EqPreampArgument(None));
    assert_eq!(
        run(&["--eq-preamp", "3", "extra"]),
        CliAction::ExtraArgument {
            flag: "--eq-preamp".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn eq_band_takes_a_one_based_band_and_a_whole_number_of_decibels() {
    assert_eq!(
        run(&["--eq-band", "1", "-12"]),
        CliAction::Remote(Command::EqBand(0, -12))
    );
    assert_eq!(
        run(&["--eq-band", "4", "3"]),
        CliAction::Remote(Command::EqBand(3, 3))
    );
    assert_eq!(
        run(&["--eq-band", "10", "12"]),
        CliAction::Remote(Command::EqBand(9, 12))
    );
    for band in ["0", "11", "loud"] {
        assert_eq!(
            run(&["--eq-band", band, "3"]),
            CliAction::EqBandArgument(EqBandProblem::Band(Some(band.to_string()))),
            "{band}"
        );
    }
    for gain in ["13", "-13", "loud", "3.5"] {
        assert_eq!(
            run(&["--eq-band", "4", gain]),
            CliAction::EqBandArgument(EqBandProblem::Gain(Some(gain.to_string()))),
            "{gain}"
        );
    }
    assert_eq!(
        run(&["--eq-band"]),
        CliAction::EqBandArgument(EqBandProblem::Band(None))
    );
    assert_eq!(
        run(&["--eq-band", "4"]),
        CliAction::EqBandArgument(EqBandProblem::Gain(None))
    );
    assert_eq!(
        run(&["--eq-band", "4", "3", "extra"]),
        CliAction::ExtraArgument {
            flag: "--eq-band".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn eq_bands_flag_takes_one_whole_db_value() {
    for gain in [-12, 0, 3, 12] {
        assert_eq!(
            run(&["--eq-bands", &gain.to_string()]),
            CliAction::Remote(Command::EqBands(gain)),
            "{gain}"
        );
    }
    for value in ["13", "-13", "1.5", "loud"] {
        assert_eq!(
            run(&["--eq-bands", value]),
            CliAction::EqBandsArgument(Some(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(run(&["--eq-bands"]), CliAction::EqBandsArgument(None));
    assert_eq!(
        run(&["--eq-bands", "3", "extra"]),
        CliAction::ExtraArgument {
            flag: "--eq-bands".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn eq_bands_argument_text_names_the_rule_and_the_typed_value() {
    let missing = eq_bands_argument_text(&None);
    assert!(missing.contains("--eq-bands"));
    assert!(
        missing.contains("-12") && missing.contains("12"),
        "{missing}"
    );
    assert_eq!(missing.lines().count(), 2, "{missing}");
    let refused = eq_bands_argument_text(&Some("13".to_string()));
    assert!(refused.contains("--eq-bands"));
    assert!(refused.contains("\"13\""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn eq_argument_texts_name_the_flag_and_the_range_in_two_lines() {
    let missing = eq_preamp_argument_text(&None);
    assert!(missing.contains("--eq-preamp"), "{missing}");
    assert!(missing.contains("-12 to 12"), "{missing}");
    assert_eq!(missing.lines().count(), 2);
    let refused = eq_preamp_argument_text(&Some("loud".to_string()));
    assert!(refused.contains("--eq-preamp"), "{refused}");
    assert!(refused.contains("-12 to 12"), "{refused}");
    assert!(refused.contains("\"loud\""), "{refused}");
    assert_eq!(refused.lines().count(), 2);

    let missing = eq_band_argument_text(&EqBandProblem::Band(None));
    assert!(missing.contains("--eq-band"), "{missing}");
    assert!(missing.contains("band number from 1 to 10"), "{missing}");
    assert!(missing.contains("-12 to 12"), "{missing}");
    assert_eq!(missing.lines().count(), 2);
    let refused = eq_band_argument_text(&EqBandProblem::Band(Some("loud".to_string())));
    assert!(refused.contains("--eq-band band"), "{refused}");
    assert!(refused.contains("1 to 10"), "{refused}");
    assert!(refused.contains("\"loud\""), "{refused}");
    assert_eq!(refused.lines().count(), 2);

    let missing = eq_band_argument_text(&EqBandProblem::Gain(None));
    assert!(missing.contains("--eq-band"), "{missing}");
    assert!(missing.contains("gain after the band"), "{missing}");
    assert!(missing.contains("-12 to 12"), "{missing}");
    assert_eq!(missing.lines().count(), 2);
    let refused = eq_band_argument_text(&EqBandProblem::Gain(Some("13".to_string())));
    assert!(refused.contains("--eq-band gain"), "{refused}");
    assert!(refused.contains("-12 to 12"), "{refused}");
    assert!(refused.contains("\"13\""), "{refused}");
    assert_eq!(refused.lines().count(), 2);
}

#[test]
fn seek_takes_a_non_negative_whole_number_of_seconds() {
    assert_eq!(run(&["--seek", "0"]), CliAction::Remote(Command::Seek(0)));
    assert_eq!(run(&["--seek", "42"]), CliAction::Remote(Command::Seek(42)));
    assert_eq!(
        run(&["--seek", "18446744073709551615"]),
        CliAction::Remote(Command::Seek(u64::MAX))
    );
    for value in ["1:35", "-1", "loud", "12.5"] {
        assert_eq!(
            run(&["--seek", value]),
            CliAction::SeekArgument(Some(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(run(&["--seek"]), CliAction::SeekArgument(None));
}

#[test]
fn select_row_takes_a_whole_number_from_one_up() {
    assert_eq!(
        run(&["--select-row", "1"]),
        CliAction::Remote(Command::SelectRow(1))
    );
    assert_eq!(
        run(&["--select-row", "42"]),
        CliAction::Remote(Command::SelectRow(42))
    );
    for value in ["0", "-2", "1.5", "abc"] {
        assert_eq!(
            run(&["--select-row", value]),
            CliAction::SelectRowArgument(Some(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(run(&["--select-row"]), CliAction::SelectRowArgument(None));
}

#[test]
fn fade_out_takes_a_whole_number_from_one_to_ten() {
    assert_eq!(
        run(&["--fade-out", "1"]),
        CliAction::Remote(Command::FadeOut(1))
    );
    assert_eq!(
        run(&["--fade-out", "5"]),
        CliAction::Remote(Command::FadeOut(5))
    );
    assert_eq!(
        run(&["--fade-out", "10"]),
        CliAction::Remote(Command::FadeOut(10))
    );
    for value in ["0", "11", "1.5", "soon", "256"] {
        assert_eq!(
            run(&["--fade-out", value]),
            CliAction::FadeOutArgument(Some(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(run(&["--fade-out"]), CliAction::FadeOutArgument(None));
}

#[test]
fn visualizer_takes_one_of_the_three_saved_mode_words() {
    assert_eq!(
        run(&["--visualizer", "spectrum"]),
        CliAction::Remote(Command::Visualizer(VisualizerMode::Spectrum))
    );
    assert_eq!(
        run(&["--visualizer", "scope"]),
        CliAction::Remote(Command::Visualizer(VisualizerMode::Scope))
    );
    assert_eq!(
        run(&["--visualizer", "off"]),
        CliAction::Remote(Command::Visualizer(VisualizerMode::Off))
    );
    for value in ["loud", "Spectrum", "spectrum,scope", ""] {
        assert_eq!(
            run(&["--visualizer", value]),
            CliAction::VisualizerArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
    assert_eq!(run(&["--visualizer"]), CliAction::VisualizerArgument(None));
}

#[test]
fn view_takes_one_of_the_eight_root_names() {
    for name in ViewName::ALL {
        assert_eq!(
            run(&["--view", name.key()]),
            CliAction::Remote(Command::View(name)),
            "{}",
            name.key()
        );
    }
    for value in ["songs", "Genres", "all_songs", ""] {
        assert_eq!(
            run(&["--view", value]),
            CliAction::ViewArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
    assert_eq!(run(&["--view"]), CliAction::ViewArgument(None));
}

#[test]
fn sort_flags_carry_the_field_and_direction() {
    for field in SortField::ALL {
        assert_eq!(
            run(&["--sort", field.key()]),
            CliAction::Remote(Command::Sort(field)),
            "{}",
            field.key()
        );
        assert_eq!(
            run(&["--sort-desc", field.key()]),
            CliAction::Remote(Command::SortDescending(field)),
            "{}",
            field.key()
        );
    }
    for flag in ["--sort", "--sort-desc"] {
        assert_eq!(
            run(&[flag]),
            CliAction::SortArgument {
                flag: flag.to_string(),
                value: None,
            }
        );
        for value in ["tempo", "Artist", "track-number", ""] {
            assert_eq!(
                run(&[flag, value]),
                CliAction::SortArgument {
                    flag: flag.to_string(),
                    value: Some(value.to_string()),
                },
                "{flag} {value:?}"
            );
        }
        assert_eq!(
            run(&[flag, "artist", "desc"]),
            CliAction::ExtraArgument {
                flag: flag.to_string(),
                extra: "desc".to_string(),
            }
        );
    }
}

#[test]
fn sort_argument_text_names_the_flag_rule_and_the_typed_value() {
    for flag in ["--sort", "--sort-desc"] {
        let missing = sort_argument_text(flag, &None);
        assert!(missing.contains(flag), "{missing}");
        for word in ["name", "artist", "album", "track", "length", "year"] {
            assert!(missing.contains(word), "{missing}");
        }
        assert_eq!(missing.lines().count(), 2, "{missing}");
        let refused = sort_argument_text(flag, &Some("tempo".to_string()));
        assert!(refused.contains(flag), "{refused}");
        assert!(refused.contains("\"tempo\""), "{refused}");
        assert!(refused.contains("year"), "{refused}");
        assert_eq!(refused.lines().count(), 2, "{refused}");
    }
}

#[test]
fn play_url_takes_one_non_empty_url() {
    assert_eq!(
        run(&["--play-url", "https://example.com/live.mp3"]),
        CliAction::Remote(Command::PlayUrl("https://example.com/live.mp3".to_string()))
    );
    assert_eq!(run(&["--play-url"]), CliAction::PlayUrlArgument(None));
    for value in ["", "   ", "\t"] {
        assert_eq!(
            run(&["--play-url", value]),
            CliAction::PlayUrlArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn delete_bookmark_takes_one_non_empty_url() {
    assert_eq!(
        run(&["--delete-bookmark", "  https://radio.example/live  "]),
        CliAction::Remote(Command::DeleteBookmark(
            "https://radio.example/live".to_string()
        ))
    );
    assert_eq!(
        run(&["--delete-bookmark"]),
        CliAction::DeleteBookmarkArgument(None)
    );
    for value in ["", "   ", "\t"] {
        assert_eq!(
            run(&["--delete-bookmark", value]),
            CliAction::DeleteBookmarkArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
    for value in [
        "https://radio.example/a\nb",
        "https://radio.example/a\rb",
        "https://radio.example/a\tb",
        "https://radio.example/a\u{7f}b",
    ] {
        assert_eq!(
            run(&["--delete-bookmark", value]),
            CliAction::DeleteBookmarkArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

// The listener's parser trims the URL off the wire line and echoes the
// trimmed `ok`, so the client must build the command from the trimmed URL;
// otherwise a padded URL plays but the client reports it as refused. Inner
// spaces are part of the URL and survive.
#[test]
fn play_url_trims_surrounding_whitespace_from_the_url() {
    assert_eq!(
        run(&["--play-url", "  https://example.com/live.mp3  "]),
        CliAction::Remote(Command::PlayUrl("https://example.com/live.mp3".to_string()))
    );
    assert_eq!(
        run(&["--play-url", "\thttps://example.com/a b\t\n"]),
        CliAction::Remote(Command::PlayUrl("https://example.com/a b".to_string()))
    );
}

// The socket protocol carries one command per line, so a URL containing a
// control character (a newline especially) cannot round-trip: the listener
// would act on the part before the newline while the client compared the
// whole URL with the echoed `ok` and reported the command refused.
#[test]
fn play_url_refuses_control_characters_inside_the_url() {
    for value in [
        "https://example.com/a\nb",
        "https://example.com/a\rb",
        "https://example.com/a\tb",
        "https://example.com/a\u{7f}b",
    ] {
        assert_eq!(
            run(&["--play-url", value]),
            CliAction::PlayUrlArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn bookmark_takes_one_non_blank_url_with_no_control_characters() {
    assert_eq!(
        run(&["--bookmark", "https://radio.example/live"]),
        CliAction::Remote(Command::Bookmark("https://radio.example/live".to_string()))
    );
    assert_eq!(run(&["--bookmark"]), CliAction::BookmarkArgument(None));
    for value in ["", "   ", "\t"] {
        assert_eq!(
            run(&["--bookmark", value]),
            CliAction::BookmarkArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
    assert_eq!(
        run(&["--bookmark", "  https://radio.example/live  "]),
        CliAction::Remote(Command::Bookmark("https://radio.example/live".to_string()))
    );
    for value in [
        "https://radio.example/a\nb",
        "https://radio.example/a\rb",
        "https://radio.example/a\tb",
        "https://radio.example/a\u{7f}b",
    ] {
        assert_eq!(
            run(&["--bookmark", value]),
            CliAction::BookmarkArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn eq_preset_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--eq-preset", "  Full Bass & Treble  "]),
        CliAction::Remote(Command::EqPreset("Full Bass & Treble".to_string()))
    );
    assert_eq!(
        run(&["--eq-preset", "rock"]),
        CliAction::Remote(Command::EqPreset("rock".to_string()))
    );
    assert_eq!(run(&["--eq-preset"]), CliAction::EqPresetArgument(None));
    for value in ["", "   ", "\t", "Rock\tPop", "Rock\nPop"] {
        assert_eq!(
            run(&["--eq-preset", value]),
            CliAction::EqPresetArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn rename_preset_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--rename-preset", "  Fuzz Supreme  "]),
        CliAction::Remote(Command::RenamePreset("Fuzz Supreme".to_string()))
    );
    assert_eq!(
        run(&["--rename-preset", "fuzz supreme"]),
        CliAction::Remote(Command::RenamePreset("fuzz supreme".to_string()))
    );
    assert_eq!(
        run(&["--rename-preset"]),
        CliAction::RenamePresetArgument(None)
    );
    for value in ["", "   ", "\t", "Fuzz\tSupreme", "Fuzz\nSupreme"] {
        assert_eq!(
            run(&["--rename-preset", value]),
            CliAction::RenamePresetArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn rename_preset_argument_text_names_the_rule_and_the_typed_value() {
    let missing = rename_preset_argument_text(&None);
    assert!(missing.contains("--rename-preset"));
    assert!(missing.contains("preset name"), "{missing}");
    let refused = rename_preset_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--rename-preset"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn eq_preset_argument_text_names_the_rule_and_the_typed_value() {
    let missing = eq_preset_argument_text(&None);
    assert!(missing.contains("--eq-preset"));
    assert!(missing.contains("preset name"), "{missing}");
    let refused = eq_preset_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--eq-preset"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn delete_preset_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--delete-preset", "  My Studio  "]),
        CliAction::Remote(Command::DeletePreset("My Studio".to_string()))
    );
    assert_eq!(
        run(&["--delete-preset", "My Studio?"]),
        CliAction::Remote(Command::DeletePreset("My Studio?".to_string()))
    );
    assert_eq!(
        run(&["--delete-preset"]),
        CliAction::DeletePresetArgument(None)
    );
    for value in ["", "   ", "\t", "My\tStudio", "My\nStudio"] {
        assert_eq!(
            run(&["--delete-preset", value]),
            CliAction::DeletePresetArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn delete_preset_argument_text_names_the_rule_and_the_typed_value() {
    let missing = delete_preset_argument_text(&None);
    assert!(missing.contains("--delete-preset"));
    assert!(missing.contains("preset name"), "{missing}");
    let refused = delete_preset_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--delete-preset"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn open_list_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--open-list", "  Morning Drive  "]),
        CliAction::Remote(Command::OpenList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--open-list", "Morning Drive?"]),
        CliAction::Remote(Command::OpenList("Morning Drive?".to_string()))
    );
    assert_eq!(run(&["--open-list"]), CliAction::OpenListArgument(None));
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--open-list", value]),
            CliAction::OpenListArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn play_list_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--play-list", "  Morning Drive  "]),
        CliAction::Remote(Command::PlayList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--play-list", "Morning Drive?"]),
        CliAction::Remote(Command::PlayList("Morning Drive?".to_string()))
    );
    assert_eq!(run(&["--play-list"]), CliAction::PlayListArgument(None));
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--play-list", value]),
            CliAction::PlayListArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn play_list_argument_text_names_the_rule_and_the_typed_value() {
    let missing = play_list_argument_text(&None);
    assert!(missing.contains("--play-list"));
    assert!(missing.contains("saved list name"), "{missing}");
    let refused = play_list_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--play-list"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn add_to_list_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--add-to-list", "  Morning Drive  "]),
        CliAction::Remote(Command::AddToList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--add-to-list", "Morning Drive?"]),
        CliAction::Remote(Command::AddToList("Morning Drive?".to_string()))
    );
    assert_eq!(run(&["--add-to-list"]), CliAction::AddToListArgument(None));
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--add-to-list", value]),
            CliAction::AddToListArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn add_to_list_argument_text_names_the_rule_and_the_typed_value() {
    let missing = add_to_list_argument_text(&None);
    assert!(missing.contains("--add-to-list"));
    assert!(missing.contains("saved list name"), "{missing}");
    let refused = add_to_list_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--add-to-list"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn add_current_to_list_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--add-current-to-list", "  Morning Drive  "]),
        CliAction::Remote(Command::AddCurrentToList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--add-current-to-list", "Morning Drive?"]),
        CliAction::Remote(Command::AddCurrentToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        run(&["--add-current-to-list"]),
        CliAction::AddCurrentToListArgument(None)
    );
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--add-current-to-list", value]),
            CliAction::AddCurrentToListArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn add_current_to_list_argument_text_names_the_rule_and_the_typed_value() {
    let missing = add_current_to_list_argument_text(&None);
    assert!(missing.contains("--add-current-to-list"));
    assert!(missing.contains("saved list name"), "{missing}");
    let refused = add_current_to_list_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--add-current-to-list"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn add_all_to_list_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--add-all-to-list", "  Morning Drive  "]),
        CliAction::Remote(Command::AddAllToList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--add-all-to-list", "Morning Drive?"]),
        CliAction::Remote(Command::AddAllToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        run(&["--add-all-to-list"]),
        CliAction::AddAllToListArgument(None)
    );
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--add-all-to-list", value]),
            CliAction::AddAllToListArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn add_all_to_list_argument_text_names_the_rule_and_the_typed_value() {
    let missing = add_all_to_list_argument_text(&None);
    assert!(missing.contains("--add-all-to-list"));
    assert!(missing.contains("saved list name"), "{missing}");
    let refused = add_all_to_list_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--add-all-to-list"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn add_album_to_list_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--add-album-to-list", "  Morning Drive  "]),
        CliAction::Remote(Command::AddAlbumToList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--add-album-to-list", "Morning Drive?"]),
        CliAction::Remote(Command::AddAlbumToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        run(&["--add-album-to-list"]),
        CliAction::AddAlbumToListArgument(None)
    );
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--add-album-to-list", value]),
            CliAction::AddAlbumToListArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn add_album_to_list_argument_text_names_the_rule_and_the_typed_value() {
    let missing = add_album_to_list_argument_text(&None);
    assert!(missing.contains("--add-album-to-list"));
    assert!(missing.contains("saved list name"), "{missing}");
    let refused = add_album_to_list_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--add-album-to-list"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn add_artist_to_list_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--add-artist-to-list", "  Morning Drive  "]),
        CliAction::Remote(Command::AddArtistToList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--add-artist-to-list", "Morning Drive?"]),
        CliAction::Remote(Command::AddArtistToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        run(&["--add-artist-to-list"]),
        CliAction::AddArtistToListArgument(None)
    );
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--add-artist-to-list", value]),
            CliAction::AddArtistToListArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn add_artist_to_list_argument_text_names_the_rule_and_the_typed_value() {
    let missing = add_artist_to_list_argument_text(&None);
    assert!(missing.contains("--add-artist-to-list"));
    assert!(missing.contains("saved list name"), "{missing}");
    let refused = add_artist_to_list_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--add-artist-to-list"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn add_list_to_list_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--add-list-to-list", "  Morning Drive  "]),
        CliAction::Remote(Command::AddListToList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--add-list-to-list", "Morning Drive?"]),
        CliAction::Remote(Command::AddListToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        run(&["--add-list-to-list"]),
        CliAction::AddListToListArgument(None)
    );
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--add-list-to-list", value]),
            CliAction::AddListToListArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn add_list_to_list_argument_text_names_the_rule_and_the_typed_value() {
    let missing = add_list_to_list_argument_text(&None);
    assert!(missing.contains("--add-list-to-list"));
    assert!(missing.contains("saved list name"), "{missing}");
    let refused = add_list_to_list_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--add-list-to-list"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn add_group_to_list_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--add-group-to-list", "  Morning Drive  "]),
        CliAction::Remote(Command::AddGroupToList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--add-group-to-list", "Morning Drive?"]),
        CliAction::Remote(Command::AddGroupToList("Morning Drive?".to_string()))
    );
    assert_eq!(
        run(&["--add-group-to-list"]),
        CliAction::AddGroupToListArgument(None)
    );
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--add-group-to-list", value]),
            CliAction::AddGroupToListArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn add_group_to_list_argument_text_names_the_rule_and_the_typed_value() {
    let missing = add_group_to_list_argument_text(&None);
    assert!(missing.contains("--add-group-to-list"));
    assert!(missing.contains("saved list name"), "{missing}");
    let refused = add_group_to_list_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--add-group-to-list"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn rename_list_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--rename-list", "  Commute  "]),
        CliAction::Remote(Command::RenameList("Commute".to_string()))
    );
    assert_eq!(
        run(&["--rename-list", "Evening Drive?"]),
        CliAction::Remote(Command::RenameList("Evening Drive?".to_string()))
    );
    assert_eq!(run(&["--rename-list"]), CliAction::RenameListArgument(None));
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--rename-list", value]),
            CliAction::RenameListArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn rename_list_argument_text_names_the_rule_and_the_typed_value() {
    let missing = rename_list_argument_text(&None);
    assert!(missing.contains("--rename-list"));
    assert!(missing.contains("saved list name"), "{missing}");
    let refused = rename_list_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--rename-list"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn open_list_argument_text_names_the_rule_and_the_typed_value() {
    let missing = open_list_argument_text(&None);
    assert!(missing.contains("--open-list"));
    assert!(missing.contains("saved list name"), "{missing}");
    let refused = open_list_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--open-list"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn save_list_as_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--save-list-as", "  Morning Drive  "]),
        CliAction::Remote(Command::SaveListAs("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--save-list-as", "Morning Drive?"]),
        CliAction::Remote(Command::SaveListAs("Morning Drive?".to_string()))
    );
    assert_eq!(
        run(&["--save-list-as"]),
        CliAction::SaveListAsArgument(None)
    );
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--save-list-as", value]),
            CliAction::SaveListAsArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn save_list_as_argument_text_names_the_rule_and_the_typed_value() {
    let missing = save_list_as_argument_text(&None);
    assert!(missing.contains("--save-list-as"));
    assert!(missing.contains("saved list name"), "{missing}");
    let refused = save_list_as_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--save-list-as"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn save_preset_as_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--save-preset-as", "  My Studio  "]),
        CliAction::Remote(Command::SavePresetAs("My Studio".to_string()))
    );
    assert_eq!(
        run(&["--save-preset-as", "My Studio?"]),
        CliAction::Remote(Command::SavePresetAs("My Studio?".to_string()))
    );
    assert_eq!(
        run(&["--save-preset-as"]),
        CliAction::SavePresetAsArgument(None)
    );
    for value in ["", "   ", "\t", "My\tStudio", "My\nStudio"] {
        assert_eq!(
            run(&["--save-preset-as", value]),
            CliAction::SavePresetAsArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn save_preset_as_argument_text_names_the_rule_and_the_typed_value() {
    let missing = save_preset_as_argument_text(&None);
    assert!(missing.contains("--save-preset-as"));
    assert!(missing.contains("preset name"), "{missing}");
    let refused = save_preset_as_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--save-preset-as"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn set_note_takes_one_non_blank_note() {
    assert_eq!(
        run(&["--set-note", "  Great take!  "]),
        CliAction::Remote(Command::SetNote("Great take!".to_string()))
    );
    assert_eq!(
        run(&["--set-note", "Great take?"]),
        CliAction::Remote(Command::SetNote("Great take?".to_string()))
    );
    assert_eq!(run(&["--set-note"]), CliAction::SetNoteArgument(None));
    for value in ["", "   ", "\t", "Great\ttake", "Great\ntake"] {
        assert_eq!(
            run(&["--set-note", value]),
            CliAction::SetNoteArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn set_note_argument_text_names_the_rule_and_the_typed_value() {
    let missing = set_note_argument_text(&None);
    assert!(missing.contains("--set-note"));
    assert!(missing.contains("note"), "{missing}");
    let refused = set_note_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--set-note"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn set_title_format_takes_one_non_blank_format() {
    assert_eq!(
        run(&["--set-title-format", "  %a - %t  "]),
        CliAction::Remote(Command::SetTitleFormat("%a - %t".to_string()))
    );
    assert_eq!(
        run(&["--set-title-format", "%b %y"]),
        CliAction::Remote(Command::SetTitleFormat("%b %y".to_string()))
    );
    assert_eq!(
        run(&["--set-title-format"]),
        CliAction::SetTitleFormatArgument(None)
    );
    for value in ["", "   ", "\t", "%a\t- %t", "%a\n- %t"] {
        assert_eq!(
            run(&["--set-title-format", value]),
            CliAction::SetTitleFormatArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn set_title_format_argument_text_names_the_rule_and_the_typed_value() {
    let missing = set_title_format_argument_text(&None);
    assert!(missing.contains("--set-title-format"));
    assert!(missing.contains("format"), "{missing}");
    let refused = set_title_format_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--set-title-format"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn set_output_device_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--set-output-device", "  Headphones  "]),
        CliAction::Remote(Command::SetOutputDevice("Headphones".to_string()))
    );
    assert_eq!(
        run(&["--set-output-device", "Studio Monitors"]),
        CliAction::Remote(Command::SetOutputDevice("Studio Monitors".to_string()))
    );
    assert_eq!(
        run(&["--set-output-device"]),
        CliAction::SetOutputDeviceArgument(None)
    );
    for value in ["", "   ", "\t", "Head\tphones", "Head\nphones"] {
        assert_eq!(
            run(&["--set-output-device", value]),
            CliAction::SetOutputDeviceArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn set_output_device_argument_text_names_the_rule_and_the_typed_value() {
    let missing = set_output_device_argument_text(&None);
    assert!(missing.contains("--set-output-device"));
    assert!(missing.contains("device name"), "{missing}");
    let refused = set_output_device_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--set-output-device"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn set_skin_takes_one_non_blank_path() {
    assert_eq!(
        run(&["--set-skin", "  /packs/classic pack.wsz  "]),
        CliAction::Remote(Command::SetSkin("/packs/classic pack.wsz".to_string()))
    );
    assert_eq!(run(&["--set-skin"]), CliAction::SetSkinArgument(None));
    for value in [
        "",
        "   ",
        "\t",
        "/packs\tclassic.wsz",
        "/packs\nclassic.wsz",
    ] {
        assert_eq!(
            run(&["--set-skin", value]),
            CliAction::SetSkinArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn set_skin_argument_text_names_the_rule_and_the_typed_value() {
    let missing = set_skin_argument_text(&None);
    assert!(missing.contains("--set-skin"));
    assert!(missing.contains("skin pack path"), "{missing}");
    let refused = set_skin_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--set-skin"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn set_skin_pack_text_names_the_typed_path_and_the_reason() {
    let text = set_skin_pack_text("/packs/missing.wsz", "skin pack: could not read");
    assert!(text.contains("--set-skin"), "{text}");
    assert!(text.contains("\"/packs/missing.wsz\""), "{text}");
    assert!(text.contains("could not read"), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
}

#[test]
fn search_flags_take_one_non_blank_query() {
    assert_eq!(
        run(&["--search", "  far away?  "]),
        CliAction::Remote(Command::Search("far away?".to_string()))
    );
    assert_eq!(
        run(&["--catalog-search", "  catalog hit"]),
        CliAction::Remote(Command::CatalogSearch("catalog hit".to_string()))
    );
    for flag in ["--search", "--catalog-search"] {
        assert_eq!(
            run(&[flag]),
            CliAction::SearchArgument {
                flag: flag.to_string(),
                value: None,
            }
        );
        for value in ["", "   ", "\t", "echo\tart", "echo\nart", "echo\u{7f}art"] {
            assert_eq!(
                run(&[flag, value]),
                CliAction::SearchArgument {
                    flag: flag.to_string(),
                    value: Some(value.to_string()),
                },
                "{flag} {value:?}"
            );
        }
    }
}

#[test]
fn search_argument_text_names_the_flag_and_the_typed_value() {
    for flag in ["--search", "--catalog-search"] {
        let missing = search_argument_text(flag, &None);
        assert!(missing.contains(flag), "{missing}");
        assert!(missing.contains("needs a query"), "{missing}");
        let refused = search_argument_text(flag, &Some("   ".to_string()));
        assert!(refused.contains(flag), "{refused}");
        assert!(refused.contains("\"   \""), "{refused}");
        assert_eq!(refused.lines().count(), 2, "{refused}");
    }
}

#[test]
fn view_argument_text_names_the_rule_and_the_typed_value() {
    let missing = view_argument_text(&None);
    assert!(missing.contains("--view"));
    assert!(missing.contains("all-songs"), "{missing}");
    assert!(missing.contains("composers"), "{missing}");
    let refused = view_argument_text(&Some("Genres".to_string()));
    assert!(refused.contains("\"Genres\""), "{refused}");
    assert!(refused.contains("all-songs"), "{refused}");
    assert_eq!(refused.lines().count(), 2);
}

#[test]
fn play_url_argument_text_names_the_rule_and_the_typed_value() {
    let missing = play_url_argument_text(&None);
    assert!(missing.contains("--play-url"));
    assert!(missing.contains("URL"));
    let refused = play_url_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--play-url"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2);
}

#[test]
fn bookmark_argument_text_names_the_rule_and_the_typed_value() {
    let missing = bookmark_argument_text(&None);
    assert!(missing.contains("--bookmark"));
    assert!(missing.contains("URL"));
    let refused = bookmark_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--bookmark"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2);
}

#[test]
fn delete_bookmark_argument_text_names_the_rule_and_the_typed_value() {
    let missing = delete_bookmark_argument_text(&None);
    assert!(missing.contains("--delete-bookmark"));
    assert!(missing.contains("URL"));
    let refused = delete_bookmark_argument_text(&Some("   ".to_string()));
    assert!(refused.contains("--delete-bookmark"));
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2);
}

#[test]
fn an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized() {
    assert_eq!(
        run(&["--rename-preset", "Fuzz Supreme", "extra"]),
        CliAction::ExtraArgument {
            flag: "--rename-preset".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--playlist-window-shade", "extra"]),
        CliAction::ExtraArgument {
            flag: "--playlist-window-shade".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--visualization-fullscreen", "extra"]),
        CliAction::ExtraArgument {
            flag: "--visualization-fullscreen".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--visualization-windowed", "extra"]),
        CliAction::ExtraArgument {
            flag: "--visualization-windowed".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--eq-processing", "on"]),
        CliAction::ExtraArgument {
            flag: "--eq-processing".into(),
            extra: "on".into(),
        }
    );
    assert_eq!(
        run(&["--eq-auto", "on"]),
        CliAction::ExtraArgument {
            flag: "--eq-auto".into(),
            extra: "on".into(),
        }
    );
    assert_eq!(
        run(&["--reverse-browse", "artists"]),
        CliAction::ExtraArgument {
            flag: "--reverse-browse".into(),
            extra: "artists".into(),
        }
    );
    assert_eq!(
        run(&["--randomize-browse", "now"]),
        CliAction::ExtraArgument {
            flag: "--randomize-browse".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--move-row-up", "now"]),
        CliAction::ExtraArgument {
            flag: "--move-row-up".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--move-row-down", "now"]),
        CliAction::ExtraArgument {
            flag: "--move-row-down".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--move-row-to-top", "now"]),
        CliAction::ExtraArgument {
            flag: "--move-row-to-top".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--move-row-to-bottom", "now"]),
        CliAction::ExtraArgument {
            flag: "--move-row-to-bottom".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--move-list-up", "now"]),
        CliAction::ExtraArgument {
            flag: "--move-list-up".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--move-list-down", "now"]),
        CliAction::ExtraArgument {
            flag: "--move-list-down".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--move-list-to-top", "now"]),
        CliAction::ExtraArgument {
            flag: "--move-list-to-top".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--move-list-to-bottom", "now"]),
        CliAction::ExtraArgument {
            flag: "--move-list-to-bottom".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--delete-list", "now"]),
        CliAction::ExtraArgument {
            flag: "--delete-list".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--move-selection-up", "now"]),
        CliAction::ExtraArgument {
            flag: "--move-selection-up".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--move-selection-down", "now"]),
        CliAction::ExtraArgument {
            flag: "--move-selection-down".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--open-selected", "now"]),
        CliAction::ExtraArgument {
            flag: "--open-selected".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--open-browse-context", "now"]),
        CliAction::ExtraArgument {
            flag: "--open-browse-context".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--scroll-top", "now"]),
        CliAction::ExtraArgument {
            flag: "--scroll-top".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--scroll-bottom", "now"]),
        CliAction::ExtraArgument {
            flag: "--scroll-bottom".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--scroll-page-up", "now"]),
        CliAction::ExtraArgument {
            flag: "--scroll-page-up".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--scroll-page-down", "now"]),
        CliAction::ExtraArgument {
            flag: "--scroll-page-down".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--volume-up", "now"]),
        CliAction::ExtraArgument {
            flag: "--volume-up".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--volume-down", "now"]),
        CliAction::ExtraArgument {
            flag: "--volume-down".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--balance-left", "now"]),
        CliAction::ExtraArgument {
            flag: "--balance-left".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--balance-right", "now"]),
        CliAction::ExtraArgument {
            flag: "--balance-right".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--next", "now"]),
        CliAction::ExtraArgument {
            flag: "--next".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--volume", "50", "60"]),
        CliAction::ExtraArgument {
            flag: "--volume".into(),
            extra: "60".into(),
        }
    );
    assert_eq!(
        run(&["--seek", "42", "43"]),
        CliAction::ExtraArgument {
            flag: "--seek".into(),
            extra: "43".into(),
        }
    );
    assert_eq!(
        run(&["--select-row", "2", "3"]),
        CliAction::ExtraArgument {
            flag: "--select-row".into(),
            extra: "3".into(),
        }
    );
    assert_eq!(
        run(&["--fade-out", "3", "4"]),
        CliAction::ExtraArgument {
            flag: "--fade-out".into(),
            extra: "4".into(),
        }
    );
    assert_eq!(
        run(&["--seek-back", "5"]),
        CliAction::ExtraArgument {
            flag: "--seek-back".into(),
            extra: "5".into(),
        }
    );
    assert_eq!(
        run(&["--seek-forward", "5"]),
        CliAction::ExtraArgument {
            flag: "--seek-forward".into(),
            extra: "5".into(),
        }
    );
    assert_eq!(
        run(&["--back-10", "3"]),
        CliAction::ExtraArgument {
            flag: "--back-10".into(),
            extra: "3".into(),
        }
    );
    assert_eq!(
        run(&["--back", "artists"]),
        CliAction::ExtraArgument {
            flag: "--back".into(),
            extra: "artists".into(),
        }
    );
    assert_eq!(
        run(&["--clear-search", "artists"]),
        CliAction::ExtraArgument {
            flag: "--clear-search".into(),
            extra: "artists".into(),
        }
    );
    assert_eq!(
        run(&["--reload-library", "now"]),
        CliAction::ExtraArgument {
            flag: "--reload-library".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--play-url", "https://example.com/live", "extra"]),
        CliAction::ExtraArgument {
            flag: "--play-url".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--bookmark", "https://radio.example/live", "extra"]),
        CliAction::ExtraArgument {
            flag: "--bookmark".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--open-list", "Morning Drive", "extra"]),
        CliAction::ExtraArgument {
            flag: "--open-list".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--play-list", "Morning Drive", "extra"]),
        CliAction::ExtraArgument {
            flag: "--play-list".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--rename-list", "Morning Drive", "extra"]),
        CliAction::ExtraArgument {
            flag: "--rename-list".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--delete-preset", "Rock", "extra"]),
        CliAction::ExtraArgument {
            flag: "--delete-preset".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--eq-preset", "Rock", "extra"]),
        CliAction::ExtraArgument {
            flag: "--eq-preset".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--add-to-list", "Morning Drive", "extra"]),
        CliAction::ExtraArgument {
            flag: "--add-to-list".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--add-current-to-list", "Morning Drive", "extra"]),
        CliAction::ExtraArgument {
            flag: "--add-current-to-list".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--add-all-to-list", "Morning Drive", "extra"]),
        CliAction::ExtraArgument {
            flag: "--add-all-to-list".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--add-album-to-list", "Morning Drive", "extra"]),
        CliAction::ExtraArgument {
            flag: "--add-album-to-list".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--add-artist-to-list", "Morning Drive", "extra"]),
        CliAction::ExtraArgument {
            flag: "--add-artist-to-list".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--add-list-to-list", "Morning Drive", "extra"]),
        CliAction::ExtraArgument {
            flag: "--add-list-to-list".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--add-group-to-list", "Morning Drive", "extra"]),
        CliAction::ExtraArgument {
            flag: "--add-group-to-list".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--search", "moon", "extra"]),
        CliAction::ExtraArgument {
            flag: "--search".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--catalog-search", "moon", "extra"]),
        CliAction::ExtraArgument {
            flag: "--catalog-search".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--visualizer", "scope", "extra"]),
        CliAction::ExtraArgument {
            flag: "--visualizer".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--view", "genres", "extra"]),
        CliAction::ExtraArgument {
            flag: "--view".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--balance", "50", "60"]),
        CliAction::ExtraArgument {
            flag: "--balance".into(),
            extra: "60".into(),
        }
    );
    assert_eq!(
        run(&["--repeat", "now"]),
        CliAction::ExtraArgument {
            flag: "--repeat".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--fade-stop", "now"]),
        CliAction::ExtraArgument {
            flag: "--fade-stop".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--first-track", "now"]),
        CliAction::ExtraArgument {
            flag: "--first-track".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--last-track", "now"]),
        CliAction::ExtraArgument {
            flag: "--last-track".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--equalizer", "on"]),
        CliAction::ExtraArgument {
            flag: "--equalizer".into(),
            extra: "on".into(),
        }
    );
    assert_eq!(
        run(&["--library", "on"]),
        CliAction::ExtraArgument {
            flag: "--library".into(),
            extra: "on".into(),
        }
    );
    assert_eq!(
        run(&["--options", "on"]),
        CliAction::ExtraArgument {
            flag: "--options".into(),
            extra: "on".into(),
        }
    );
    assert_eq!(
        run(&["--sort-menu", "now"]),
        CliAction::ExtraArgument {
            flag: "--sort-menu".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--save-list", "now"]),
        CliAction::ExtraArgument {
            flag: "--save-list".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--save-list-as", "Morning Drive", "extra"]),
        CliAction::ExtraArgument {
            flag: "--save-list-as".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--save-preset", "now"]),
        CliAction::ExtraArgument {
            flag: "--save-preset".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--save-preset-as", "My Studio", "extra"]),
        CliAction::ExtraArgument {
            flag: "--save-preset-as".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--set-note", "Great take", "extra"]),
        CliAction::ExtraArgument {
            flag: "--set-note".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--clear-note", "extra"]),
        CliAction::ExtraArgument {
            flag: "--clear-note".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--set-title-format", "%a - %t", "extra"]),
        CliAction::ExtraArgument {
            flag: "--set-title-format".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--clear-title-format", "extra"]),
        CliAction::ExtraArgument {
            flag: "--clear-title-format".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--set-output-device", "Headphones", "extra"]),
        CliAction::ExtraArgument {
            flag: "--set-output-device".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--clear-output-device", "extra"]),
        CliAction::ExtraArgument {
            flag: "--clear-output-device".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--set-skin", "/packs/classic.wsz", "extra"]),
        CliAction::ExtraArgument {
            flag: "--set-skin".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--clear-skin", "extra"]),
        CliAction::ExtraArgument {
            flag: "--clear-skin".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--remove-selected", "now"]),
        CliAction::ExtraArgument {
            flag: "--remove-selected".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--play-album", "now"]),
        CliAction::ExtraArgument {
            flag: "--play-album".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--play-artist", "now"]),
        CliAction::ExtraArgument {
            flag: "--play-artist".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--play-group", "now"]),
        CliAction::ExtraArgument {
            flag: "--play-group".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--play-next", "now"]),
        CliAction::ExtraArgument {
            flag: "--play-next".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--remove-all", "now"]),
        CliAction::ExtraArgument {
            flag: "--remove-all".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--remove-duplicates", "now"]),
        CliAction::ExtraArgument {
            flag: "--remove-duplicates".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--crop", "now"]),
        CliAction::ExtraArgument {
            flag: "--crop".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--file-info", "now"]),
        CliAction::ExtraArgument {
            flag: "--file-info".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--preferences", "now"]),
        CliAction::ExtraArgument {
            flag: "--preferences".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--jump-time", "now"]),
        CliAction::ExtraArgument {
            flag: "--jump-time".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--jump-file", "now"]),
        CliAction::ExtraArgument {
            flag: "--jump-file".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--about", "now"]),
        CliAction::ExtraArgument {
            flag: "--about".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--bookmarks", "now"]),
        CliAction::ExtraArgument {
            flag: "--bookmarks".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--clear-bookmarks", "extra"]),
        CliAction::ExtraArgument {
            flag: "--clear-bookmarks".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--delete-bookmark", "https://radio.example/live", "extra"]),
        CliAction::ExtraArgument {
            flag: "--delete-bookmark".into(),
            extra: "extra".into(),
        }
    );
    assert_eq!(
        run(&["--stop-after-current", "on"]),
        CliAction::ExtraArgument {
            flag: "--stop-after-current".into(),
            extra: "on".into(),
        }
    );
    assert_eq!(
        run(&["--time-display", "remaining"]),
        CliAction::ExtraArgument {
            flag: "--time-display".into(),
            extra: "remaining".into(),
        }
    );
    assert_eq!(
        run(&["--autoscroll", "on"]),
        CliAction::ExtraArgument {
            flag: "--autoscroll".into(),
            extra: "on".into(),
        }
    );
    assert_eq!(
        run(&["--quit", "now"]),
        CliAction::ExtraArgument {
            flag: "--quit".into(),
            extra: "now".into(),
        }
    );
    assert_eq!(
        run(&["--dismiss", "now"]),
        CliAction::ExtraArgument {
            flag: "--dismiss".into(),
            extra: "now".into(),
        }
    );
}

#[test]
fn volume_argument_text_names_the_rule_and_the_typed_value() {
    let missing = volume_argument_text(&None);
    assert!(missing.contains("--volume"));
    assert!(missing.contains("0 to 100"));
    let refused = volume_argument_text(&Some("101".to_string()));
    assert!(refused.contains("\"101\""), "{refused}");
    assert!(refused.contains("0 to 100"));
    assert_eq!(refused.lines().count(), 2);
}

#[test]
fn balance_argument_text_names_the_rule_and_the_typed_value() {
    let missing = balance_argument_text(&None);
    assert!(missing.contains("--balance"));
    assert!(missing.contains("0 to 100"));
    let refused = balance_argument_text(&Some("101".to_string()));
    assert!(refused.contains("\"101\""), "{refused}");
    assert!(refused.contains("0 to 100"));
    assert_eq!(refused.lines().count(), 2);
}

#[test]
fn seek_argument_text_names_the_rule_and_the_typed_value() {
    let missing = seek_argument_text(&None);
    assert!(missing.contains("--seek"));
    assert!(missing.contains("whole number of seconds"));
    let refused = seek_argument_text(&Some("1:35".to_string()));
    assert!(refused.contains("\"1:35\""), "{refused}");
    assert!(refused.contains("whole number of seconds"));
    assert_eq!(refused.lines().count(), 2);
}

#[test]
fn select_row_argument_text_names_the_rule_and_the_typed_value() {
    let missing = select_row_argument_text(&None);
    assert!(missing.contains("--select-row"), "{missing}");
    assert!(missing.contains("from 1 up"), "{missing}");
    assert_eq!(missing.lines().count(), 2);
    let refused = select_row_argument_text(&Some("0".to_string()));
    assert!(refused.contains("--select-row"), "{refused}");
    assert!(refused.contains("from 1 up"), "{refused}");
    assert!(refused.contains("\"0\""), "{refused}");
    assert_eq!(refused.lines().count(), 2);
}

#[test]
fn fade_out_argument_text_names_the_rule_and_the_typed_value() {
    let missing = fade_out_argument_text(&None);
    assert!(missing.contains("--fade-out"));
    assert!(missing.contains("1 to 10"));
    let refused = fade_out_argument_text(&Some("11".to_string()));
    assert!(refused.contains("\"11\""), "{refused}");
    assert!(refused.contains("1 to 10"));
    assert_eq!(refused.lines().count(), 2);
}

#[test]
fn visualizer_argument_text_names_the_rule_and_the_typed_value() {
    let missing = visualizer_argument_text(&None);
    assert!(missing.contains("--visualizer"));
    assert!(missing.contains("spectrum, scope, or off"), "{missing}");
    let refused = visualizer_argument_text(&Some("loud".to_string()));
    assert!(refused.contains("\"loud\""), "{refused}");
    assert!(refused.contains("spectrum, scope, or off"), "{refused}");
    assert_eq!(refused.lines().count(), 2);
}

#[test]
fn help_text_names_every_flag_and_variable() {
    // The long flags are checked against the parser's own match arms by
    // `inventory::the_parser_and_help_text_name_the_same_flags`; this
    // pins the spellings that are not `--long` flags and the environment
    // variables, which that scan does not cover.
    for needle in [
        "-h",
        "-V",
        "--bookmark",
        "APPLE_MUSIC_DEVELOPER_TOKEN",
        "NOSTALGIA_SETTINGS_PATH",
    ] {
        assert!(HELP_TEXT.contains(needle), "{needle}");
    }
}

#[test]
fn unrecognized_text_names_the_argument_and_help() {
    let text = unrecognized_text("--bogus");
    assert!(text.contains("--bogus"));
    assert!(text.contains("nostalgia --help"));
}

// The flag the parser recognized must not be called unrecognized: the
// message names the extra argument as the problem and quotes the flag as
// typed, so `--versio` after `--help` is the word the reader fixes. The
// extra argument is escaped by the same `Debug` rule, and the message
// stays two lines.
#[test]
fn extra_argument_text_names_the_extra_argument_and_the_flag() {
    let text = extra_argument_text("--help", "--versio");
    assert!(text.contains("unexpected argument \"--versio\""), "{text}");
    assert!(text.contains("after \"--help\""), "{text}");
    assert!(!text.contains("unrecognized"), "{text}");
    assert!(text.contains("nostalgia --help"));
    let escaped = extra_argument_text("-V", "a\u{1b}b\n");
    assert!(!escaped.contains('\u{1b}'));
    assert_eq!(escaped.lines().count(), 2);
}

// An argument echoing to the terminal is escaped like the play path's
// track id: a control character must not land in the stream raw, so a
// newline cannot forge a second output line and an escape sequence
// cannot rewrite the terminal's state. A Unicode format character
// (`\u{202e}`) is escaped too, as `char::is_control` never fires on the
// `Cf` category. The message stays two lines, and no raw byte escapes.
#[test]
fn unrecognized_text_escapes_control_and_format_characters() {
    let text = unrecognized_text("evil\u{1b}]0;pwnd\u{7}\na \u{202e}b");
    assert!(!text.contains('\u{1b}'));
    assert!(!text.contains('\u{7}'));
    assert!(!text.contains('\u{202e}'));
    // The only newline is the one between the error line and the Try
    // line, so the argument's own newline cannot forge an extra line.
    assert_eq!(text.lines().count(), 2);
    assert!(text.contains("nostalgia --help"));
}
