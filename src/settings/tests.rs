use super::*;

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
fn time_display_round_trips_both_words_and_ignores_unknown_values() {
    let elapsed = Settings::default();
    assert!(!elapsed.time_display_remaining());
    assert!(!Settings::from_text(&elapsed.to_text()).time_display_remaining());

    let mut remaining = elapsed.clone();
    remaining.set_time_display_remaining(true);
    assert!(remaining.to_text().contains("time_display=remaining"));
    assert!(
        Settings::from_text(&remaining.to_text()).time_display_remaining(),
        "remaining must survive the round trip"
    );

    assert!(
        !Settings::from_text("time_display=sideways\n").time_display_remaining(),
        "an unknown word must fall back to elapsed"
    );
}

#[test]
fn visualizer_mode_round_trips_and_reads_the_legacy_boolean() {
    let shown = Settings::default();
    assert_eq!(shown.visualizer_mode(), VisualizerMode::Spectrum);
    for mode in [
        VisualizerMode::Spectrum,
        VisualizerMode::Scope,
        VisualizerMode::Off,
    ] {
        let mut settings = shown.clone();
        settings.set_visualizer_mode(mode);
        assert!(
            settings
                .to_text()
                .contains(&format!("visualizer_mode={}", mode.key())),
            "the file must name {mode:?} by its key"
        );
        assert_eq!(
            Settings::from_text(&settings.to_text()).visualizer_mode(),
            mode,
            "every mode must survive the round trip"
        );
    }

    assert_eq!(
        Settings::from_text("visualizer_visible=true\n").visualizer_mode(),
        VisualizerMode::Spectrum,
        "the legacy true showed the spectrum's bars"
    );
    assert_eq!(
        Settings::from_text("visualizer_visible=false\n").visualizer_mode(),
        VisualizerMode::Off,
        "the legacy false hid the visualizer"
    );
    assert_eq!(
        Settings::from_text("visualizer_mode=maybe\n").visualizer_mode(),
        VisualizerMode::Spectrum,
        "an unknown value must fall back to the spectrum"
    );
}

#[test]
fn autoscroll_round_trips_and_ignores_malformed_values() {
    let scrolling = Settings::default();
    assert!(scrolling.autoscroll());
    assert!(Settings::from_text(&scrolling.to_text()).autoscroll());

    let mut stopped = scrolling.clone();
    stopped.set_autoscroll(false);
    assert!(stopped.to_text().contains("autoscroll=false"));
    assert!(
        !Settings::from_text(&stopped.to_text()).autoscroll(),
        "a stopped autoscroll must survive the round trip"
    );

    assert!(
        Settings::from_text("autoscroll=true\n").autoscroll(),
        "an explicit true must stay scrolling"
    );
    assert!(
        Settings::from_text("autoscroll=sideways\n").autoscroll(),
        "an unknown value must fall back to scrolling"
    );
}

#[test]
fn panel_visibility_round_trips_and_ignores_malformed_values() {
    let shown = Settings::default();
    assert!(shown.eq_panel_visible());
    assert!(shown.library_panel_visible());

    let mut eq_hidden = shown.clone();
    eq_hidden.set_eq_panel_visible(false);
    let back = Settings::from_text(&eq_hidden.to_text());
    assert!(!back.eq_panel_visible());
    assert!(back.library_panel_visible());

    let mut library_hidden = shown.clone();
    library_hidden.set_library_panel_visible(false);
    let back = Settings::from_text(&library_hidden.to_text());
    assert!(back.eq_panel_visible());
    assert!(!back.library_panel_visible());

    let unknown = Settings::from_text("eq_panel_visible=maybe\nlibrary_panel_visible=maybe\n");
    assert!(
        unknown.eq_panel_visible(),
        "an unknown value must fall back to shown"
    );
    assert!(unknown.library_panel_visible());
}

#[test]
fn visualization_window_round_trips_and_ignores_malformed_values() {
    let closed = Settings::default();
    assert!(!closed.visualization_window_visible());
    assert!(!Settings::from_text(&closed.to_text()).visualization_window_visible());

    let mut open = closed.clone();
    open.set_visualization_window_visible(true);
    assert!(open.to_text().contains("visualization_window_visible=true"));
    assert!(
        Settings::from_text(&open.to_text()).visualization_window_visible(),
        "an open visualization window must survive the round trip"
    );

    let (malformed, reports) =
        Settings::from_text_with_reports("visualization_window_visible=maybe\n");
    assert!(
        !malformed.visualization_window_visible(),
        "an unknown value must fall back to hidden"
    );
    assert_eq!(reports.len(), 1);
    assert!(reports[0].contains("line 1"), "{:?}", reports[0]);
    assert!(
        reports[0].contains("'visualization_window_visible' value 'maybe' cannot be used"),
        "{:?}",
        reports[0]
    );
}

// The visualization window's position is persisted beside its open flag and
// the other windows' positions, with the same conditional `x,y` pair syntax and
// malformed-value fallback.
#[test]
fn visualization_window_position_round_trips_and_ignores_malformed_values() {
    let mut settings = Settings::default();
    assert_eq!(settings.visualization_window_position(), None);
    assert!(!settings.to_text().contains("visualization_window_position"));

    settings.set_visualization_window_position(Some((-30.0, 80.5)));
    let written = settings.to_text();
    assert!(written.contains("visualization_window_position=-30,80.5"));
    assert_eq!(
        Settings::from_text(&written).visualization_window_position(),
        Some((-30.0, 80.5))
    );

    let (malformed, reports) =
        Settings::from_text_with_reports("visualization_window_position=abc\n");
    assert_eq!(malformed.visualization_window_position(), None);
    assert_eq!(reports.len(), 1);
    assert!(reports[0].contains("line 1"), "{:?}", reports[0]);
    assert!(
        reports[0].contains("'visualization_window_position' value 'abc' cannot be used"),
        "{:?}",
        reports[0]
    );

    for bad in ["10", "NaN,5", "inf,5", "5,-inf", "1,2,3"] {
        assert_eq!(
            Settings::from_text(&format!("visualization_window_position={bad}\n"))
                .visualization_window_position(),
            None,
            "{bad:?} must leave the visualization position unset"
        );
    }
}

#[test]
fn always_on_top_round_trips_and_ignores_malformed_values() {
    let unpinned = Settings::default();
    assert!(!unpinned.always_on_top());
    assert!(!Settings::from_text(&unpinned.to_text()).always_on_top());

    let mut pinned = unpinned.clone();
    pinned.set_always_on_top(true);
    assert!(pinned.to_text().contains("always_on_top=true"));
    assert!(
        Settings::from_text(&pinned.to_text()).always_on_top(),
        "a pinned window must survive the round trip"
    );

    assert!(
        !Settings::from_text("always_on_top=false\n").always_on_top(),
        "an explicit false must stay unpinned"
    );
    assert!(
        !Settings::from_text("always_on_top=yes\n").always_on_top(),
        "an unknown word must fall back to unpinned"
    );
}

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

// The saved custom curves are a repeated `eq_custom_preset=` line in the
// same family as `eq_preamp`/`eq_band_*`: every valid line loads in file
// order, `from_curve` clamps out-of-range gains, and a line without a
// `:`, a blank name, the wrong field count, or a malformed-or-NaN gain
// is skipped without failing the load. The whole list must round-trip
// through `to_text` → `from_text` untouched.
// The saved song lists are a repeated `user_playlist=` line: every
// valid line loads in file order, and a line without a `:`, a blank
// name, or an empty id list is skipped without failing the load. The
// whole list must round-trip through `to_text` → `from_text` untouched.
#[test]
fn user_playlist_lines_round_trip_and_skip_the_malformed_ones() {
    let text = "user_playlist=Morning Drive:song-1, song-2 ,song-3\n\
                user_playlist:no\n\
                user_playlist=:song-1\n\
                user_playlist=   :song-1\n\
                user_playlist=Empty list:\n\
                ignore-me=x\n";
    let settings = Settings::from_text(text);
    assert_eq!(settings.saved_playlists().len(), 1);
    let saved = &settings.saved_playlists()[0];
    assert_eq!(saved.name, "Morning Drive");
    assert_eq!(saved.song_ids, vec!["song-1", "song-2", "song-3"]);

    // A hand-edited padded name stores the trimmed form, the same name the
    // Save list panel would save.
    let padded = Settings::from_text("user_playlist=  Morning Drive  :song-1\n");
    assert_eq!(padded.saved_playlists()[0].name, "Morning Drive");

    assert_eq!(Settings::from_text(&settings.to_text()), settings);
    assert!(
        settings
            .to_text()
            .contains("user_playlist=Morning Drive:song-1,song-2,song-3")
    );
    // A default snapshot writes no saved-list lines at all.
    assert!(!Settings::default().to_text().contains("user_playlist"));
}

// The remote Apple Music id a signed-in save created is a
// `user_playlist_remote=<name>:<playlist-id>` line after the saved-list lines.
// A line without a `:`, a blank name or id, or a name no saved list carries
// is skipped; a later line for the same name replaces an earlier one; and the
// whole map round-trips through `to_text` → `from_text`.
#[test]
fn user_playlist_remote_lines_round_trip_and_skip_the_malformed_ones() {
    let text = "user_playlist=Mix:song-1\n\
                user_playlist_remote= Mix :p.1\n\
                user_playlist_remote=no-colon\n\
                user_playlist_remote=:p.2\n\
                user_playlist_remote=   :p.4\n\
                user_playlist_remote=Mix:\n\
                user_playlist_remote=Gone:p.3\n\
                user_playlist_remote= Mix : p.9 \n\
                ignore-me=x\n";
    let settings = Settings::from_text(text);

    assert_eq!(settings.saved_playlists().len(), 1);
    assert_eq!(
        settings
            .saved_playlist_remotes()
            .get("Mix")
            .map(String::as_str),
        Some("p.9"),
        "a later line for the same name replaces the earlier one"
    );
    assert_eq!(settings.saved_playlist_remotes().len(), 1);
    assert_eq!(Settings::from_text(&settings.to_text()), settings);
    assert!(
        settings
            .to_text()
            .contains("user_playlist=Mix:song-1\nuser_playlist_remote=Mix:p.9\n")
    );
    assert!(
        !Settings::default()
            .to_text()
            .contains("user_playlist_remote")
    );

    // A remote line before its saved-list line names no list yet, so it is
    // skipped; the writer's order (saved lists first) never produces that.
    let out_of_order =
        Settings::from_text("user_playlist_remote=Mix:p.1\nuser_playlist=Mix:song-1\n");
    assert!(out_of_order.saved_playlist_remotes().is_empty());
}

// A saved list's line is as unbounded as the Recently Played line: a damaged
// or hand-edited 1 MiB file can carry hundreds of thousands of comma-split
// ids on one `user_playlist=` row. The parse keeps only the leading
// SAVED_PLAYLIST_ID_LIMIT ids, so the snapshot (and the per-message comparison
// of it) stays bounded, and the next save writes the shortened line back.
#[test]
fn a_bloated_user_playlist_line_keeps_only_the_leading_ids() {
    let ids: Vec<String> = (0..text::SAVED_PLAYLIST_ID_LIMIT + 25)
        .map(|index| format!("song-{index}"))
        .collect();
    let bloated = format!("user_playlist=Huge:{}\n", ids.join(","));

    let settings = Settings::from_text(&bloated);
    let kept = &settings.saved_playlists()[0].song_ids;

    assert_eq!(kept.len(), text::SAVED_PLAYLIST_ID_LIMIT);
    assert_eq!(kept.first().map(String::as_str), Some("song-0"));
    let last_kept = format!("song-{}", text::SAVED_PLAYLIST_ID_LIMIT - 1);
    assert_eq!(kept.last().map(String::as_str), Some(last_kept.as_str()));
    // Re-saving writes only the kept ids, so the line shrinks back.
    let written = Settings::from_text(&settings.to_text()).to_text();
    let line = written
        .lines()
        .find(|line| line.starts_with("user_playlist="))
        .expect("the snapshot still carries the saved list");
    assert_eq!(line.split(',').count(), text::SAVED_PLAYLIST_ID_LIMIT);
    assert!(!written.contains(&format!("song-{},", text::SAVED_PLAYLIST_ID_LIMIT)));
}

// The cap only trims a corrupted line. A list as large as a full browse fetch
// (MAX_PAGES × 100 rows) is what the player itself can save, and it survives
// whole.
#[test]
fn a_player_sized_user_playlist_survives_the_parse() {
    let ids: Vec<String> = (0..1000).map(|index| format!("song-{index}")).collect();
    let line = format!("user_playlist=Big:{}\n", ids.join(","));

    let settings = Settings::from_text(&line);
    let kept = &settings.saved_playlists()[0].song_ids;

    assert_eq!(kept.len(), 1000);
    assert_eq!(kept.first().map(String::as_str), Some("song-0"));
    assert_eq!(kept.last().map(String::as_str), Some("song-999"));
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

// Stream bookmarks are one `bookmark=<url>` line each, in saved order. An
// empty value is skipped and reported; the two written URLs round-trip in the
// order the file carried, and a default snapshot writes no line at all.
#[test]
fn bookmarks_round_trip_in_saved_order() {
    let text = "bookmark=https://one.example/live\n\
                bookmark=   \n\
                bookmark= https://two.example/stream \n";
    let (settings, reports) = Settings::from_text_with_reports(text);

    assert_eq!(
        settings.bookmarks(),
        &[
            "https://one.example/live".to_string(),
            "https://two.example/stream".to_string()
        ]
    );
    assert_eq!(reports.len(), 1);
    assert!(reports[0].contains("line 2"), "{:?}", reports[0]);
    assert!(
        reports[0].contains("'bookmark' value '' cannot be used"),
        "{:?}",
        reports[0]
    );

    let written = settings.to_text();
    assert!(written.contains("bookmark=https://one.example/live\n"));
    let first = written.find("bookmark=https://one.example/live").unwrap();
    let second = written.find("bookmark=https://two.example/stream").unwrap();
    assert!(
        first < second,
        "the saved order must survive the round trip"
    );
    assert_eq!(Settings::from_text(&written), settings);
    assert!(!Settings::default().to_text().contains("bookmark="));
}

// A bookmark this process added merges like the other player-owned lists: it
// stays on this process's save, and a bookmark another player added is taken
// when this process left its own list alone.
#[test]
fn merged_with_keeps_the_bookmarks_this_process_added_and_takes_anothers() {
    let base = Settings::default();
    let mut ours = base.clone();
    ours.set_bookmarks(vec!["https://ours.example/live".to_string()]);
    let mut theirs = base.clone();
    theirs.volume = 0.9;

    let merged = ours.merged_with(&base, &theirs);
    assert_eq!(
        merged.bookmarks(),
        &["https://ours.example/live".to_string()]
    );
    assert_eq!(merged.volume, 0.9);

    let mut theirs_with_bookmark = base.clone();
    theirs_with_bookmark.set_bookmarks(vec!["https://theirs.example/live".to_string()]);
    let merged = base.merged_with(&base, &theirs_with_bookmark);
    assert_eq!(
        merged.bookmarks(),
        &["https://theirs.example/live".to_string()]
    );
}

#[test]
fn eq_custom_preset_lines_round_trip_and_skip_the_malformed_ones() {
    let text = "eq_custom_preset=Very Fuzzed:2.5,1,2,3,4,5,6,7,8,9,10\n\
                eq_custom_preset=missingseparator\n\
                eq_custom_preset=:1,2,3,4,5,6,7,8,9,10,11\n\
                eq_custom_preset=   :1,2,3,4,5,6,7,8,9,10,11\n\
                eq_custom_preset=Short:1,2,3\n\
                eq_custom_preset=NaN gain:0,1,2,3,4,5,6,7,8,9,NaN\n\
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

#[test]
fn from_text_reads_the_last_band_and_trims_around_the_equals_sign() {
    let last = equalizer::BAND_COUNT - 1;
    let settings = Settings::from_text(&format!("  eq_band_{last} = 4.5 \n"));
    assert_eq!(settings.eq_bands[last], 4.5);
    assert_eq!(settings.eq_bands[0], 0.0);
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

#[test]
fn window_position_round_trips_and_ignores_malformed_values() {
    let mut settings = Settings::default();
    assert!(!settings.to_text().contains("window_position"));

    settings.set_window_position(Some((120.0, -40.5)));
    assert!(settings.to_text().contains("window_position=120,-40.5"));
    assert_eq!(
        Settings::from_text(&settings.to_text()).window_position(),
        Some((120.0, -40.5))
    );

    for bad in ["abc", "10", "NaN,5", "inf,5", "5,-inf", "1,2,3"] {
        assert_eq!(
            Settings::from_text(&format!("window_position={bad}\n")).window_position(),
            None,
            "{bad:?} must leave the position unset"
        );
    }
}

// The playlist window's flags are persisted beside the library panel's and the
// main window's position, each with its own line and default, and share the
// main position line's pair syntax.
#[test]
fn playlist_window_state_round_trips_and_ignores_malformed_values() {
    let mut settings = Settings::default();
    assert!(!settings.playlist_window_visible());
    assert!(!settings.playlist_window_shaded());
    assert!(!settings.to_text().contains("playlist_window_position"));
    assert!(settings.to_text().contains("playlist_window_visible=false"));
    assert!(settings.to_text().contains("playlist_window_shaded=false"));

    settings.set_playlist_window_visible(true);
    settings.set_playlist_window_shaded(true);
    settings.set_playlist_window_position(Some((300.0, -40.5)));
    let written = settings.to_text();
    assert!(written.contains("playlist_window_visible=true"));
    assert!(written.contains("playlist_window_shaded=true"));
    assert!(written.contains("playlist_window_position=300,-40.5"));
    let back = Settings::from_text(&written);
    assert!(back.playlist_window_visible());
    assert!(back.playlist_window_shaded());
    assert_eq!(back.playlist_window_position(), Some((300.0, -40.5)));

    let unknown = Settings::from_text(
        "playlist_window_visible=maybe\nplaylist_window_shaded=maybe\n\
         playlist_window_position=abc\n",
    );
    assert!(!unknown.playlist_window_visible());
    assert!(!unknown.playlist_window_shaded());
    assert_eq!(unknown.playlist_window_position(), None);

    for bad in ["abc", "10", "NaN,5", "inf,5", "5,-inf", "1,2,3"] {
        assert_eq!(
            Settings::from_text(&format!("playlist_window_position={bad}\n"))
                .playlist_window_position(),
            None,
            "{bad:?} must leave the playlist position unset"
        );
    }
}

// The playlist window's saved size is conditional like the window positions:
// an untouched window writes no line, and a zero, negative, or missing half is
// reported and ignored.
#[test]
fn playlist_window_size_round_trips_and_ignores_malformed_values() {
    let mut settings = Settings::default();
    assert_eq!(settings.playlist_window_size(), None);
    assert!(!settings.to_text().contains("playlist_window_size"));

    settings.set_playlist_window_size(Some((700.0, 420.0)));
    let written = settings.to_text();
    assert!(written.contains("playlist_window_size=700,420"));
    assert_eq!(
        Settings::from_text(&written).playlist_window_size(),
        Some((700.0, 420.0))
    );

    let (malformed, reports) = Settings::from_text_with_reports("playlist_window_size=0,420\n");
    assert_eq!(malformed.playlist_window_size(), None);
    assert_eq!(reports.len(), 1);
    assert!(reports[0].contains("line 1"), "{:?}", reports[0]);
    assert!(
        reports[0].contains("'playlist_window_size' value '0,420' cannot be used"),
        "{:?}",
        reports[0]
    );

    for bad in [
        "abc",
        "700",
        "0,420",
        "700,0",
        "-700,420",
        "700,-420",
        "NaN,420",
        "700,inf",
        "1,2,3",
        // A size beyond what any window system can carry is a damaged file,
        // not a window to open: 65,535 is the widest 16-bit X11 dimension.
        "65536,420",
        "700,65536",
        "1e38,1e38",
    ] {
        assert_eq!(
            Settings::from_text(&format!("playlist_window_size={bad}\n")).playlist_window_size(),
            None,
            "{bad:?} must leave the playlist size unset"
        );
    }

    assert_eq!(
        Settings::from_text("playlist_window_size=65535,65535\n").playlist_window_size(),
        Some((65535.0, 65535.0)),
        "the largest window dimension a target window system can carry is accepted"
    );
}

// The visualization window's saved size is conditional like the playlist
// size: an untouched window writes no line, and a zero, negative, or missing
// half is reported and ignored.
#[test]
fn visualization_window_size_round_trips_and_ignores_malformed_values() {
    let mut settings = Settings::default();
    assert_eq!(settings.visualization_window_size(), None);
    assert!(!settings.to_text().contains("visualization_window_size"));

    settings.set_visualization_window_size(Some((700.0, 420.0)));
    let written = settings.to_text();
    assert!(written.contains("visualization_window_size=700,420"));
    assert_eq!(
        Settings::from_text(&written).visualization_window_size(),
        Some((700.0, 420.0))
    );

    let (malformed, reports) =
        Settings::from_text_with_reports("visualization_window_size=0,420\n");
    assert_eq!(malformed.visualization_window_size(), None);
    assert_eq!(reports.len(), 1);
    assert!(reports[0].contains("line 1"), "{:?}", reports[0]);
    assert!(
        reports[0].contains("'visualization_window_size' value '0,420' cannot be used"),
        "{:?}",
        reports[0]
    );

    for bad in [
        "abc", "700", "0,420", "700,0", "-700,420", "700,-420", "NaN,420", "700,inf", "1,2,3",
    ] {
        assert_eq!(
            Settings::from_text(&format!("visualization_window_size={bad}\n"))
                .visualization_window_size(),
            None,
            "{bad:?} must leave the visualization size unset"
        );
    }
}

// A save merges this process's changed fields over the file's newer values,
// so the visualization window's size must be on that field list both when
// this process resized it and when another player did.
#[test]
fn merged_with_keeps_the_visualization_window_size_this_process_changed() {
    let base = Settings::default();
    let mut ours = base.clone();
    ours.set_visualization_window_size(Some((700.0, 420.0)));
    let mut theirs = base.clone();
    theirs.volume = 0.9;

    let merged = ours.merged_with(&base, &theirs);

    assert_eq!(merged.visualization_window_size(), Some((700.0, 420.0)));
    assert_eq!(merged.volume, 0.9);
}

#[test]
fn merged_with_takes_the_visualization_window_size_this_process_left_alone() {
    let base = Settings::from_text("visualization_window_size=480,270\n");
    let mut theirs = base.clone();
    theirs.set_visualization_window_size(Some((700.0, 420.0)));

    let merged = base.merged_with(&base, &theirs);

    assert_eq!(merged.visualization_window_size(), Some((700.0, 420.0)));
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

// The resume rows round-trip like the id rows around them, and their two
// unusable forms — a non-number of seconds and an id-less key — report
// instead of resetting silently.
#[test]
fn resume_position_lines_round_trip_and_skip_the_malformed_values() {
    let none = Settings::default();
    assert_eq!(none.resume_positions.len(), 0);
    assert!(
        !none.to_text().contains("resume-"),
        "an empty map writes no resume line"
    );
    assert_eq!(
        Settings::from_text("volume=0.5\n").resume_positions,
        BTreeMap::new(),
        "a missing resume line must fall back to no position"
    );

    let mut saved = none.clone();
    saved.resume_positions.insert("song-1".to_string(), 12);
    saved.resume_positions.insert("album-9".to_string(), 305);
    let text = saved.to_text();
    assert!(text.contains("resume-song-1=12"), "{text}");
    assert!(text.contains("resume-album-9=305"), "{text}");
    assert_eq!(
        Settings::from_text(&text),
        saved,
        "both rows must survive the round trip"
    );

    // A non-number of seconds is unusable and is reported; the line loads
    // nothing and the other lines still load.
    let (loaded, reports) = Settings::from_text_with_reports("resume-song-1=abc\nvolume=0.25\n");
    assert_eq!(loaded.resume_positions, BTreeMap::new());
    assert_eq!(loaded.volume, 0.25);
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(reports[0].contains("line 1"), "{:?}", reports[0]);
    assert!(
        reports[0].contains("'resume-song-1' value 'abc' cannot be used"),
        "{:?}",
        reports[0]
    );

    // An empty seconds value and an id-less key are unusable too.
    let (loaded, reports) = Settings::from_text_with_reports("resume-song-1=\nresume-=5\n");
    assert_eq!(loaded.resume_positions, BTreeMap::new());
    assert_eq!(reports.len(), 2, "{reports:?}");
}

// The note rows round-trip like the resume rows beside them, and their two
// unusable forms — an empty note and an id-less key — report instead of
// resetting silently.
#[test]
fn note_lines_round_trip_and_skip_the_malformed_values() {
    let none = Settings::default();
    assert_eq!(none.notes.len(), 0);
    assert!(
        !none.to_text().contains("note-"),
        "an empty map writes no note line"
    );
    assert_eq!(
        Settings::from_text("volume=0.5\n").notes,
        BTreeMap::new().into(),
        "a missing note line must fall back to no note"
    );

    let mut saved = none.clone();
    let mut notes = BTreeMap::new();
    notes.insert("song-1".to_string(), "Great take".to_string());
    notes.insert("album-9".to_string(), "Buy this one".to_string());
    saved.set_notes(notes);
    let text = saved.to_text();
    assert!(text.contains("note-song-1=Great take"), "{text}");
    assert!(text.contains("note-album-9=Buy this one"), "{text}");
    assert_eq!(
        Settings::from_text(&text),
        saved,
        "both rows must survive the round trip"
    );

    // An empty note is unusable (the file cannot tell it from a deleted
    // note) and an id-less key is unusable too; both are reported, and the
    // other lines still load.
    let (loaded, reports) =
        Settings::from_text_with_reports("note-song-1=\nnote-=5\nvolume=0.25\n");
    assert_eq!(loaded.notes, BTreeMap::new().into());
    assert_eq!(loaded.volume, 0.25);
    assert_eq!(reports.len(), 2, "{reports:?}");
    assert!(
        reports.iter().any(|report| report.contains("line 1")),
        "the empty note's line number must be reported: {reports:?}"
    );
}

// The note rows behave like the resume rows below: a repeated id is the
// file's later row, so a hand-appended correction wins over the row above it.
#[test]
fn a_later_note_line_replaces_an_earlier_one_for_the_same_id() {
    let (loaded, reports) =
        Settings::from_text_with_reports("note-song-1=First\nnote-song-1=Second\n");
    assert!(reports.is_empty(), "{reports:?}");
    assert_eq!(
        loaded.notes.get("song-1"),
        Some(&"Second".to_string()),
        "the later row must win"
    );
}

// Repeated rows for one id are the file's later row, like the preset rows:
// a hand-appended correction wins over the row above it.
#[test]
fn a_later_resume_line_replaces_an_earlier_one_for_the_same_id() {
    let (loaded, reports) =
        Settings::from_text_with_reports("resume-song-1=12\nresume-song-1=47\n");
    assert!(reports.is_empty(), "{reports:?}");
    assert_eq!(
        loaded.resume_positions.get("song-1"),
        Some(&47),
        "the later row must win"
    );
}

// A steady save rewrites the snapshot every second for a new resume position,
// so the blocks that grow with the library — saved lists and notes — are
// rendered once per shared value instead of once per save. Replacing either
// shared value renders that block again, and the unchanged block is reused.
#[test]
fn repeated_renders_reuse_the_saved_list_and_note_segments() {
    let mut settings = Settings::default();
    settings.set_saved_playlists(vec![SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-1".to_string(), "song-2".to_string()],
    }]);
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

    settings.set_saved_playlists(vec![SavedPlaylist {
        name: "Mix".to_string(),
        song_ids: vec!["song-3".to_string()],
    }]);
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
    lists.set_saved_playlists(vec![SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-0".to_string(), "song-1".to_string()],
    }]);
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
    lists.set_saved_playlists(vec![SavedPlaylist {
        name: "Morning Drive".to_string(),
        song_ids: vec!["song-0".to_string()],
    }]);
    assert!(base.scalars_match(&lists));
    assert_ne!(base, lists);
}

// A line the parse cannot use is reported, not silently dropped: a hand-edited
// or damaged file must say which lines were ignored and why, line by line,
// while the usable lines around them still load.
#[test]
fn from_text_reports_each_unusable_line_and_still_loads_the_others() {
    let text = "volume=0.25\n\
                a hand-edited note\n\
                volune=0.5\n\
                volume=abc\n\
                \n\
                eq_band_99=0.5\n\
                library_view=nothing\n\
                eq_preset=nope\n\
                volume=0.5\n";
    let (loaded, reports) = Settings::from_text_with_reports(text);
    // A later valid line still loads, and the malformed one never applied.
    assert_eq!(loaded.volume, 0.5, "line 8's valid value must load");
    assert!(loaded.window_position.is_none());
    assert_eq!(loaded.library_view, Settings::default().library_view);

    assert_eq!(reports.len(), 6, "{reports:?}");
    // The blank line 5 is not a defect and reports nothing, and each report
    // names its line number and what the line's problem was.
    assert!(reports[0].contains("line 2"), "{:?}", reports[0]);
    assert!(
        reports[0].contains("not a key=value line"),
        "{:?}",
        reports[0]
    );
    assert!(
        reports[0].contains("a hand-edited note"),
        "{:?}",
        reports[0]
    );
    assert!(reports[1].contains("line 3"), "{:?}", reports[1]);
    assert!(
        reports[1].contains("unknown key 'volune'"),
        "{:?}",
        reports[1]
    );
    assert!(reports[2].contains("line 4"), "{:?}", reports[2]);
    assert!(
        reports[2].contains("'volume' value 'abc' cannot be used"),
        "{:?}",
        reports[2]
    );
    // Line 4's volume follows a valid `volume=0.25`, so the skipped line
    // leaves that earlier value in place; the report must not claim a reset.
    assert!(
        reports[2].contains("keeps the value it already had"),
        "{:?}",
        reports[2]
    );
    assert!(
        !reports[2].contains("keeps its default"),
        "{:?}",
        reports[2]
    );
    assert!(reports[3].contains("line 6"), "{:?}", reports[3]);
    assert!(reports[4].contains("line 7"), "{:?}", reports[4]);
    assert!(reports[5].contains("line 8"), "{:?}", reports[5]);
    assert!(
        reports[5].contains("'eq_preset' value 'nope' cannot be used"),
        "{:?}",
        reports[5]
    );
}

// A malformed duplicate of a key an earlier line already set is skipped, not
// reset: the earlier value stands and the report says so, instead of claiming
// the setting fell back to its default while the earlier line still wins.
#[test]
fn a_malformed_duplicate_keeps_the_earlier_value_and_reports_the_skip() {
    let (loaded, reports) = Settings::from_text_with_reports("repeat=true\nrepeat=yes\n");
    assert!(loaded.repeat, "the earlier valid value must stand");
    assert!(
        loaded.to_text().contains("repeat=true"),
        "the next save must still write the earlier value: {}",
        loaded.to_text()
    );
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(reports[0].contains("line 2"), "{:?}", reports[0]);
    assert!(
        reports[0].contains("'repeat' value 'yes' cannot be used"),
        "{:?}",
        reports[0]
    );
    assert!(
        reports[0].contains("keeps the value it already had"),
        "{:?}",
        reports[0]
    );
    assert!(
        !reports[0].contains("keeps its default"),
        "{:?}",
        reports[0]
    );
}

// A file gone truly bad could flood stderr with thousands of reports at
// startup, so only the first MAX_LINE_REPORTS print and one closing line sums
// the rest, keeping the count instead of losing it to the cap.
#[test]
fn from_text_caps_the_line_reports_and_sums_the_rest() {
    let text: String = (1..=24)
        .map(|number| format!("unknown_{number}=x\n"))
        .collect();
    let (loaded, reports) = Settings::from_text_with_reports(&text);
    assert_eq!(reports.len(), 21, "{reports:?}");
    assert!(
        reports.last().unwrap().contains("and 4 further"),
        "{:?}",
        reports
    );
    assert!(
        reports.last().unwrap().contains("not reported"),
        "{:?}",
        reports
    );
    assert_eq!(loaded, Settings::default());
}

// The cap boundary: MAX_LINE_REPORTS individual reports (20) print with no
// closing summary, while the 21st unusable line is the first hidden one and
// the summary names exactly it. A cap off by one would either print a bogus
// "and 0 further" line at the cap or hide the 21st line without counting it.
#[test]
fn from_text_reports_exactly_the_cap_whole_and_summarizes_the_first_hidden_line() {
    let at_cap: String = (1..=20)
        .map(|number| format!("unknown_{number}=x\n"))
        .collect();
    let (_, reports) = Settings::from_text_with_reports(&at_cap);
    assert_eq!(reports.len(), 20, "{reports:?}");
    assert!(reports[0].contains("line 1"), "{:?}", reports[0]);
    assert!(reports[19].contains("line 20"), "{:?}", reports[19]);
    assert!(
        !reports.iter().any(|report| report.contains("not reported")),
        "a file exactly at the cap hides nothing: {reports:?}"
    );

    let past_cap: String = (1..=21)
        .map(|number| format!("unknown_{number}=x\n"))
        .collect();
    let (_, reports) = Settings::from_text_with_reports(&past_cap);
    assert_eq!(reports.len(), 21, "{reports:?}");
    assert!(reports[19].contains("line 20"), "{:?}", reports[19]);
    assert!(
        reports.last().unwrap().contains("and 1 further"),
        "{:?}",
        reports
    );
    assert!(
        reports.last().unwrap().contains("not reported"),
        "{:?}",
        reports
    );
}

// A report echoes the offending line so a hand-edited stray line can be
// located, but only up to the report's echo limit: a line no longer than
// that is echoed whole, with no truncation marker.
#[test]
fn from_text_echoes_a_line_of_exactly_the_report_limit_whole() {
    let line = "y".repeat(80);
    let (loaded, reports) = Settings::from_text_with_reports(&line);
    assert_eq!(loaded, Settings::default());
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(
        reports[0].contains(&format!("({line})")),
        "{:?}",
        reports[0]
    );
    assert!(!reports[0].contains('…'), "{:?}", reports[0]);
}

// One character past the echo limit is cut to the limit and marked, so a
// bloated line cannot fill the report with its tail. The cut counts
// characters, not bytes, so a multi-byte line stays whole.
#[test]
fn from_text_truncates_a_line_past_the_report_limit_and_marks_it() {
    let line = "é".repeat(81);
    let (loaded, reports) = Settings::from_text_with_reports(&line);
    assert_eq!(loaded, Settings::default());
    assert_eq!(reports.len(), 1, "{reports:?}");
    let echo = format!("({}…)", "é".repeat(80));
    assert!(reports[0].contains(&echo), "{:?}", reports[0]);
    assert!(!reports[0].contains(&line), "{:?}", reports[0]);
    assert!(
        reports[0].contains("not a key=value line"),
        "{:?}",
        reports[0]
    );
}

// A settings line is untrusted text: another account can replace the file
// while a legacy settings directory is group-writable, and the reports print
// to the user's terminal at launch. An escape sequence in a line or in an
// unknown eq_band_ key must therefore be escaped instead of reaching the
// terminal raw. Both report shapes are covered: the non-key line's echo and
// the key named by the unusable-value report.
#[test]
fn from_text_escapes_terminal_control_characters_in_reports() {
    let text = "\u{1b}]52;c;captured\u{7}\neq_band_\u{1b}[31m=1\n";
    let (loaded, reports) = Settings::from_text_with_reports(text);
    assert_eq!(loaded, Settings::default());
    assert_eq!(reports.len(), 2, "{reports:?}");
    assert!(
        !reports.iter().any(|report| report.contains('\u{1b}')),
        "a report must not carry a raw escape: {reports:?}"
    );
    assert!(
        reports.iter().all(|report| report.contains("\\u{1b}")),
        "each report must name the escaped escape: {reports:?}"
    );
}

// The unusable-value report names the offending value as well as the key, so
// a hand-editor can see what was ignored; the value is escaped and cut to the
// report's echo limit like every other settings-file text, because it can
// carry a terminal escape or a bloated paste.
#[test]
fn from_text_echoes_and_bounds_the_unusable_value() {
    let (loaded, reports) = Settings::from_text_with_reports("volume=\u{1b}[31mloud\n");
    assert_eq!(loaded.volume, Settings::default().volume);
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(
        reports[0].contains("'volume' value '\\u{1b}[31mloud' cannot be used"),
        "{:?}",
        reports[0]
    );
    assert!(!reports[0].contains('\u{1b}'), "{:?}", reports[0]);

    let long = "z".repeat(200);
    let (loaded, reports) = Settings::from_text_with_reports(&format!("user_playlist={long}\n"));
    assert!(loaded.saved_playlists.is_empty());
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(!reports[0].contains(&long), "{:?}", reports[0]);
    assert!(reports[0].contains('…'), "{:?}", reports[0]);
}

// The player's own file parses without a report: a report on it would be
// noise on every launch, so every line to_text writes must be accepted.
#[test]
fn from_text_reports_nothing_for_the_text_the_player_wrote() {
    let settings = Settings::from_state(&state_with_every_field_set());
    let (loaded, reports) = Settings::from_text_with_reports(&settings.to_text());
    assert_eq!(loaded, settings);
    assert!(reports.is_empty(), "{reports:?}");
}

// An all-empty `recently_played=` value is a valid empty list, not a defect,
// so it stays silent like the other deliberately-empty values.
#[test]
fn from_text_keeps_an_all_empty_recently_played_value_silent() {
    let (loaded, reports) = Settings::from_text_with_reports("recently_played=,,\n");
    assert!(loaded.recently_played.is_empty());
    assert!(reports.is_empty(), "{reports:?}");
}

// A settings file can carry a huge unrecognized key or a huge malformed
// keysym value; the report echoes neither whole. Both are cut to the report's
// echo limit like a stray line is, so one damaged file cannot flood stderr
// with one line's worth of key text.
#[test]
fn from_text_bounds_the_key_and_value_a_report_echoes() {
    let key = format!("{}_unknown", "k".repeat(200));
    let value = format!("y{}", "z".repeat(200));
    let text = format!("{key}=1\nkey-play={value}\n");
    let (loaded, reports) = Settings::from_text_with_reports(&text);
    assert_eq!(loaded, Settings::default());
    assert_eq!(reports.len(), 2, "{reports:?}");
    assert!(!reports[0].contains(&key), "{:?}", reports[0]);
    assert!(reports[0].contains('…'), "{:?}", reports[0]);
    assert!(!reports[1].contains(&value), "{:?}", reports[1]);
    assert!(reports[1].contains('…'), "{:?}", reports[1]);
}

// `from_text` is the one-report form of `from_text_with_reports`: the two
// must agree on the snapshot they build, whatever the reports are.
#[test]
fn from_text_matches_the_reports_form() {
    let text = "volume=abc\neq_preset=nope\nwindow_position=1,2\n";
    assert_eq!(
        Settings::from_text(text),
        Settings::from_text_with_reports(text).0
    );
}
