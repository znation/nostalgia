//! A trailing token after a value-taking remote flag, once the flag's own argument is read,
//! is an extra argument, not an unrecognized flag.

use super::*;

#[test]
fn an_extra_argument_after_a_valued_remote_flag_is_extra() {
    assert_extra_argument(&["--rename-preset", "Fuzz Supreme", "extra"]);

    assert_extra_argument(&["--volume", "50", "60"]);

    assert_extra_argument(&["--seek", "42", "43"]);

    assert_extra_argument(&["--select-row", "2", "3"]);

    assert_extra_argument(&["--fade-out", "3", "4"]);

    assert_extra_argument(&["--play-url", "https://example.com/live", "extra"]);

    assert_extra_argument(&["--bookmark", "https://radio.example/live", "extra"]);

    assert_extra_argument(&["--open-list", "Morning Drive", "extra"]);

    assert_extra_argument(&["--play-list", "Morning Drive", "extra"]);

    assert_extra_argument(&["--rename-list", "Morning Drive", "extra"]);

    assert_extra_argument(&["--delete-preset", "Rock", "extra"]);

    assert_extra_argument(&["--eq-preset", "Rock", "extra"]);

    assert_extra_argument(&["--add-to-list", "Morning Drive", "extra"]);

    assert_extra_argument(&["--add-current-to-list", "Morning Drive", "extra"]);

    assert_extra_argument(&["--add-all-to-list", "Morning Drive", "extra"]);

    assert_extra_argument(&["--add-album-to-list", "Morning Drive", "extra"]);

    assert_extra_argument(&["--add-artist-to-list", "Morning Drive", "extra"]);

    assert_extra_argument(&["--add-list-to-list", "Morning Drive", "extra"]);

    assert_extra_argument(&["--add-group-to-list", "Morning Drive", "extra"]);

    assert_extra_argument(&["--search", "moon", "extra"]);

    assert_extra_argument(&["--catalog-search", "moon", "extra"]);

    assert_extra_argument(&["--visualizer", "scope", "extra"]);

    assert_extra_argument(&["--view", "genres", "extra"]);

    assert_extra_argument(&["--balance", "50", "60"]);

    assert_extra_argument(&["--save-list-as", "Morning Drive", "extra"]);

    assert_extra_argument(&["--save-preset-as", "My Studio", "extra"]);

    assert_extra_argument(&["--set-note", "Great take", "extra"]);

    assert_extra_argument(&["--set-key", "next=j", "extra"]);

    assert_extra_argument(&["--set-title-format", "%a - %t", "extra"]);

    assert_extra_argument(&["--set-output-device", "Headphones", "extra"]);

    assert_extra_argument(&["--set-skin", "/packs/classic.wsz", "extra"]);

    assert_extra_argument(&["--delete-bookmark", "https://radio.example/live", "extra"]);
}
