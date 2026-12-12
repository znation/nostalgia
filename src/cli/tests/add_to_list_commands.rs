//! The seven `--add-*-to-list` flags each take one non-blank saved-list name.

use super::*;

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
