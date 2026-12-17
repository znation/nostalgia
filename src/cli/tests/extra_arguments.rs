//! A trailing token after a valueless remote flag is an extra argument, not an unrecognized flag.

use super::*;

#[test]
fn an_extra_argument_after_a_valueless_remote_flag_is_extra() {
    // Every valueless flag shares the trailing-argument rule: a trailing
    // token is reported as extra — naming the flag and the token — never
    // as an unrecognized flag. One (flag, trailing token) pair per row;
    // the token varies so each flag is tried with a different trailing word.
    for (flag, extra) in [
        ("--playlist-window-shade", "extra"),
        ("--visualization-fullscreen", "extra"),
        ("--visualization-windowed", "extra"),
        ("--eq-processing", "on"),
        ("--eq-auto", "on"),
        ("--reverse-browse", "artists"),
        ("--randomize-browse", "now"),
        ("--move-row-up", "now"),
        ("--move-row-down", "now"),
        ("--move-row-to-top", "now"),
        ("--move-row-to-bottom", "now"),
        ("--move-list-up", "now"),
        ("--move-list-down", "now"),
        ("--move-list-to-top", "now"),
        ("--move-list-to-bottom", "now"),
        ("--delete-list", "now"),
        ("--move-selection-up", "now"),
        ("--move-selection-down", "now"),
        ("--open-selected", "now"),
        ("--open-browse-context", "now"),
        ("--scroll-top", "now"),
        ("--scroll-bottom", "now"),
        ("--scroll-page-up", "now"),
        ("--scroll-page-down", "now"),
        ("--volume-up", "now"),
        ("--volume-down", "now"),
        ("--balance-left", "now"),
        ("--balance-right", "now"),
        ("--next", "now"),
        ("--seek-back", "5"),
        ("--seek-forward", "5"),
        ("--back-10", "3"),
        ("--back", "artists"),
        ("--clear-search", "artists"),
        ("--reload-library", "now"),
        ("--clear-cache", "now"),
        ("--repeat", "now"),
        ("--fade-stop", "now"),
        ("--first-track", "now"),
        ("--last-track", "now"),
        ("--equalizer", "on"),
        ("--library", "on"),
        ("--options", "on"),
        ("--sort-menu", "now"),
        ("--save-list", "now"),
        ("--save-preset", "now"),
        ("--clear-note", "extra"),
        ("--clear-title-format", "extra"),
        ("--clear-output-device", "extra"),
        ("--clear-skin", "extra"),
        ("--remove-selected", "now"),
        ("--play-album", "now"),
        ("--play-artist", "now"),
        ("--play-group", "now"),
        ("--play-next", "now"),
        ("--remove-all", "now"),
        ("--remove-duplicates", "now"),
        ("--crop", "now"),
        ("--file-info", "now"),
        ("--preferences", "now"),
        ("--jump-time", "now"),
        ("--jump-file", "now"),
        ("--about", "now"),
        ("--bookmarks", "now"),
        ("--clear-bookmarks", "extra"),
        ("--stop-after-current", "on"),
        ("--time-display", "remaining"),
        ("--autoscroll", "on"),
        ("--quit", "now"),
        ("--dismiss", "now"),
        ("--sign-out", "extra"),
    ] {
        assert_eq!(
            run(&[flag, extra]),
            CliAction::ExtraArgument {
                flag: flag.into(),
                extra: extra.into(),
            },
            "{flag} must report its trailing {extra:?} as extra"
        );
    }
}
