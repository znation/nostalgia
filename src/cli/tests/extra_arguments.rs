//! A trailing token after a remote flag is an extra argument, not an unrecognized flag.

use super::*;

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
