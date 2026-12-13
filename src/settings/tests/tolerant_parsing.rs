//! Settings tolerant-parsing tests: a leading BOM, malformed and unknown
//! lines, NaN numbers, and an unusable value for `shade`, `manual_advance`,
//! or `eq_auto` are skipped rather than failing the load, and every parsed
//! line round-trips back through `to_text` unchanged.

use super::*;

#[test]
fn from_text_ignores_a_leading_utf8_bom() {
    let settings = Settings::from_text("\u{feff}volume=0.25\nbalance=0.25\n");

    assert_eq!(
        settings.volume, 0.25,
        "a leading BOM is an encoding marker, not part of the first key"
    );
    assert_eq!(settings.balance, 0.25);
}

#[test]
fn shade_round_trips_and_ignores_malformed_values() {
    let unshaded = Settings::default();
    assert!(!unshaded.shaded());
    assert!(!Settings::from_text(&unshaded.to_text()).shaded());
    assert!(
        !Settings::from_text("volume=0.5\n").shaded(),
        "a missing shade line must fall back to unshaded"
    );

    let mut shaded = unshaded.clone();
    shaded.set_shaded(true);
    assert!(shaded.to_text().contains("shade=true"));
    assert!(
        Settings::from_text(&shaded.to_text()).shaded(),
        "a shaded window must survive the round trip"
    );

    assert!(
        !Settings::from_text("shade=false\n").shaded(),
        "an explicit false must stay unshaded"
    );
    assert!(
        !Settings::from_text("shade=\n").shaded(),
        "an empty value must fall back to unshaded"
    );
    assert!(
        !Settings::from_text("shade=yes\n").shaded(),
        "an unknown word must fall back to unshaded"
    );
}

#[test]
fn manual_advance_round_trips_and_ignores_malformed_values() {
    let off = Settings::default();
    assert!(!off.manual_advance);
    assert!(
        !Settings::from_text("volume=0.5\n").manual_advance,
        "a missing manual_advance line must fall back to off"
    );
    assert!(!Settings::from_text(&off.to_text()).manual_advance);

    let mut on = off.clone();
    on.manual_advance = true;
    assert!(on.to_text().contains("manual_advance=true"));
    assert!(
        Settings::from_text(&on.to_text()).manual_advance,
        "an enabled manual advance must survive the round trip"
    );
    let mut restored = AppState::default();
    Settings::from_text(&on.to_text()).apply_to(&mut restored);
    assert!(
        restored.manual_advance,
        "a saved manual advance must be restored on launch"
    );

    assert!(
        !Settings::from_text("manual_advance=false\n").manual_advance,
        "an explicit false must stay off"
    );
    assert!(
        !Settings::from_text("manual_advance=\n").manual_advance,
        "an empty value must fall back to off"
    );
    assert!(
        !Settings::from_text("manual_advance=yes\n").manual_advance,
        "an unknown word must fall back to off"
    );
}

#[test]
fn eq_auto_round_trips_and_ignores_malformed_values() {
    let off = Settings::default();
    assert!(!off.eq_auto);
    assert!(!Settings::from_text(&off.to_text()).eq_auto);
    assert!(
        !Settings::from_text("volume=0.5\n").eq_auto,
        "a missing eq_auto line must fall back to off"
    );

    let mut on = off.clone();
    on.eq_auto = true;
    assert!(on.to_text().contains("eq_auto=true"));
    assert!(
        Settings::from_text(&on.to_text()).eq_auto,
        "an enabled AUTO must survive the round trip"
    );

    assert!(
        !Settings::from_text("eq_auto=false\n").eq_auto,
        "an explicit false must stay off"
    );
    assert!(
        !Settings::from_text("eq_auto=\n").eq_auto,
        "an empty value must fall back to off"
    );
    assert!(
        !Settings::from_text("eq_auto=yes\n").eq_auto,
        "an unknown word must fall back to off"
    );
}

#[test]
fn from_text_ignores_nan_numbers() {
    // `f32::from_str` accepts `NaN`, but it is not a value the player can
    // use: an ignored line must fall back to its default, not to whichever
    // neutral value a later clamp happens to choose (volume's is silence).
    let text = "volume=NaN\n\
                balance=NaN\n\
                eq_preamp=NaN\n\
                eq_band_0=NaN\n";
    assert_eq!(Settings::from_text(text), Settings::default());

    let recovered = Settings::from_text("volume=NaN\nvolume=0.25\n");
    assert_eq!(recovered.volume, 0.25, "a later valid line still applies");
}

#[test]
fn from_text_ignores_malformed_and_unknown_lines() {
    let text = "volume=not-a-number\n\
                balance=abc\n\
                repeat=yes\n\
                shuffle=1\n\
                manual_advance=maybe\n\
                eq_enabled=maybe\n\
                eq_auto=maybe\n\
                eq_preamp=high\n\
                eq_band_10=3\n\
                eq_band_x=2\n\
                eq_band_0=NaN\n\
                eq_preset=Unknown\n\
                time_display=sideways\n\
                visualizer_visible=maybe\n\
                visualizer_mode=maybe\n\
                autoscroll=maybe\n\
                eq_panel_visible=maybe\n\
                library_panel_visible=maybe\n\
                visualization_window_visible=maybe\n\
                always_on_top=yes\n\
                shade=yes\n\
                mystery=1\n";
    assert_eq!(Settings::from_text(text), Settings::default());
}

#[test]
fn a_later_eq_preset_line_clears_or_keeps_an_earlier_one() {
    let rock = *equalizer::PRESETS
        .iter()
        .find(|preset| preset.name == "Rock")
        .unwrap();

    let cleared = Settings::from_text("eq_preset=Rock\neq_preset=\n");
    assert_eq!(cleared.eq_preset, None);

    let kept = Settings::from_text("eq_preset=Rock\neq_preset=Unknown\n");
    assert_eq!(kept.eq_preset, Some(rock));
}

// The signed-out Recently Played list is one `recently_played=` line of
// ids only, no `:`-split name: trimmed tokens, empty ones dropped, order
// kept verbatim (newest first), stored only when at least one id
// survives. It is written only when non-empty, sits after the
// `user_playlist=` lines in the file, and must round-trip untouched —
// byte-for-byte id lists, order included.
#[test]
fn recently_played_line_round_trips_and_skips_the_malformed_values() {
    let text = "user_playlist=Morning Drive:song-1\n\
                recently_played=song-2, song-1 ,\n\
                recently_played:no-equals-line\n\
                recently_played=\n";
    let settings = Settings::from_text(text);
    // The empty tokens disappear; the order the file carried stays; only
    // the line with surviving ids is stored, and the blank line left the
    // stored value alone.
    assert_eq!(
        settings.recently_played(),
        &["song-2".to_string(), "song-1".to_string()]
    );

    assert_eq!(Settings::from_text(&settings.to_text()), settings);
    let written = settings.to_text();
    assert!(written.contains("recently_played=song-2,song-1\n"));
    let playlist_line = written
        .find("user_playlist=")
        .expect("the same snapshot carries the saved playlists");
    let played_line = written.find("recently_played=").unwrap();
    assert!(playlist_line < played_line);
    // A default snapshot writes no played-ids line at all.
    assert!(!Settings::default().to_text().contains("recently_played"));
}

#[test]
fn a_bloated_recently_played_line_keeps_only_the_newest_ids() {
    // A corrupted file can hold far more ids than the player could ever show:
    // the line is unbounded, so a hand-edited or half-corrupted one carries as
    // many ids as the 1 MiB read cap allows. The parse keeps the newest
    // RECENTLY_PLAYED_LIMIT — the file's ids are newest first — and drops the
    // dead tail no view could list, so the launch seed stays small.
    let ids: Vec<String> = (0..text::RECENTLY_PLAYED_LIMIT + 25)
        .map(|index| format!("song-{index}"))
        .collect();
    // Newest first, so the newest id leads and the tail is dead weight.
    let newest_first: Vec<&str> = ids.iter().rev().map(String::as_str).collect();
    let bloated = format!("recently_played={}\n", newest_first.join(","));

    let settings = Settings::from_text(&bloated);
    let kept = settings.recently_played();

    assert_eq!(kept.len(), text::RECENTLY_PLAYED_LIMIT);
    assert_eq!(kept.first().map(String::as_str), Some("song-536"));
    // The oldest kept id is song-25, the 512th newest; song-24 and below are
    // the tail that gets dropped.
    assert_eq!(kept.last().map(String::as_str), Some("song-25"));
    // Re-saving writes only the kept ids, so the file shrinks back.
    let written = Settings::from_text(&settings.to_text()).to_text();
    assert_eq!(
        written
            .lines()
            .find(|line| line.starts_with("recently_played="))
            .expect("the snapshot still carries the played ids")
            .split(',')
            .count(),
        text::RECENTLY_PLAYED_LIMIT
    );
    assert!(!written.contains("song-24,"));
    // A repeated-id corruption — one id over and over — is bounded the same
    // way rather than seeding thousands of rows for the boot resolve to walk.
    let repeated = format!(
        "recently_played={}\n",
        vec!["song-1"; text::RECENTLY_PLAYED_LIMIT + 40].join(",")
    );
    assert_eq!(
        Settings::from_text(&repeated).recently_played().len(),
        text::RECENTLY_PLAYED_LIMIT
    );
}

#[test]
fn a_full_recently_played_list_the_player_wrote_survives_the_parse() {
    // The cap only trims a corrupted line. A list of exactly the cap's 512 ids
    // survives whole, and the longest line the player itself can write is the
    // row cap's worth (well under it), so a file it wrote is never cut.
    let ids: Vec<String> = (0..512).map(|index| format!("song-{index}")).collect();
    let line = format!("recently_played={}\n", ids.join(","));
    let settings = Settings::from_text(&line);
    assert_eq!(settings.recently_played().len(), 512);
    assert_eq!(
        settings.recently_played().first().map(String::as_str),
        Some("song-0")
    );
    assert_eq!(
        settings.recently_played().last().map(String::as_str),
        Some("song-511")
    );
}

// The saved custom curves are a repeated `eq_custom_preset=` line in the
// same family as `eq_preamp`/`eq_band_*`: every valid line loads in file
// order, `from_curve` clamps out-of-range gains, and a line without a
// `:`, a blank name, the wrong field count, or a malformed-or-NaN gain
// is skipped without failing the load. The whole list must round-trip
// through `to_text` → `from_text` untouched.
#[test]
fn eq_custom_preset_lines_round_trip_and_skip_the_malformed_ones() {
    let text = "eq_custom_preset=Very Fuzzed:2.5,1,2,3,4,5,6,7,8,9,10\n\
                eq_custom_preset=missingseparator\n\
                eq_custom_preset=:1,2,3,4,5,6,7,8,9,10,11\n\
                eq_custom_preset=   :1,2,3,4,5,6,7,8,9,10,11\n\
                eq_custom_preset=Short:1,2,3\n\
                eq_custom_preset=NaN gain:0,1,2,3,4,5,6,7,8,9,NaN\n\
                eq_custom_preset=Bad\u{1b}Name:2.5,1,2,3,4,5,6,7,8,9,10\n\
                eq_custom_preset=Clamped:99,-99,0,0,0,0,0,0,0,0,0\n";
    let settings = Settings::from_text(text);
    assert_eq!(settings.eq_custom_presets().len(), 2);
    let fuzzed = &settings.eq_custom_presets()[0];
    assert_eq!(fuzzed.name, "Very Fuzzed");
    assert_eq!(fuzzed.preamp, 2.5);
    assert_eq!(
        fuzzed.bands,
        [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0]
    );
    let clamped = &settings.eq_custom_presets()[1];
    assert_eq!(clamped.name, "Clamped");
    assert_eq!(clamped.preamp, equalizer::GAIN_MAX_DB);
    assert_eq!(clamped.bands[0], equalizer::GAIN_MIN_DB);

    // A hand-edited padded name stores the trimmed form, the same name the
    // Save preset panel would save.
    let padded = Settings::from_text("eq_custom_preset=  Very Fuzzed  :2.5,1,2,3,4,5,6,7,8,9,10\n");
    assert_eq!(padded.eq_custom_presets()[0].name, "Very Fuzzed");

    assert_eq!(Settings::from_text(&settings.to_text()), settings);
    assert!(
        settings
            .to_text()
            .contains("eq_custom_preset=Very Fuzzed:2.5")
    );
    // A default snapshot writes no custom lines at all.
    assert!(!Settings::default().to_text().contains("eq_custom_preset"));
}

#[test]
fn from_text_reads_the_last_band_and_trims_around_the_equals_sign() {
    let last = equalizer::BAND_COUNT - 1;
    let settings = Settings::from_text(&format!("  eq_band_{last} = 4.5 \n"));
    assert_eq!(settings.eq_bands[last], 4.5);
    assert_eq!(settings.eq_bands[0], 0.0);
}
