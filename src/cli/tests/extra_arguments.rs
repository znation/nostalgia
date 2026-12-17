//! A trailing token after a valueless remote flag is an extra argument, not an unrecognized flag.

use super::*;

#[test]
fn an_extra_argument_after_a_valueless_remote_flag_is_extra() {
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
        run(&["--clear-cache", "now"]),
        CliAction::ExtraArgument {
            flag: "--clear-cache".into(),
            extra: "now".into(),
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
        run(&["--save-preset", "now"]),
        CliAction::ExtraArgument {
            flag: "--save-preset".into(),
            extra: "now".into(),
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
        run(&["--clear-title-format", "extra"]),
        CliAction::ExtraArgument {
            flag: "--clear-title-format".into(),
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

    assert_eq!(
        run(&["--sign-out", "extra"]),
        CliAction::ExtraArgument {
            flag: "--sign-out".into(),
            extra: "extra".into(),
        }
    );
}
