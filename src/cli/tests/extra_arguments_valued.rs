//! A trailing token after a value-taking remote flag, once the flag's own argument is read,
//! is an extra argument, not an unrecognized flag.

use super::*;

#[test]
fn an_extra_argument_after_a_valued_remote_flag_is_extra() {
    assert_eq!(
        run(&["--rename-preset", "Fuzz Supreme", "extra"]),
        CliAction::ExtraArgument {
            flag: "--rename-preset".into(),
            extra: "extra".into(),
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
        run(&["--save-list-as", "Morning Drive", "extra"]),
        CliAction::ExtraArgument {
            flag: "--save-list-as".into(),
            extra: "extra".into(),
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
        run(&["--set-key", "next=j", "extra"]),
        CliAction::ExtraArgument {
            flag: "--set-key".into(),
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
        run(&["--set-output-device", "Headphones", "extra"]),
        CliAction::ExtraArgument {
            flag: "--set-output-device".into(),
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
        run(&["--delete-bookmark", "https://radio.example/live", "extra"]),
        CliAction::ExtraArgument {
            flag: "--delete-bookmark".into(),
            extra: "extra".into(),
        }
    );
}
