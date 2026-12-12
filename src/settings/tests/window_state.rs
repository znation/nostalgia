use super::super::Settings;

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
