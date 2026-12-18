//! The two-line usage text each remote flag returns when its value is missing or refused,
//! and the escaping and line count of that text.

use super::*;
use crate::equalizer::{BAND_COUNT, CustomPreset};

use crate::settings::SavedPlaylist;

fn saved_list(name: &str) -> SavedPlaylist {
    SavedPlaylist {
        name: name.to_string(),
        song_ids: vec![],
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
fn rename_preset_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(
        rename_preset_argument_text,
        "--rename-preset",
        "preset name",
    );
}

#[test]
fn eq_preset_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(eq_preset_argument_text, "--eq-preset", "preset name");
}

// The pre-send refusal for a name the player would apply nothing to: the
// same two-line shape as the family, with the nearest accepted preset named
// over `--print-eq-presets`' own candidate list when one is a near miss.
#[test]
fn eq_preset_unknown_name_text_names_the_rule_and_the_nearest_preset() {
    let customs = [CustomPreset::from_curve(
        String::from("MyMix"),
        0.0,
        [0.0; BAND_COUNT],
    )];
    let near = eq_preset_unknown_name_text("Danc", &customs);
    assert!(
        near.contains("--eq-preset takes a built-in or saved preset name"),
        "{near}"
    );
    assert!(
        near.contains("not \"Danc\"; did you mean \"Dance\"?"),
        "{near}"
    );
    assert!(
        near.contains("Try 'nostalgia --help' for more information."),
        "{near}"
    );
    assert_eq!(near.lines().count(), 2, "{near}");
    // The candidate list is the equalizer's own vocabulary, so a saved
    // custom can be the nearest name too.
    let custom = eq_preset_unknown_name_text("MyMi", &customs);
    assert!(custom.contains("did you mean \"MyMix\"?"), "{custom}");
    assert_eq!(custom.lines().count(), 2, "{custom}");
}

#[test]
fn eq_preset_unknown_name_text_far_from_every_name_suggests_nothing() {
    let text = eq_preset_unknown_name_text("zzzq", &[]);
    assert!(text.contains("not \"zzzq\""), "{text}");
    assert!(!text.contains("did you mean"), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
}

#[test]
fn delete_preset_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(
        delete_preset_argument_text,
        "--delete-preset",
        "preset name",
    );
}

fn saved_custom(name: &str) -> crate::equalizer::CustomPreset {
    crate::equalizer::CustomPreset::from_curve(
        name.to_string(),
        0.0,
        [0.0; crate::equalizer::BAND_COUNT],
    )
}

#[test]
fn delete_preset_unknown_name_text_suggests_the_nearest_saved_preset() {
    let customs = [saved_custom("MyMix")];
    let text = delete_preset_unknown_name_text("My Mix", &customs);
    assert!(
        text.contains(
            "--delete-preset takes a saved preset name, not \"My Mix\"; did you mean \"MyMix\"?"
        ),
        "{text}"
    );
    assert!(
        text.contains("Try 'nostalgia --help' for more information."),
        "{text}"
    );
    assert_eq!(text.lines().count(), 2, "{text}");
}

#[test]
fn delete_preset_unknown_name_text_has_no_suffix_for_a_far_name() {
    let customs = [saved_custom("MyMix")];
    let text = delete_preset_unknown_name_text("zzzq", &customs);
    assert!(text.contains("not \"zzzq\""), "{text}");
    assert!(!text.contains("did you mean"), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
}

#[test]
fn delete_preset_unknown_name_text_refuses_a_builtin_name_with_no_suffix() {
    // A built-in's name is refused like any other unknown name — the player
    // would delete nothing — and is never suggested, because the candidate
    // set is the saved customs only.
    let text = delete_preset_unknown_name_text("Rock", &[saved_custom("MyMix")]);
    assert!(text.contains("not \"Rock\""), "{text}");
    assert!(!text.contains("did you mean"), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
}

#[test]
fn delete_preset_name_is_saved_matches_ignoring_ascii_case() {
    let customs = [saved_custom("MyMix")];
    assert!(delete_preset_name_is_saved("MyMix", &customs));
    assert!(delete_preset_name_is_saved("mymix", &customs));
    assert!(delete_preset_name_is_saved("MYMIX", &customs));
    // A built-in's name, a near miss, and an unrelated name are all not
    // saved customs: the pre-send guard refuses each of them.
    assert!(!delete_preset_name_is_saved("Rock", &customs));
    assert!(!delete_preset_name_is_saved("My Mix", &customs));
    assert!(!delete_preset_name_is_saved("zzzq", &customs));
}

const ADD_TO_LIST_FLAGS: [&str; 7] = [
    "--add-to-list",
    "--add-current-to-list",
    "--add-all-to-list",
    "--add-album-to-list",
    "--add-artist-to-list",
    "--add-list-to-list",
    "--add-group-to-list",
];

// The pre-send refusal for a name no saved list carries: the same two-line
// shape as the family, with the nearest saved list named when one is a near
// miss. The seven `--add-…-to-list` flags share one helper, so each flag's
// text is covered through the loop.
#[test]
fn add_to_list_unknown_name_text_suggests_the_nearest_saved_list() {
    let saved = [saved_list("Road Trip"), saved_list("MyMix")];
    for flag in ADD_TO_LIST_FLAGS {
        let text = add_to_list_unknown_name_text(flag, "My Mix", &saved);
        assert!(
            text.contains(&format!(
                "{flag} takes a saved list name, not \"My Mix\"; did you mean \"MyMix\"?"
            )),
            "{text}"
        );
        assert!(
            text.contains("Try 'nostalgia --help' for more information."),
            "{text}"
        );
        assert_eq!(text.lines().count(), 2, "{text}");
    }
}

#[test]
fn add_to_list_unknown_name_text_has_no_suffix_for_a_far_name() {
    let saved = [saved_list("MyMix")];
    let text = add_to_list_unknown_name_text("--add-to-list", "zzzq", &saved);
    assert!(text.contains("not \"zzzq\""), "{text}");
    assert!(!text.contains("did you mean"), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
}

#[test]
fn add_to_list_unknown_name_text_has_no_suffix_for_an_empty_saved_set() {
    // There is no built-in list name table, so with no saved lists at all
    // every name is unknown and no name can be suggested.
    let text = add_to_list_unknown_name_text("--add-all-to-list", "MyMix", &[]);
    assert!(
        text.contains("--add-all-to-list takes a saved list name, not \"MyMix\""),
        "{text}"
    );
    assert!(!text.contains("did you mean"), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
}

#[test]
fn add_to_list_unknown_name_text_names_the_flag_it_was_given() {
    let saved = [saved_list("MyMix")];
    for flag in ADD_TO_LIST_FLAGS {
        let text = add_to_list_unknown_name_text(flag, "nope", &saved);
        assert!(
            text.contains(&format!("{flag} takes a saved list name, not \"nope\"")),
            "{text}"
        );
        assert_eq!(text.lines().count(), 2, "{text}");
    }
}

// The full refusal `--add-to-list` itself produces end to end: the parsed
// value rides the guard's flag-and-name pair into the shared helper, and the
// text is exactly the two lines the binary prints.
#[test]
fn add_to_list_unknown_name_text_end_to_end_for_add_to_list() {
    let CliAction::Remote(Command::AddToList(typed)) = run(&["--add-to-list", "My Mix"]) else {
        panic!("--add-to-list should parse to Remote(AddToList)");
    };
    let saved = [saved_list("Road Trip"), saved_list("MyMix")];
    let text = add_to_list_unknown_name_text("--add-to-list", &typed, &saved);
    assert_eq!(
        text,
        "nostalgia: --add-to-list takes a saved list name, not \"My Mix\"; did you mean \"MyMix\"?\nTry 'nostalgia --help' for more information."
    );
}

// The guard's target match: every one of the seven append flags carries its
// own flag string and the typed name into the refusal, and every other
// command — the other name-shaped remote flags guard through their own
// paths — is not a target. An add flag missing from the match would ride the
// wire unguarded, and a wrong flag string would name the wrong flag in the
// refusal; both are pinned here.
#[test]
fn add_to_list_target_covers_every_add_flag_and_no_other_command() {
    let typed = "My Mix".to_string();
    assert_eq!(
        add_to_list_target(&Command::AddToList(typed.clone())),
        Some(("--add-to-list", "My Mix"))
    );
    assert_eq!(
        add_to_list_target(&Command::AddCurrentToList(typed.clone())),
        Some(("--add-current-to-list", "My Mix"))
    );
    assert_eq!(
        add_to_list_target(&Command::AddAllToList(typed.clone())),
        Some(("--add-all-to-list", "My Mix"))
    );
    assert_eq!(
        add_to_list_target(&Command::AddAlbumToList(typed.clone())),
        Some(("--add-album-to-list", "My Mix"))
    );
    assert_eq!(
        add_to_list_target(&Command::AddArtistToList(typed.clone())),
        Some(("--add-artist-to-list", "My Mix"))
    );
    assert_eq!(
        add_to_list_target(&Command::AddListToList(typed.clone())),
        Some(("--add-list-to-list", "My Mix"))
    );
    assert_eq!(
        add_to_list_target(&Command::AddGroupToList(typed.clone())),
        Some(("--add-group-to-list", "My Mix"))
    );
    // The other name-shaped remote flags are not add-flag targets: they
    // refuse through their own guard paths.
    assert_eq!(add_to_list_target(&Command::OpenList(typed.clone())), None);
    assert_eq!(add_to_list_target(&Command::PlayList(typed.clone())), None);
    assert_eq!(add_to_list_target(&Command::Play), None);
}

// The guard's decision over the loaded settings, the same shape
// `open_list_refusal`'s test pins: no settings loaded passes the name to the
// player, a saved list's name in any ASCII case passes under the server's
// own rule, and a name the settings prove unknown is refused under the typed
// flag's wording, naming the nearest saved list.
#[test]
fn add_to_list_refusal_refuses_only_a_name_the_loaded_settings_prove_unknown() {
    let mut settings = Settings::default();
    // No settings loaded — no path resolves, the file is missing, or the load
    // failed: the name rides the wire, the running player is the only authority.
    assert_eq!(add_to_list_refusal("--add-to-list", None, "MyMix"), None);
    // A saved list's name, in any ASCII case, passes: the server's own rule.
    settings.set_saved_playlists(vec![SavedPlaylist {
        name: "MyMix".to_string(),
        song_ids: vec![],
    }]);
    assert_eq!(
        add_to_list_refusal("--add-to-list", Some(&settings), "MyMix"),
        None
    );
    assert_eq!(
        add_to_list_refusal("--add-to-list", Some(&settings), "mymix"),
        None
    );
    assert_eq!(
        add_to_list_refusal("--add-to-list", Some(&settings), "MYMIX"),
        None
    );
    // A name the settings prove unknown is refused under the typed flag's
    // wording, naming the nearest saved list.
    let refusal = add_to_list_refusal("--add-all-to-list", Some(&settings), "My Mix")
        .expect("unknown name refused");
    assert!(
        refusal.contains(
            "--add-all-to-list takes a saved list name, not \"My Mix\"; did you mean \"MyMix\"?"
        ),
        "{refusal}"
    );
    assert_eq!(refusal.lines().count(), 2, "{refusal}");
    // A settings file with no saved lists refuses any name, with no suffix —
    // the player would append to nothing.
    settings.set_saved_playlists(vec![]);
    let refusal = add_to_list_refusal("--add-to-list", Some(&settings), "MyMix")
        .expect("unknown name refused");
    assert!(!refusal.contains("did you mean"), "{refusal}");
    assert_eq!(refusal.lines().count(), 2, "{refusal}");
}

#[test]
fn play_list_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(play_list_argument_text, "--play-list", "saved list name");
}

#[test]
fn play_list_unknown_name_text_suggests_the_nearest_saved_list() {
    let saved = [saved_list("MyMix")];
    let text = play_list_unknown_name_text("My Mix", &saved);
    assert_eq!(
        text,
        "nostalgia: --play-list takes a saved list name, not \"My Mix\"; did you mean \"MyMix\"?\nTry 'nostalgia --help' for more information."
    );
}

#[test]
fn play_list_unknown_name_text_keeps_stored_order_when_two_names_tie() {
    // "Roade" is one edit from both stored names; the first in stored order
    // wins, the same first-closest-wins rule the flag suggestion takes.
    let saved = [saved_list("Road"), saved_list("Roadx")];
    let text = play_list_unknown_name_text("Roade", &saved);
    assert!(text.contains("did you mean \"Road\"?"), "{text}");
    assert!(!text.contains("Roadx"), "{text}");
}

#[test]
fn play_list_unknown_name_text_omits_the_suffix_for_a_non_near_miss() {
    let saved = [saved_list("MyMix")];
    let text = play_list_unknown_name_text("zzzq", &saved);
    assert_eq!(
        text,
        "nostalgia: --play-list takes a saved list name, not \"zzzq\"\nTry 'nostalgia --help' for more information."
    );
}

#[test]
fn play_list_unknown_name_text_refuses_any_name_with_no_saved_lists() {
    let text = play_list_unknown_name_text("MyMix", &[]);
    assert_eq!(
        text,
        "nostalgia: --play-list takes a saved list name, not \"MyMix\"\nTry 'nostalgia --help' for more information."
    );
}

#[test]
fn play_list_name_is_known_matches_saved_names_ignoring_ascii_case() {
    // The server's own rule: a saved list is named case-insensitively, so the
    // client's refusal never fires on a name the running player would play.
    let saved = [saved_list("MyMix")];
    for name in ["MyMix", "mymix", "MYMIX", "mymIx"] {
        assert!(play_list_name_is_known(name, &saved), "{name}");
    }
    for name in ["My Mix", "MyMIXz", "zzzq", ""] {
        assert!(!play_list_name_is_known(name, &saved), "{name}");
    }
    assert!(!play_list_name_is_known("MyMix", &[]));
}

#[test]
fn rename_list_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(
        rename_list_argument_text,
        "--rename-list",
        "saved list name",
    );
}

#[test]
fn open_list_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(open_list_argument_text, "--open-list", "saved list name");
}

#[test]
fn print_list_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(print_list_argument_text, "--print-list", "saved list name");
}

#[test]
fn print_preset_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(print_preset_argument_text, "--print-preset", "preset name");
}

#[test]
fn open_list_unknown_name_text_names_the_rule_and_the_nearest_saved_list() {
    let saved = [
        SavedPlaylist {
            name: "Road Trip".to_string(),
            song_ids: vec![],
        },
        SavedPlaylist {
            name: "MyMix".to_string(),
            song_ids: vec![],
        },
    ];
    let near = open_list_unknown_name_text("My Mix", &saved);
    assert!(
        near.contains("--open-list takes a saved list name, not \"My Mix\""),
        "{near}"
    );
    assert!(near.contains("did you mean \"MyMix\""), "{near}");
    assert_eq!(near.lines().count(), 2, "{near}");
    let far = open_list_unknown_name_text("zzzq", &saved);
    assert!(
        far.contains("--open-list takes a saved list name, not \"zzzq\""),
        "{far}"
    );
    assert!(!far.contains("did you mean"), "{far}");
    assert_eq!(far.lines().count(), 2, "{far}");
    let empty = open_list_unknown_name_text("anything", &[]);
    assert!(empty.contains("not \"anything\""), "{empty}");
    assert!(!empty.contains("did you mean"), "{empty}");
    assert_eq!(empty.lines().count(), 2, "{empty}");
}

#[test]
fn open_list_refusal_refuses_only_a_name_the_loaded_settings_prove_unknown() {
    let mut settings = Settings::default();
    // No settings loaded — no path resolves, the file is missing, or the load
    // failed: the name rides the wire, the player is the only authority.
    assert_eq!(open_list_refusal(None, "MyMix"), None);
    // A saved list's name, in any ASCII case, passes: the handler's own rule.
    settings.set_saved_playlists(vec![SavedPlaylist {
        name: "MyMix".to_string(),
        song_ids: vec![],
    }]);
    assert_eq!(open_list_refusal(Some(&settings), "MyMix"), None);
    assert_eq!(open_list_refusal(Some(&settings), "mymix"), None);
    assert_eq!(open_list_refusal(Some(&settings), "MYMIX"), None);
    // A name the settings prove unknown is refused, naming the nearest list.
    let refusal = open_list_refusal(Some(&settings), "My Mix").expect("unknown name refused");
    assert!(refusal.contains("did you mean \"MyMix\""), "{refusal}");
    assert_eq!(refusal.lines().count(), 2, "{refusal}");
    // A settings file with no saved lists refuses any name, with no suffix —
    // the player would open nothing.
    settings.set_saved_playlists(vec![]);
    let refusal = open_list_refusal(Some(&settings), "MyMix").expect("unknown name refused");
    assert!(!refusal.contains("did you mean"), "{refusal}");
    assert_eq!(refusal.lines().count(), 2, "{refusal}");
}

// The guard's own pieces for `--set-output-device`, beside the family's
// decision-function tests: the text builder's near-miss and non-near-miss
// shapes, and the decision's exact-match pass, case-differing refuse (the
// player's device open matches exactly), empty-list pass, and mismatch refuse.
#[test]
fn output_device_unknown_name_text_suggests_the_nearest_device_name() {
    let devices = ["MacBook Speakers".to_string(), "BlackHole 2ch".to_string()];
    let text = output_device_unknown_name_text("MacBook Spekers", &devices);
    assert_eq!(
        text,
        "nostalgia: --set-output-device takes an output device name, not \"MacBook Spekers\"; did you mean \"MacBook Speakers\"?\nTry 'nostalgia --help' for more information."
    );
}

#[test]
fn output_device_unknown_name_text_has_no_suffix_for_a_far_name() {
    let devices = ["MacBook Speakers".to_string()];
    let text = output_device_unknown_name_text("zzzzzzzzzz", &devices);
    assert_eq!(
        text,
        "nostalgia: --set-output-device takes an output device name, not \"zzzzzzzzzz\"\nTry 'nostalgia --help' for more information."
    );
}

#[test]
fn output_device_refusal_refuses_only_a_name_no_enumerated_device_carries() {
    // An enumeration that failed or returned no names: the name rides the
    // wire — the running host is the only authority either way.
    assert_eq!(output_device_refusal(&[], "MacBook Speakers"), None);
    let devices = vec!["MacBook Speakers".to_string(), "BlackHole 2ch".to_string()];
    // A name an enumerated device carries exactly passes: the player's own
    // open would apply it.
    assert_eq!(output_device_refusal(&devices, "MacBook Speakers"), None);
    // A case-differing name is refused: the player's open matches exactly,
    // so it would refuse the name too — with the nearest name suggested.
    let refusal =
        output_device_refusal(&devices, "macbook Speakers").expect("case-differing name refused");
    assert!(
        refusal.contains("did you mean \"MacBook Speakers\""),
        "{refusal}"
    );
    assert_eq!(refusal.lines().count(), 2, "{refusal}");
    // A mismatch is refused under the flag's wording, naming the nearest
    // device name.
    let refusal = output_device_refusal(&devices, "MacBook Spekers").expect("unknown name refused");
    assert!(
        refusal.contains(
            "--set-output-device takes an output device name, not \"MacBook Spekers\"; did you mean \"MacBook Speakers\"?"
        ),
        "{refusal}"
    );
    assert_eq!(refusal.lines().count(), 2, "{refusal}");
}

#[test]
fn save_list_as_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(
        save_list_as_argument_text,
        "--save-list-as",
        "saved list name",
    );
}

#[test]
fn save_preset_as_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(
        save_preset_as_argument_text,
        "--save-preset-as",
        "preset name",
    );
}

#[test]
fn set_note_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(set_note_argument_text, "--set-note", "note");
}

// `--set-key`'s free-text wording: the shared rule's shape — the missing form
// names what the flag needs, the refused form names the no-blank, no-control
// rule and `Debug`-escapes the typed value — with the `action=keysym` shape
// stated directly, the shared helper's article unable to precede it.
#[test]
fn set_key_argument_text_names_the_shape_and_the_typed_value() {
    let missing = set_key_argument_text(&None);
    assert!(missing.contains("--set-key"), "{missing}");
    assert!(missing.contains("action=keysym"), "{missing}");
    assert_eq!(missing.lines().count(), 2, "{missing}");
    let refused = set_key_argument_text(&Some("  ".to_string()));
    assert!(refused.contains("--set-key"), "{refused}");
    assert!(refused.contains("action=keysym"), "{refused}");
    assert!(refused.contains("\"  \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

// The pair-shape refusal: a value with no `=` or a blank side around its
// first `=` prints the flag's rule and the typed value `Debug`-escaped, so a
// control character cannot forge a second line.
#[test]
fn set_key_pair_text_names_the_pair_rule_and_escapes_the_value() {
    let text = set_key_pair_text("next");
    assert!(text.contains("--set-key"), "{text}");
    assert!(text.contains("action=keysym"), "{text}");
    assert!(text.contains("\"next\""), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
    let escaped = set_key_pair_text("next\nj");
    assert!(escaped.contains("\\n"), "{escaped}");
    assert_eq!(escaped.lines().count(), 2, "{escaped}");
}

// The unknown-action refusal names the rule, the typed action side, and the
// nearest accepted action over the keymap's own table — the vocabulary
// `Keymap::set` accepts, so the suggestion cannot drift from it.
#[test]
fn set_key_unknown_action_text_names_the_rule_and_the_nearest_action() {
    let near = set_key_unknown_action_text("nextt");
    assert!(near.contains("--set-key"), "{near}");
    assert!(near.contains("an action name"), "{near}");
    assert!(near.contains("\"nextt\""), "{near}");
    assert!(near.contains("; did you mean \"next\"?"), "{near}");
    assert_eq!(near.lines().count(), 2, "{near}");
    let far = set_key_unknown_action_text("zzzq");
    assert!(!far.contains("did you mean"), "{far}");
    assert_eq!(far.lines().count(), 2, "{far}");
}

// The malformed-keysym refusal names the whole action side, the keysym
// grammar in the Preferences key row's note wording, and the typed keysym.
#[test]
fn set_key_malformed_keysym_text_names_the_action_and_the_grammar() {
    let text = set_key_malformed_keysym_text("next", "ctrl++j");
    assert!(text.contains("--set-key"), "{text}");
    assert!(text.contains("\"next\""), "{text}");
    assert!(text.contains("\"ctrl++j\""), "{text}");
    assert!(text.contains("ctrl+, shift+, alt+, or logo+"), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
}

// The claimed-chord refusal names the typed pair and the claiming action —
// the same name the panel's claimed note and the loader's already-claimed
// report carry.
#[test]
fn set_key_claimed_text_names_the_pair_and_the_claiming_action() {
    let text = set_key_claimed_text("next", "j", "play");
    assert!(text.contains("--set-key"), "{text}");
    assert!(text.contains("\"next\"=\"j\""), "{text}");
    assert!(text.contains("\"play\""), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
}

// The pre-socket refusal's whole decision table, in the order `main`'s
// `Remote` arm applies it: the pair shape, the action vocabulary, the keysym
// grammar, and — only against a loaded settings file — the saved overrides'
// claims. `None` is the ride-the-wire answer.
#[test]
fn set_key_refusal_applies_the_pair_action_keysym_and_claim_rules_in_order() {
    // The pair shape: no `=` at all, or a blank side around the first `=`
    // after trimming — answered before the vocabulary is consulted, even
    // when the other side would be refused too (`nextt=x+y` is both).
    for value in ["next", "=j", "next=", "  =  "] {
        assert_eq!(
            set_key_refusal(value, None),
            Some(set_key_pair_text(value)),
            "{value:?}"
        );
    }
    assert_eq!(
        set_key_refusal("nextt=x+y", None),
        Some(set_key_unknown_action_text("nextt"))
    );
    // The keysym grammar: a known action with a keysym `KeyChord::parse`
    // rejects is refused with the grammar rule.
    assert_eq!(
        set_key_refusal("next=ctrl++j", None),
        Some(set_key_malformed_keysym_text("next", "ctrl++j"))
    );
    // The claim: only a loaded settings file proves one. With no settings,
    // every otherwise-valid pair rides the wire — including a padded pair
    // whose trimmed sides are known and well-formed.
    assert_eq!(set_key_refusal("next=j", None), None);
    assert_eq!(set_key_refusal("  next = j  ", None), None);
    let settings = Settings::from_text("key-play=j\n");
    assert_eq!(
        set_key_refusal("next=j", Some(&settings)),
        Some(set_key_claimed_text("next", "j", "play"))
    );
    // The same action's own override is no claim against itself, an unbound
    // action holds no chord, and a different chord claims nothing — the same
    // three edges `Keymap::set` draws.
    assert_eq!(set_key_refusal("play=j", Some(&settings)), None);
    let unbound = Settings::from_text("key-play=\n");
    assert_eq!(set_key_refusal("next=j", Some(&unbound)), None);
    let other = Settings::from_text("key-play=k\n");
    assert_eq!(set_key_refusal("next=j", Some(&other)), None);
}

// The action vocabulary `--set-key` exposes and suggests from is the keymap's
// own table, pinned as a literal list in table order: a new, renamed, or
// dropped action cannot ride the wire, the refusals, and the suggestions
// without this list and the docs moving with it.
#[test]
fn the_set_key_action_vocabulary_is_pinned_literally() {
    let names: Vec<&str> = crate::settings::keymap::ACTIONS
        .iter()
        .map(|definition| definition.name)
        .collect();
    assert_eq!(
        names,
        vec![
            "previous",
            "previous-album",
            "play",
            "pause",
            "stop",
            "fade-out",
            "next",
            "next-album",
            "repeat",
            "shuffle",
            "always-on-top",
            "time-display",
            "equalizer-panel",
            "library-panel",
            "preferences",
            "jump-file",
            "play-url",
            "save-list",
            "bookmarks",
            "open-selected",
            "open-browse-context",
            "back",
            "remove-selected",
            "scroll-top",
            "scroll-bottom",
            "scroll-page-down",
            "scroll-page-up",
            "reload-library",
            "volume-up",
            "volume-down",
            "balance-left",
            "balance-right",
            "seek-backward",
            "seek-forward",
            "search",
            "first-track",
            "last-track",
            "reverse-browse",
            "randomize-browse",
            "window-shade",
            "visualization-window",
            "jump-time",
            "stop-after-current",
            "remove-all",
            "move-browse-selection-up",
            "move-browse-selection-down",
            "about",
            "move-row-up",
            "move-row-down",
            "move-row-to-top",
            "move-row-to-bottom",
        ]
    );
}

#[test]
fn set_title_format_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(
        set_title_format_argument_text,
        "--set-title-format",
        "format",
    );
}

#[test]
fn set_output_device_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(
        set_output_device_argument_text,
        "--set-output-device",
        "device name",
    );
}

#[test]
fn set_skin_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(set_skin_argument_text, "--set-skin", "skin pack path");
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
    assert_free_text_rule(play_url_argument_text, "--play-url", "URL");
}

#[test]
fn bookmark_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(bookmark_argument_text, "--bookmark", "URL");
}

#[test]
fn delete_bookmark_argument_text_names_the_rule_and_the_typed_value() {
    assert_free_text_rule(delete_bookmark_argument_text, "--delete-bookmark", "URL");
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
    let missing = seek_argument_text(&SeekProblem::Missing);
    assert!(missing.contains("--seek"));
    assert!(missing.contains("whole number of seconds"));
    let refused = seek_argument_text(&SeekProblem::NotWhole("1:35".to_string()));
    assert!(refused.contains("\"1:35\""), "{refused}");
    assert!(refused.contains("whole number of seconds"));
    assert_eq!(refused.lines().count(), 2);
}

#[test]
fn seek_argument_text_names_the_largest_position_for_a_too_large_value() {
    let too_large = seek_argument_text(&SeekProblem::TooLarge("18446744073709551616".to_string()));
    assert!(
        too_large.contains("\"18446744073709551616\""),
        "{too_large}"
    );
    assert!(
        too_large.contains("up to 18446744073709551615"),
        "{too_large}"
    );
    assert_eq!(too_large.lines().count(), 2);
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
fn a_near_miss_value_names_the_accepted_word() {
    let view = view_argument_text(&Some("genre".to_string()));
    assert!(view.contains("did you mean \"genres\""), "{view}");
    assert_eq!(view.lines().count(), 2, "{view}");
    for flag in ["--sort", "--sort-desc"] {
        let sort = sort_argument_text(flag, &Some("trak".to_string()));
        assert!(sort.contains("did you mean \"track\""), "{sort}");
        assert_eq!(sort.lines().count(), 2, "{sort}");
    }
    let visualizer = visualizer_argument_text(&Some("scop".to_string()));
    assert!(
        visualizer.contains("did you mean \"scope\""),
        "{visualizer}"
    );
    assert_eq!(visualizer.lines().count(), 2, "{visualizer}");
}

#[test]
fn a_value_far_from_every_accepted_word_gets_no_suggestion() {
    let view = view_argument_text(&Some("music".to_string()));
    assert!(!view.contains("did you mean"), "{view}");
    let sort = sort_argument_text("--sort", &Some("tempo".to_string()));
    assert!(!sort.contains("did you mean"), "{sort}");
    let visualizer = visualizer_argument_text(&Some("loud".to_string()));
    assert!(!visualizer.contains("did you mean"), "{visualizer}");
}

#[test]
fn a_two_edit_value_is_still_a_near_miss_and_a_three_edit_one_is_not() {
    // The refusal names an accepted word only within the two-edit budget
    // the flag suggestion shares: "genr" is two insertions from "genres"
    // and is named, while "gen" is three and gets no suffix. The far
    // words above sit far past the budget; this pins its boundary on the
    // user-visible refusal text, where a loosened budget would start
    // naming words the reader did not mean.
    let near = view_argument_text(&Some("genr".to_string()));
    assert!(near.contains("did you mean \"genres\""), "{near}");
    assert_eq!(near.lines().count(), 2, "{near}");
    let far = view_argument_text(&Some("gen".to_string()));
    assert!(!far.contains("did you mean"), "{far}");
    assert_eq!(far.lines().count(), 2, "{far}");
}
