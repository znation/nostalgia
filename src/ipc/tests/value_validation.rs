//! Tests for the parser's value validation: the bounded volume and balance,
//! the one-based equalizer band and gain ranges, seek and fade-out, the
//! eq-bands gain, the three visualizer words, and unknown or malformed lines.

use super::*;

#[test]
fn an_out_of_range_or_malformed_volume_is_refused() {
    for line in [
        "volume",
        "volume 101",
        "volume 255",
        "volume -1",
        "volume loud",
        "volume 12.5",
        "volume 50 60",
    ] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
}

#[test]
fn a_malformed_balance_is_refused() {
    for line in [
        "balance",
        "balance 101",
        "balance 255",
        "balance -1",
        "balance centered",
        "balance 12.5",
        "balance 50 60",
    ] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
}

#[test]
fn an_out_of_range_volume_or_balance_names_the_range_but_a_fraction_is_not_whole() {
    for (line, reason) in [
        (
            "volume 101",
            "volume level \"101\" is out of range; it must be a whole number from 0 to 100",
        ),
        (
            "volume 255",
            "volume level \"255\" is out of range; it must be a whole number from 0 to 100",
        ),
        (
            "volume 256",
            "volume level \"256\" is out of range; it must be a whole number from 0 to 100",
        ),
        (
            "volume -1",
            "volume level \"-1\" is out of range; it must be a whole number from 0 to 100",
        ),
        (
            "volume 12.5",
            "volume level \"12.5\" is not a whole number from 0 to 100",
        ),
        (
            "balance 101",
            "balance level \"101\" is out of range; it must be a whole number from 0 to 100",
        ),
        (
            "balance 256",
            "balance level \"256\" is out of range; it must be a whole number from 0 to 100",
        ),
        (
            "balance -1",
            "balance level \"-1\" is out of range; it must be a whole number from 0 to 100",
        ),
        (
            "balance 12.5",
            "balance level \"12.5\" is not a whole number from 0 to 100",
        ),
        (
            "volume 9223372036854775808",
            "volume level \"9223372036854775808\" is out of range; it must be a whole number from 0 to 100",
        ),
        (
            "volume -9223372036854775809",
            "volume level \"-9223372036854775809\" is out of range; it must be a whole number from 0 to 100",
        ),
        (
            "balance 9223372036854775808",
            "balance level \"9223372036854775808\" is out of range; it must be a whole number from 0 to 100",
        ),
    ] {
        assert_eq!(parse_line(line), Err(reason.to_string()), "{line:?}");
    }
}

// `eq-band`'s wire spelling is one-based while the command stores the
// zero-based slider index, so index 3 (the `600HZ` slider) renders as band 4.
#[test]
fn an_eq_band_line_is_one_based() {
    assert_eq!(Command::EqBand(3, -4).line(), "eq-band 4 -4");
    assert_eq!(Command::EqBand(0, -12).line(), "eq-band 1 -12");
    assert_eq!(Command::EqBand(9, 12).line(), "eq-band 10 12");
}

#[test]
fn an_eq_gain_or_band_out_of_range_or_malformed_is_refused() {
    assert_eq!(
        parse_line("eq-preamp"),
        Err("eq-preamp needs a gain in whole decibels from -12 to 12".to_string())
    );
    assert_eq!(
        parse_line("eq-preamp 13"),
        Err(
            "eq-preamp gain \"13\" is out of range; it must be a whole number from -12 to 12"
                .to_string()
        )
    );
    assert_eq!(
        parse_line("eq-preamp -13"),
        Err(
            "eq-preamp gain \"-13\" is out of range; it must be a whole number from -12 to 12"
                .to_string()
        )
    );
    assert_eq!(
        parse_line("eq-preamp 200"),
        Err(
            "eq-preamp gain \"200\" is out of range; it must be a whole number from -12 to 12"
                .to_string()
        )
    );
    assert_eq!(
        parse_line("eq-preamp loud"),
        Err("eq-preamp gain \"loud\" is not a whole number from -12 to 12".to_string())
    );
    for value in [
        "9223372036854775808",
        "+9223372036854775808",
        "-9223372036854775809",
    ] {
        assert_eq!(
            parse_line(&format!("eq-preamp {value}")),
            Err(format!(
                "eq-preamp gain \"{value}\" is out of range; it must be a whole number from -12 to 12"
            )),
            "{value}"
        );
    }
    assert_eq!(
        parse_line("eq-preamp 3 extra"),
        Err("unexpected argument \"extra\" after \"eq-preamp\"".to_string())
    );

    assert_eq!(
        parse_line("eq-band"),
        Err("eq-band needs a band number from 1 to 10 and a gain from -12 to 12".to_string())
    );
    assert_eq!(
        parse_line("eq-band 4"),
        Err("eq-band needs a band number from 1 to 10 and a gain from -12 to 12".to_string())
    );
    assert_eq!(
        parse_line("eq-band 0 3"),
        Err(
            "eq-band band \"0\" is out of range; it must be a whole number from 1 to 10"
                .to_string()
        )
    );
    assert_eq!(
        parse_line("eq-band 11 3"),
        Err(
            "eq-band band \"11\" is out of range; it must be a whole number from 1 to 10"
                .to_string()
        )
    );
    assert_eq!(
        parse_line("eq-band 4 13"),
        Err(
            "eq-band gain \"13\" is out of range; it must be a whole number from -12 to 12"
                .to_string()
        )
    );
    assert_eq!(
        parse_line("eq-band 4 -13"),
        Err(
            "eq-band gain \"-13\" is out of range; it must be a whole number from -12 to 12"
                .to_string()
        )
    );
    assert_eq!(
        parse_line("eq-band 4 loud"),
        Err("eq-band gain \"loud\" is not a whole number from -12 to 12".to_string())
    );
    assert_eq!(
        parse_line("eq-band 9223372036854775808 3"),
        Err("eq-band band \"9223372036854775808\" is out of range; it must be a whole number from 1 to 10".to_string())
    );
    assert_eq!(
        parse_line("eq-band 4 9223372036854775808"),
        Err("eq-band gain \"9223372036854775808\" is out of range; it must be a whole number from -12 to 12".to_string())
    );
    assert_eq!(
        parse_line("eq-band 4 3 extra"),
        Err("unexpected argument \"extra\" after \"eq-band\"".to_string())
    );
}

#[test]
fn a_malformed_seek_is_refused() {
    for line in ["seek", "seek -1", "seek 1.5", "seek 42 43", "seek soon"] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
}

#[test]
fn an_unrepresentable_seek_is_refused_as_out_of_range() {
    for value in [
        "18446744073709551616",
        "99999999999999999999999999",
        "+18446744073709551616",
    ] {
        assert_eq!(
            parse_line(&format!("seek {value}")),
            Err(format!(
                "seek position \"{value}\" is out of range; it must be a non-negative whole number of seconds up to 18446744073709551615"
            )),
            "{value}"
        );
    }
}

#[test]
fn a_malformed_fade_out_is_refused() {
    for line in [
        "fade-out",
        "fade-out 0",
        "fade-out 11",
        "fade-out 1.5",
        "fade-out soon",
        "fade-out 3 4",
    ] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
}

#[test]
fn an_out_of_range_fade_out_names_the_range_but_a_fraction_is_not_whole() {
    for (line, reason) in [
        (
            "fade-out 0",
            "fade-out length \"0\" is out of range; it must be a whole number from 1 to 10 seconds",
        ),
        (
            "fade-out 11",
            "fade-out length \"11\" is out of range; it must be a whole number from 1 to 10 seconds",
        ),
        (
            "fade-out 200",
            "fade-out length \"200\" is out of range; it must be a whole number from 1 to 10 seconds",
        ),
        (
            "fade-out -2",
            "fade-out length \"-2\" is out of range; it must be a whole number from 1 to 10 seconds",
        ),
        (
            "fade-out 1.5",
            "fade-out length \"1.5\" is not a whole number from 1 to 10 seconds",
        ),
        (
            "fade-out soon",
            "fade-out length \"soon\" is not a whole number from 1 to 10 seconds",
        ),
        (
            "fade-out 9223372036854775808",
            "fade-out length \"9223372036854775808\" is out of range; it must be a whole number from 1 to 10 seconds",
        ),
        (
            "fade-out -9223372036854775809",
            "fade-out length \"-9223372036854775809\" is out of range; it must be a whole number from 1 to 10 seconds",
        ),
    ] {
        assert_eq!(parse_line(line), Err(reason.to_string()), "{line:?}");
    }
}

#[test]
fn an_out_of_range_select_row_names_the_range_but_a_fraction_is_not_whole() {
    for (line, reason) in [
        (
            "select-row 0",
            "select-row row \"0\" is out of range; it must be a whole number from 1 up",
        ),
        (
            "select-row -1",
            "select-row row \"-1\" is out of range; it must be a whole number from 1 up",
        ),
        (
            "select-row 1.5",
            "select-row row \"1.5\" is not a whole number from 1 up",
        ),
        (
            "select-row x",
            "select-row row \"x\" is not a whole number from 1 up",
        ),
        (
            "select-row 9223372036854775808",
            "select-row row \"9223372036854775808\" is out of range; it must be a whole number from 1 up",
        ),
        (
            "select-row -9223372036854775809",
            "select-row row \"-9223372036854775809\" is out of range; it must be a whole number from 1 up",
        ),
    ] {
        assert_eq!(parse_line(line), Err(reason.to_string()), "{line:?}");
    }
}

#[test]
fn an_eq_bands_gain_outside_or_not_a_whole_number_is_refused() {
    for line in ["eq-bands", "eq-bands 13", "eq-bands -13", "eq-bands 1.5"] {
        let reason = parse_line(line).expect_err(line);
        assert!(
            reason.contains("-12") && reason.contains("12"),
            "{line:?}: {reason}"
        );
    }
    assert_eq!(
        parse_line("eq-bands 9223372036854775808"),
        Err("eq-bands gain \"9223372036854775808\" is out of range; it must be a whole number of decibels from -12 to 12".to_string())
    );
    assert!(parse_line("eq-bands 3 4").is_err());
}

#[test]
fn a_visualizer_mode_is_one_of_the_three_saved_words() {
    for (word, mode) in [
        ("spectrum", VisualizerMode::Spectrum),
        ("scope", VisualizerMode::Scope),
        ("off", VisualizerMode::Off),
    ] {
        assert_eq!(
            parse_line(&format!("visualizer {word}")),
            Ok(Command::Visualizer(mode)),
            "{word}"
        );
    }
    for line in [
        "visualizer",
        "visualizer loud",
        "visualizer Scope",
        "visualizer scope extra",
    ] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
}

#[test]
fn an_unknown_or_malformed_line_is_refused() {
    for line in [
        "",
        "  ",
        "PLAY",
        "play now",
        "nextt",
        "shade on",
        "quit now",
        "stop-after-current on",
        "fade-stop on",
        "manual-advance now",
        "equalizer on",
        "eq-processing on",
        "eq-auto on",
        "library on",
        "options now",
        "sort-menu now",
        "file-info now",
        "preferences now",
        "jump-time now",
        "jump-file now",
        "about now",
        "bookmarks now",
        "clear-bookmarks now",
        "time-display remaining",
        "autoscroll on",
        "seek-back now",
        "seek-forward 5",
        "first-track now",
        "last-track now",
        "back-10 now",
        "forward-10 3",
        "back now",
        "clear-search now",
        "reload-library now",
        "save-list now",
        "save-preset now",
        "remove-selected now",
        "play-album now",
        "play-artist now",
        "play-group now",
        "play-next now",
        "remove-all now",
        "remove-duplicates now",
        "crop now",
        "reverse-browse now",
        "randomize-browse now",
        "move-row-up now",
        "move-row-down now",
        "move-row-to-top now",
        "move-row-to-bottom now",
        "move-list-up now",
        "move-list-down now",
        "move-list-to-top now",
        "move-list-to-bottom now",
        "delete-list now",
        "move-selection-up now",
        "move-selection-down now",
        "select-row",
        "select-row 0",
        "select-row -1",
        "select-row 1.5",
        "select-row x",
        "select-row 2 extra",
        "open-selected now",
        "open-browse-context now",
        "scroll-top now",
        "scroll-bottom now",
        "scroll-page-up now",
        "scroll-page-down now",
        "volume-up now",
        "volume-down now",
        "balance-left now",
        "balance-right now",
        "view",
        "view songs",
        "view Genres",
        "view genres extra",
        "searchx",
        "catalog-searchx",
    ] {
        assert!(parse_line(line).is_err(), "{line:?}");
    }
}
