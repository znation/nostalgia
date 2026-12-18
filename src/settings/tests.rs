use super::*;
use crate::test_support::saved_playlist;

mod bookmarks;
mod display_and_window_fields;
mod line_breaks;
mod parse_reports;
mod resume_and_notes;
mod saved_lists;
mod tolerant_parsing;
mod window_state;

fn state_with_every_field_set() -> AppState {
    let mut state = AppState::default();
    state.set_volume(0.8);
    state.current_track = Some("song-1".to_string());
    state.resume_positions.insert("song-1".to_string(), 37);
    state
        .notes
        .insert("song-1".to_string(), "Great take".to_string());
    state.set_balance(-0.35);
    state.repeat = true;
    state.shuffle = true;
    state.manual_advance = true;
    state.eq_enabled = true;
    state.eq_auto = true;
    state.set_eq_preamp(3.5);
    state.set_eq_band(0, -4.0);
    state.set_eq_band(9, 7.5);
    state
}

#[test]
fn from_state_of_a_default_state_is_the_default_snapshot() {
    assert_eq!(
        Settings::from_state(&AppState::default()),
        Settings::default()
    );
}

#[test]
fn to_text_round_trips_every_field() {
    let mut state = state_with_every_field_set();
    let rock = *equalizer::PRESETS
        .iter()
        .find(|preset| preset.name == "Rock")
        .unwrap();
    state.apply_eq_preset(rock);

    let mut settings = Settings::from_state(&state);
    settings.set_time_display_remaining(true);
    settings.set_visualizer_mode(VisualizerMode::Off);
    settings.set_autoscroll(false);
    settings.set_eq_panel_visible(false);
    settings.set_library_panel_visible(false);
    settings.set_playlist_window_visible(true);
    settings.set_playlist_window_shaded(true);
    settings.set_visualization_window_visible(true);
    settings.set_always_on_top(true);
    settings.set_shaded(true);
    settings.set_window_position(Some((120.0, -40.5)));
    settings.set_playlist_window_position(Some((300.0, 40.0)));
    settings.set_visualization_window_position(Some((-30.0, 80.0)));
    settings.set_title_format(Some("%n%a - %t".to_string()));
    settings.set_skin(Some("/packs/classic.wsz".to_string()));
    settings.set_music_kit_user_token(Some("a.b.c".to_string()));
    settings.set_recently_played(vec!["song-3".to_string(), "song-1".to_string()]);
    assert_eq!(Settings::from_text(&settings.to_text()), settings);
    assert!(Settings::from_text(&settings.to_text()).time_display_remaining());
    assert_eq!(
        Settings::from_text(&settings.to_text()).visualizer_mode(),
        VisualizerMode::Off
    );
    assert!(!Settings::from_text(&settings.to_text()).autoscroll());
    assert!(!Settings::from_text(&settings.to_text()).eq_panel_visible());
    assert!(!Settings::from_text(&settings.to_text()).library_panel_visible());
    assert!(Settings::from_text(&settings.to_text()).playlist_window_visible());
    assert!(Settings::from_text(&settings.to_text()).playlist_window_shaded());
    assert_eq!(
        Settings::from_text(&settings.to_text()).playlist_window_position(),
        Some((300.0, 40.0))
    );
    assert!(Settings::from_text(&settings.to_text()).visualization_window_visible());
    assert_eq!(
        Settings::from_text(&settings.to_text()).visualization_window_position(),
        Some((-30.0, 80.0))
    );
    assert!(Settings::from_text(&settings.to_text()).always_on_top());
    assert!(Settings::from_text(&settings.to_text()).shaded());

    let custom = Settings {
        eq_preset: None,
        ..settings
    };
    assert_eq!(Settings::from_text(&custom.to_text()), custom);
}

#[test]
fn apply_to_clamps_out_of_range_values_through_the_state_setters() {
    let settings = Settings {
        volume: 2.0,
        balance: -2.0,
        eq_preamp: 99.0,
        eq_bands: [99.0; equalizer::BAND_COUNT],
        ..Settings::default()
    };
    let mut state = AppState::default();
    settings.apply_to(&mut state);

    assert_eq!(state.volume(), 1.0);
    assert_eq!(state.balance(), -1.0);
    assert_eq!(state.eq_preamp(), equalizer::GAIN_MAX_DB);
    assert!(
        state
            .eq_bands()
            .iter()
            .all(|gain| *gain == equalizer::GAIN_MAX_DB)
    );
}

#[test]
fn apply_to_restores_a_near_center_balance_without_snapping_it() {
    // The Balance center detent's restore clause: the boot restore goes
    // through the plain clamped setter, so a saved balance inside
    // `BALANCE_CENTER_SNAP` of center comes back exactly as saved. The drag's
    // snap applies only to `BalanceChange` messages. The state starts off-
    // center on purpose: a restore that ran the drag's snap would move a
    // near-center saved value toward zero, and this test would fail.
    let saved = Settings {
        balance: 0.05,
        ..Settings::default()
    };
    let mut state = AppState::default();
    state.set_balance(0.3);
    saved.apply_to(&mut state);
    assert_eq!(state.balance(), 0.05);

    let saved = Settings {
        balance: -0.09,
        ..Settings::default()
    };
    state.set_balance(-0.3);
    saved.apply_to(&mut state);
    assert_eq!(state.balance(), -0.09);
}

#[test]
fn infinite_numbers_load_and_clamp_to_the_range_ends() {
    // Unlike `NaN`, an infinity is kept by the parser and clamped by the
    // state setters, so it lands on the nearest range end.
    let settings =
        Settings::from_text("volume=inf\nbalance=-inf\neq_preamp=infinity\neq_band_0=-inf\n");
    let mut state = AppState::default();
    settings.apply_to(&mut state);

    assert_eq!(state.volume(), 1.0);
    assert_eq!(state.balance(), -1.0);
    assert_eq!(state.eq_preamp(), equalizer::GAIN_MAX_DB);
    assert_eq!(state.eq_bands()[0], equalizer::GAIN_MIN_DB);
}

#[test]
fn apply_to_restores_a_saved_preset() {
    let rock = *equalizer::PRESETS
        .iter()
        .find(|preset| preset.name == "Rock")
        .unwrap();
    let settings = Settings {
        repeat: true,
        eq_enabled: true,
        eq_preset: Some(rock),
        ..Settings::default()
    };
    let mut state = AppState::default();
    settings.apply_to(&mut state);

    assert!(state.repeat);
    assert!(state.eq_enabled);
    assert_eq!(state.eq_preset(), Some(rock));
    assert_eq!(state.eq_preamp(), rock.preamp);
    assert_eq!(state.eq_bands(), rock.bands);
}

#[test]
fn library_view_round_trips_and_ignores_unknown_words() {
    assert_eq!(Settings::default().library_view(), LibraryView::Artists);
    let mut settings = Settings::default();
    settings.set_library_view(LibraryView::Playlists);
    assert!(settings.to_text().contains("library_view=playlists"));
    assert_eq!(Settings::from_text(&settings.to_text()), settings);
    assert_eq!(
        Settings::from_text("library_view=bogus\n").library_view(),
        LibraryView::Artists
    );
    assert_eq!(
        Settings::from_text("volume=0.5\n").library_view(),
        LibraryView::Artists
    );
}

// The `title_format=` line round-trips like the other free-text rows: an
// unset format writes none, an empty value clears, and the tokens are
// carried verbatim for the presentation layer to render.
#[test]
fn title_format_round_trips_and_defaults_to_none() {
    let none = Settings::default();
    assert_eq!(none.title_format(), None);
    assert!(
        !none.to_text().contains("title_format="),
        "an unset format writes no line"
    );
    assert_eq!(
        Settings::from_text("volume=0.5\n").title_format(),
        None,
        "a missing title_format line must fall back to no format"
    );
    assert_eq!(
        Settings::from_text("title_format=\n").title_format(),
        None,
        "an empty value must fall back to no format"
    );

    let mut saved = none.clone();
    saved.set_title_format(Some("%n%a - %t".to_string()));
    assert!(saved.to_text().contains("title_format=%n%a - %t"));
    assert_eq!(
        Settings::from_text(&saved.to_text()).title_format(),
        Some("%n%a - %t"),
        "a saved format must survive the round trip"
    );
    // A literal `%%` and an unknown token are free text: the codec carries
    // them verbatim and the presentation layer renders them.
    saved.set_title_format(Some("%% %x".to_string()));
    assert_eq!(
        Settings::from_text(&saved.to_text()).title_format(),
        Some("%% %x"),
        "an escaped or unknown token must survive the round trip"
    );
    // The Preferences box and the remote commands refuse a control character,
    // so a hand-edited line carrying one must not seed a format either.
    for value in ["title_format=%a\t%t", "title_format=%a\u{1b}[1m%t"] {
        assert_eq!(
            Settings::from_text(value).title_format(),
            None,
            "{value:?} must not seed a format"
        );
    }
}

// The `skin=` line round-trips like the other free-text rows: an unset path
// writes none, an empty value clears it, and a path is carried verbatim for
// the launch loader to open.
#[test]
fn skin_path_round_trips_and_defaults_to_none() {
    let none = Settings::default();
    assert_eq!(none.skin(), None);
    assert!(
        !none.to_text().contains("skin="),
        "an unset skin writes no line"
    );
    assert_eq!(
        Settings::from_text("volume=0.5\n").skin(),
        None,
        "a missing skin line must fall back to the base skin"
    );
    assert_eq!(
        Settings::from_text("skin=\n").skin(),
        None,
        "an empty value must fall back to the base skin"
    );

    let mut saved = none.clone();
    saved.set_skin(Some("/home/me/packs/classic.wsz".to_string()));
    assert!(saved.to_text().contains("skin=/home/me/packs/classic.wsz"));
    assert_eq!(
        Settings::from_text(&saved.to_text()).skin(),
        Some("/home/me/packs/classic.wsz"),
        "a saved skin path must survive the round trip"
    );
}

// The `last_play_url=` line round-trips like the other free-text rows: no
// successful play writes no line, an unset value writes none, and a URL is
// carried verbatim for the next open's seed.
#[test]
fn last_play_url_round_trips_and_defaults_to_none() {
    let none = Settings::default();
    assert_eq!(none.last_play_url(), None);
    assert!(
        !none.to_text().contains("last_play_url="),
        "no played URL writes no line"
    );
    assert_eq!(
        Settings::from_text("volume=0.5\n").last_play_url(),
        None,
        "a missing URL line must fall back to no URL"
    );
    assert_eq!(
        Settings::from_text("last_play_url=\n").last_play_url(),
        None,
        "an empty value must fall back to no URL"
    );

    let url = "https://example.test/radio?stream=1";
    let mut saved = none.clone();
    saved.set_last_play_url(Some(url.to_string()));
    assert!(saved.to_text().contains(&format!("last_play_url={url}")));
    assert_eq!(
        Settings::from_text(&saved.to_text()).last_play_url(),
        Some(url),
        "a saved URL must survive the round trip"
    );
}

// The `key-<action>=<keysym>` rows round-trip like the other settings values:
// no override writes no line, an empty value is stored as the unbound action,
// and a malformed or unknown row reports and leaves the classic table alone.
#[test]
fn keymap_lines_round_trip_and_report_their_bad_forms() {
    let none = Settings::default();
    assert!(none.keymap().overrides().next().is_none());
    assert!(
        !none.to_text().contains("key-"),
        "no override writes no key line"
    );

    let mut keymap = none.keymap().clone();
    assert!(keymap.set("next", "j").is_ok());
    assert!(keymap.set("stop", "").is_ok());
    let mut saved = none.clone();
    saved.set_keymap(keymap.clone());
    let text = saved.to_text();
    assert!(text.contains("key-next=j\n"), "the moved key is written");
    assert!(
        text.contains("key-stop=\n"),
        "the unbound action is written"
    );
    assert_eq!(
        Settings::from_text(&text).keymap(),
        &keymap,
        "the overrides must survive the round trip"
    );

    let (loaded, reports) = Settings::from_text_with_reports(
        "key-next=hyper+j\nkey-nope=j\nkey-next=j\nkey-stop=z\nkey-stop=hyper+z\nkey-play=j\n",
    );
    let report_for = |key: &str| {
        reports
            .iter()
            .find(|report| report.contains(key))
            .unwrap_or_else(|| panic!("no report for {key}: {reports:?}"))
    };
    assert!(
        report_for("key-next").contains("not a valid keysym"),
        "a malformed keysym says so: {:?}",
        report_for("key-next")
    );
    assert!(
        report_for("key-nope").contains("unknown action"),
        "an unknown action says so: {:?}",
        report_for("key-nope")
    );
    assert!(
        report_for("key-stop").contains("keeps the binding it already had"),
        "a refused row keeps an earlier moved binding, not the classic one: {:?}",
        report_for("key-stop")
    );
    assert!(
        report_for("key-play").contains("the 'next' override"),
        "a duplicate keysym names the action that claimed it: {:?}",
        report_for("key-play")
    );
    assert_eq!(
        loaded.keymap().override_for("next"),
        Some(&Some(
            crate::settings::keymap::KeyChord::parse("j").unwrap()
        )),
        "the valid later line still applies"
    );
    assert_eq!(
        loaded.keymap().override_for("stop"),
        Some(&Some(
            crate::settings::keymap::KeyChord::parse("z").unwrap()
        )),
        "a later refused row leaves the earlier binding in place"
    );
}

// The `audio_device=` line is conditional: absent or empty means the host
// default, and a name round-trips verbatim.
#[test]
fn audio_device_round_trips_and_absent_means_the_default() {
    let default = Settings::default();
    assert_eq!(default.audio_device(), None);
    assert!(
        !default
            .to_text()
            .lines()
            .any(|line| line.starts_with("audio_device=")),
        "an unset device must write no line"
    );

    let mut saved = default.clone();
    saved.set_audio_device(Some("Headphones".to_string()));
    let text = saved.to_text();
    assert!(
        text.lines().any(|line| line == "audio_device=Headphones"),
        "the picked device must be written: {text}"
    );
    assert_eq!(
        Settings::from_text(&text).audio_device(),
        Some("Headphones"),
        "the saved name must round-trip"
    );
    assert_eq!(
        Settings::from_text("audio_device=\n").audio_device(),
        None,
        "an empty line is the host default"
    );
}

// The `fade_out_secs=` line is always written and round-trips a whole
// number in 1..=10; an absent line and every out-of-range or non-numeric
// value fall back to the two-second default.
#[test]
fn fade_out_secs_round_trips_and_keeps_the_default_for_unusable_values() {
    let default = Settings::default();
    assert_eq!(default.fade_out_secs(), DEFAULT_FADE_OUT_SECS);
    assert!(
        default
            .to_text()
            .lines()
            .any(|line| line == "fade_out_secs=2"),
        "the default length must be written even when unset: {}",
        default.to_text()
    );
    assert_eq!(
        Settings::from_text("volume=0.5\n").fade_out_secs(),
        DEFAULT_FADE_OUT_SECS,
        "a missing line must fall back to the default"
    );

    let mut saved = default.clone();
    saved.set_fade_out_secs(7);
    assert!(
        saved
            .to_text()
            .lines()
            .any(|line| line == "fade_out_secs=7")
    );
    assert_eq!(
        Settings::from_text(&saved.to_text()).fade_out_secs(),
        7,
        "a saved in-range length must survive the round trip"
    );

    for bad in ["0", "11", "abc", "2.5", "-1"] {
        assert_eq!(
            Settings::from_text(&format!("fade_out_secs={bad}\n")).fade_out_secs(),
            DEFAULT_FADE_OUT_SECS,
            "{bad:?} must leave the default length"
        );
    }
    let (_, reports) = Settings::from_text_with_reports("fade_out_secs=11\n");
    assert!(
        reports
            .iter()
            .any(|report| report.contains("fade_out_secs")),
        "an unusable value must be reported: {reports:?}"
    );
}

#[test]
fn current_track_round_trips_and_defaults_to_none() {
    let none = Settings::default();
    assert_eq!(none.current_track, None);
    assert!(
        none.to_text().lines().any(|line| line == "current_track="),
        "a missing track writes an empty current_track line"
    );
    assert_eq!(
        Settings::from_text(&none.to_text()).current_track,
        None,
        "an empty value must fall back to no track"
    );
    assert_eq!(
        Settings::from_text("volume=0.5\n").current_track,
        None,
        "a missing current_track line must fall back to no track"
    );

    let mut saved = none.clone();
    saved.current_track = Some("song-42".to_string());
    assert!(saved.to_text().contains("current_track=song-42"));
    assert_eq!(
        Settings::from_text(&saved.to_text()).current_track,
        Some("song-42".to_string()),
        "a saved id must survive the round trip"
    );
    assert_eq!(
        Settings::from_text("current_track=a=b\n").current_track,
        Some("a=b".to_string()),
        "an id containing '=' must keep everything past the first '='"
    );
}

// A steady save rewrites the snapshot every second for a new resume position,
// so the blocks that grow with the library — saved lists and notes — are
// rendered once per shared value instead of once per save. Replacing either
// shared value renders that block again, and the unchanged block is reused.
#[test]
fn repeated_renders_reuse_the_saved_list_and_note_segments() {
    let mut settings = Settings::default();
    settings.set_saved_playlists(vec![saved_playlist("Mix", &["song-1", "song-2"])]);
    settings.set_notes(BTreeMap::from([(
        "song-1".to_string(),
        "Great take".to_string(),
    )]));

    let saved_before = crate::settings::text::saved_playlist_segment_render_count();
    let notes_before = crate::settings::text::note_segment_render_count();
    let first = settings.to_text();
    assert_eq!(
        crate::settings::text::saved_playlist_segment_render_count(),
        saved_before + 1
    );
    assert_eq!(
        crate::settings::text::note_segment_render_count(),
        notes_before + 1
    );

    assert_eq!(settings.to_text(), first, "a repeated render is unchanged");
    assert_eq!(
        crate::settings::text::saved_playlist_segment_render_count(),
        saved_before + 1,
        "the unchanged saved-list block is reused"
    );
    assert_eq!(
        crate::settings::text::note_segment_render_count(),
        notes_before + 1,
        "the unchanged note block is reused"
    );

    settings.set_notes(BTreeMap::from([
        ("song-1".to_string(), "Great take".to_string()),
        ("song-2".to_string(), "Buy this one".to_string()),
    ]));
    let changed_notes = settings.to_text();
    assert!(changed_notes.contains("note-song-2=Buy this one\n"));
    assert_eq!(
        crate::settings::text::saved_playlist_segment_render_count(),
        saved_before + 1,
        "a changed note map leaves the saved-list block cached"
    );
    assert_eq!(
        crate::settings::text::note_segment_render_count(),
        notes_before + 2,
        "a replaced note map renders its block again"
    );

    settings.set_saved_playlists(vec![saved_playlist("Mix", &["song-3"])]);
    let changed_lists = settings.to_text();
    assert!(changed_lists.contains("user_playlist=Mix:song-3\n"));
    assert!(!changed_lists.contains("song-1,song-2"));
    assert_eq!(
        crate::settings::text::saved_playlist_segment_render_count(),
        saved_before + 2,
        "a replaced saved-list value renders its block again"
    );
    assert_eq!(
        crate::settings::text::note_segment_render_count(),
        notes_before + 2,
        "a changed saved-list value leaves the note block cached"
    );
}

#[test]
fn music_kit_user_token_round_trips_and_defaults_to_none() {
    let none = Settings::default();
    assert_eq!(none.music_kit_user_token(), None);
    assert!(
        !none.to_text().contains("music_kit_user_token"),
        "an absent token writes no token line"
    );
    assert_eq!(
        Settings::from_text(&none.to_text()).music_kit_user_token(),
        None,
        "a file with no token line must fall back to none"
    );
    assert_eq!(
        Settings::from_text("volume=0.5\n").music_kit_user_token(),
        None,
        "a missing token line must fall back to none"
    );
    // An empty value means the line was saved blank (a hand-edited
    // deletion, say): that is no token.
    assert_eq!(
        Settings::from_text("music_kit_user_token=\n").music_kit_user_token(),
        None
    );

    let mut saved = none.clone();
    saved.set_music_kit_user_token(Some("a.b.c".to_string()));
    assert!(saved.to_text().contains("music_kit_user_token=a.b.c"));
    assert_eq!(
        Settings::from_text(&saved.to_text()).music_kit_user_token(),
        Some("a.b.c")
    );
    // Formatting is not the codec's job (`seed_session` validates at
    // boot), so unJWT-shaped text is stored verbatim.
    assert_eq!(
        Settings::from_text("music_kit_user_token=leftover\n").music_kit_user_token(),
        Some("leftover")
    );
}

// The saved token is a bearer credential: anything that prints a snapshot —
// an `assert_eq!` failure, a log line, a panic payload — must not print it.
// The file itself is already published owner-only for the same reason.
#[test]
fn a_printed_settings_snapshot_omits_the_saved_user_token() {
    let mut settings = Settings::default();
    settings.set_music_kit_user_token(Some("sensitive.signin.token".to_string()));
    let printed = format!("{settings:?}");
    assert!(
        !printed.contains("sensitive.signin.token"),
        "a printed snapshot must not carry the token: {printed}"
    );
    assert!(
        printed.contains("<redacted>"),
        "the redacted marker keeps the field visible: {printed}"
    );
    // The value is still there and still compared — only printing changed.
    assert_eq!(
        settings.music_kit_user_token(),
        Some("sensitive.signin.token")
    );
    assert_eq!(Settings::from_text(&settings.to_text()), settings);
    // An absent token prints as none and carries no marker.
    let printed_none = format!("{:?}", Settings::default());
    assert!(!printed_none.contains("<redacted>"), "{printed_none}");
}

#[test]
fn apply_to_restores_the_saved_current_track_stopped() {
    let saved = Settings {
        current_track: Some("song-1".to_string()),
        ..Settings::default()
    };
    let mut state = AppState::default();
    saved.apply_to(&mut state);
    assert_eq!(state.current_track.as_deref(), Some("song-1"));
    assert!(!state.is_playing, "the restored track sits stopped");
    assert!(!state.paused, "the restored track is not paused");

    let mut second = AppState::default();
    second.current_track = Some("song-1".to_string());
    Settings::default().apply_to(&mut second);
    assert_eq!(
        second.current_track, None,
        "a boot with no saved track loads none"
    );
}

#[test]
fn scalars_match_ignores_the_player_owned_lists() {
    let base = Settings::default();
    let mut lists = Settings::default();
    lists.set_eq_custom_presets(vec![CustomPreset {
        name: "Bright".to_string(),
        preamp: 1.0,
        bands: [2.0; equalizer::BAND_COUNT],
    }]);
    lists.set_saved_playlists(vec![saved_playlist("Morning Drive", &["song-0", "song-1"])]);
    lists.set_saved_playlist_remotes(BTreeMap::from([(
        "Morning Drive".to_string(),
        "library-playlists.p.remote".to_string(),
    )]));
    lists.set_recently_played(vec!["song-0".to_string()]);
    lists.set_bookmarks(vec!["https://radio.example/live".to_string()]);

    // The caller compares those five lists by reference before calling, so
    // they must not decide the scalar compare.
    assert!(base.scalars_match(&lists));
    assert!(lists.scalars_match(&base));
}

#[test]
fn scalars_match_reports_a_changed_scalar() {
    let base = Settings::default();

    let mut moved = Settings::default();
    moved.set_window_position(Some((12.0, 34.0)));
    assert!(!base.scalars_match(&moved));

    let mut playlist_open = Settings::default();
    playlist_open.set_playlist_window_visible(true);
    assert!(!base.scalars_match(&playlist_open));

    let mut playlist_moved = Settings::default();
    playlist_moved.set_playlist_window_position(Some((5.0, 6.0)));
    assert!(!base.scalars_match(&playlist_moved));

    let mut visualization = Settings::default();
    visualization.set_visualization_window_visible(true);
    assert!(!base.scalars_match(&visualization));

    let mut visualization_moved = Settings::default();
    visualization_moved.set_visualization_window_position(Some((7.0, 8.0)));
    assert!(!base.scalars_match(&visualization_moved));

    let mut view = Settings::default();
    view.set_library_view(LibraryView::Playlists);
    assert!(!base.scalars_match(&view));

    let mut token = Settings::default();
    token.set_music_kit_user_token(Some("ey1.user.ey".to_string()));
    assert!(!base.scalars_match(&token));

    let mut format = Settings::default();
    format.set_title_format(Some("%t".to_string()));
    assert!(!base.scalars_match(&format));

    let track = Settings {
        current_track: Some("song-7".to_string()),
        ..Settings::default()
    };
    assert!(!base.scalars_match(&track));

    // A list-only difference still changes the whole snapshot: the persist
    // path compares the lists by reference separately, but tests that compare
    // an adopted snapshot through `Settings::eq` rely on every field taking
    // part in equality, lists included.
    let mut lists = Settings::default();
    lists.set_saved_playlists(vec![saved_playlist("Morning Drive", &["song-0"])]);
    assert!(base.scalars_match(&lists));
    assert_ne!(base, lists);
}
