//! Settings line-break tests: a value carrying a line break (a custom
//! preset's name, a saved list's name, a played id, a saved list's song
//! id) is written flattened to spaces, so it stays one whole `key=value`
//! row and round-trips without injecting a settings line of its own.

use super::*;

// A saved custom's name is free text, but the file is line-based: a
// pasted line break in the name would split its `eq_custom_preset=`
// row in two and let the name's tail be read as settings lines of its
// own (a name like `Fuzz\neq_auto=on` would even flip a visible
// setting). The writer therefore flattens line breaks to spaces, so
// every saved curve keeps one whole line and round-trips under a
// line-break-free name.
#[test]
fn a_line_broken_preset_name_writes_one_whole_settings_line() {
    let mut bands = [0.0; equalizer::BAND_COUNT];
    bands[0] = 2.0;
    let mut settings = Settings::default();
    settings.set_eq_custom_presets(vec![
        equalizer::CustomPreset::from_curve(String::from("Fuzz\nBass"), 2.5, bands),
        equalizer::CustomPreset::from_curve(String::from("Fuzz\rBass"), -1.0, bands),
    ]);
    let mut scrubbed = Settings::default();
    scrubbed.set_eq_custom_presets(vec![
        equalizer::CustomPreset::from_curve(String::from("Fuzz Bass"), 2.5, bands),
        equalizer::CustomPreset::from_curve(String::from("Fuzz Bass"), -1.0, bands),
    ]);

    assert_eq!(settings.to_text(), scrubbed.to_text());
    assert_eq!(Settings::from_text(&settings.to_text()), scrubbed);
}

// The same line-based file shape holds for a saved list's name: a
// pasted line break in a `user_playlist=` name would split its row in
// two and let the name's tail be read as top-level settings text of its
// own (a tail that is itself a real settings line, such as a pasted
// `eq_auto=true\n`, could even flip a visible setting), so the writer
// flattens line breaks to spaces there too, and the naming panel refuses
// such a name outright.
#[test]
fn a_line_broken_playlist_name_writes_one_whole_settings_line() {
    let mut settings = Settings::default();
    settings.set_saved_playlists(vec![
        SavedPlaylist {
            name: String::from("My List\neq_auto=on"),
            song_ids: vec![String::from("song-1")],
        },
        SavedPlaylist {
            name: String::from("My\rList"),
            song_ids: vec![String::from("song-2")],
        },
    ]);
    let mut scrubbed = Settings::default();
    scrubbed.set_saved_playlists(vec![
        SavedPlaylist {
            name: String::from("My List eq_auto=on"),
            song_ids: vec![String::from("song-1")],
        },
        SavedPlaylist {
            name: String::from("My List"),
            song_ids: vec![String::from("song-2")],
        },
    ]);

    // Two whole `user_playlist=` rows and no injected `eq_auto=on` line.
    let text = settings.to_text();
    let rows: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("user_playlist="))
        .collect();
    assert_eq!(rows.len(), 2);
    assert!(!text.lines().any(|line| line.starts_with("eq_auto=on")));
    assert!(!Settings::from_text(&text).eq_auto);
    assert_eq!(text, scrubbed.to_text());
    assert_eq!(Settings::from_text(&text), scrubbed);
}

// The two id rows the writer carries — `recently_played=` and
// `current_track=` — hold the played song's id verbatim, and the file is
// line-based: an id carrying a line break (a seam answers with one, or a
// future producer of ids lets one through) would split its row in two and
// let the id's tail be read as settings lines of its own (`song-7\neq_auto=on`
// would even flip a visible setting). The writer therefore flattens
// line breaks to spaces there too, like the `eq_custom_preset=` and
// `user_playlist=` names above — the play seams have no naming panel to
// refuse at.
#[test]
fn a_line_broken_played_id_writes_one_whole_settings_line() {
    let settings = Settings {
        recently_played: vec![
            String::from("song-7\neq_auto=on"),
            String::from("song-8\rshuffle=on"),
        ],
        current_track: Some(String::from("song-9\nvolume=1")),
        ..Settings::default()
    };
    let scrubbed = Settings {
        recently_played: vec![
            String::from("song-7 eq_auto=on"),
            String::from("song-8 shuffle=on"),
        ],
        current_track: Some(String::from("song-9 volume=1")),
        ..Settings::default()
    };

    // Two whole `recently_played=` tokens and one whole `current_track=`
    // row; no injected settings line of any tail's own.
    let text = settings.to_text();
    assert!(!text.lines().any(|line| line.starts_with("eq_auto=on")));
    assert!(!text.lines().any(|line| line.starts_with("shuffle=on")));
    assert!(!text.lines().any(|line| line.starts_with("volume=1")));
    assert_eq!(text, scrubbed.to_text());
    assert_eq!(Settings::from_text(&text), scrubbed);
}

// The same line-based file shape holds for a saved list's ids at the
// writer: the save flow copies them verbatim from the showing list
// (`save_list/save.rs`), and an id is seam text like a played id, so one
// carrying a line break would split the list's `user_playlist=` row in
// two and let the id's tail be read as settings lines of its own (an id
// like `song-7\neq_auto=on` would even flip a visible setting), so the
// writer flattens line breaks to spaces there too, like the
// `recently_played=` and `current_track=` id rows do.
#[test]
fn a_line_broken_playlist_song_id_writes_one_whole_settings_line() {
    let mut settings = Settings::default();
    settings.set_saved_playlists(vec![
        SavedPlaylist {
            name: String::from("My List"),
            song_ids: vec![String::from("song-7\neq_auto=on")],
        },
        SavedPlaylist {
            name: String::from("Other"),
            song_ids: vec![String::from("song-8\rshuffle=on")],
        },
    ]);
    let mut scrubbed = Settings::default();
    scrubbed.set_saved_playlists(vec![
        SavedPlaylist {
            name: String::from("My List"),
            song_ids: vec![String::from("song-7 eq_auto=on")],
        },
        SavedPlaylist {
            name: String::from("Other"),
            song_ids: vec![String::from("song-8 shuffle=on")],
        },
    ]);

    // Two whole `user_playlist=` rows and no injected settings line of
    // any tail's own.
    let text = settings.to_text();
    assert_eq!(
        text.lines()
            .filter(|line| line.starts_with("user_playlist="))
            .count(),
        2
    );
    assert!(!text.lines().any(|line| line.starts_with("eq_auto=on")));
    assert!(!text.lines().any(|line| line.starts_with("shuffle=on")));
    assert_eq!(text, scrubbed.to_text());
    assert_eq!(Settings::from_text(&text), scrubbed);
}
