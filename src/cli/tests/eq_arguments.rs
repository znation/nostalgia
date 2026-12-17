//! The equalizer preamp, band, and all-bands flags' accepted values, refusals,
//! extra-argument rejection, and refusal text, plus the `--eq-preset` name
//! rule the client's pre-send refusal decides on.

use super::*;
use crate::equalizer::{BAND_COUNT, CustomPreset, preset_name_is_accepted};

#[test]
fn eq_preamp_takes_a_whole_number_of_decibels_from_minus_twelve_to_twelve() {
    assert_eq!(
        run(&["--eq-preamp", "-12"]),
        CliAction::Remote(Command::EqPreamp(-12))
    );
    assert_eq!(
        run(&["--eq-preamp", "0"]),
        CliAction::Remote(Command::EqPreamp(0))
    );
    assert_eq!(
        run(&["--eq-preamp", "12"]),
        CliAction::Remote(Command::EqPreamp(12))
    );
    for value in ["13", "-13", "loud", "3.5"] {
        assert_eq!(
            run(&["--eq-preamp", value]),
            CliAction::EqPreampArgument(Some(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(run(&["--eq-preamp"]), CliAction::EqPreampArgument(None));
    assert_eq!(
        run(&["--eq-preamp", "3", "extra"]),
        CliAction::ExtraArgument {
            flag: "--eq-preamp".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn eq_band_takes_a_one_based_band_and_a_whole_number_of_decibels() {
    assert_eq!(
        run(&["--eq-band", "1", "-12"]),
        CliAction::Remote(Command::EqBand(0, -12))
    );
    assert_eq!(
        run(&["--eq-band", "4", "3"]),
        CliAction::Remote(Command::EqBand(3, 3))
    );
    assert_eq!(
        run(&["--eq-band", "10", "12"]),
        CliAction::Remote(Command::EqBand(9, 12))
    );
    for band in ["0", "11", "loud"] {
        assert_eq!(
            run(&["--eq-band", band, "3"]),
            CliAction::EqBandArgument(EqBandProblem::Band(Some(band.to_string()))),
            "{band}"
        );
    }
    for gain in ["13", "-13", "loud", "3.5"] {
        assert_eq!(
            run(&["--eq-band", "4", gain]),
            CliAction::EqBandArgument(EqBandProblem::Gain(Some(gain.to_string()))),
            "{gain}"
        );
    }
    assert_eq!(
        run(&["--eq-band"]),
        CliAction::EqBandArgument(EqBandProblem::Band(None))
    );
    assert_eq!(
        run(&["--eq-band", "4"]),
        CliAction::EqBandArgument(EqBandProblem::Gain(None))
    );
    assert_eq!(
        run(&["--eq-band", "4", "3", "extra"]),
        CliAction::ExtraArgument {
            flag: "--eq-band".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn eq_bands_flag_takes_one_whole_db_value() {
    for gain in [-12, 0, 3, 12] {
        assert_eq!(
            run(&["--eq-bands", &gain.to_string()]),
            CliAction::Remote(Command::EqBands(gain)),
            "{gain}"
        );
    }
    for value in ["13", "-13", "1.5", "loud"] {
        assert_eq!(
            run(&["--eq-bands", value]),
            CliAction::EqBandsArgument(Some(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(run(&["--eq-bands"]), CliAction::EqBandsArgument(None));
    assert_eq!(
        run(&["--eq-bands", "3", "extra"]),
        CliAction::ExtraArgument {
            flag: "--eq-bands".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn eq_bands_argument_text_names_the_rule_and_the_typed_value() {
    let missing = eq_bands_argument_text(&None);
    assert!(missing.contains("--eq-bands"));
    assert!(
        missing.contains("-12") && missing.contains("12"),
        "{missing}"
    );
    assert_eq!(missing.lines().count(), 2, "{missing}");
    let refused = eq_bands_argument_text(&Some("13".to_string()));
    assert!(refused.contains("--eq-bands"));
    assert!(refused.contains("\"13\""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn eq_argument_texts_name_the_flag_and_the_range_in_two_lines() {
    let missing = eq_preamp_argument_text(&None);
    assert!(missing.contains("--eq-preamp"), "{missing}");
    assert!(missing.contains("-12 to 12"), "{missing}");
    assert_eq!(missing.lines().count(), 2);
    let refused = eq_preamp_argument_text(&Some("loud".to_string()));
    assert!(refused.contains("--eq-preamp"), "{refused}");
    assert!(refused.contains("-12 to 12"), "{refused}");
    assert!(refused.contains("\"loud\""), "{refused}");
    assert_eq!(refused.lines().count(), 2);

    let missing = eq_band_argument_text(&EqBandProblem::Band(None));
    assert!(missing.contains("--eq-band"), "{missing}");
    assert!(missing.contains("band number from 1 to 10"), "{missing}");
    assert!(missing.contains("-12 to 12"), "{missing}");
    assert_eq!(missing.lines().count(), 2);
    let refused = eq_band_argument_text(&EqBandProblem::Band(Some("loud".to_string())));
    assert!(refused.contains("--eq-band"), "{refused}");
    assert!(refused.contains("band number from 1 to 10"), "{refused}");
    assert!(refused.contains("\"loud\""), "{refused}");
    assert_eq!(refused.lines().count(), 2);

    let missing = eq_band_argument_text(&EqBandProblem::Gain(None));
    assert!(missing.contains("--eq-band"), "{missing}");
    assert!(missing.contains("gain after the band"), "{missing}");
    assert!(missing.contains("-12 to 12"), "{missing}");
    assert_eq!(missing.lines().count(), 2);
    let refused = eq_band_argument_text(&EqBandProblem::Gain(Some("13".to_string())));
    assert!(refused.contains("--eq-band"), "{refused}");
    assert!(refused.contains("gain of a whole number"), "{refused}");
    assert!(refused.contains("-12 to 12"), "{refused}");
    assert!(refused.contains("\"13\""), "{refused}");
    assert_eq!(refused.lines().count(), 2);
}

// The client refuses a mistyped `--eq-preset` name before the socket is
// resolved, and only a name the player's own matching would not apply: a
// built-in in any ASCII case, or a saved custom, must always ride the wire,
// exactly as `apply_named_preset` matches them.
#[test]
fn eq_preset_names_the_player_would_apply_are_accepted() {
    let customs = [CustomPreset::from_curve(
        String::from("MyMix"),
        0.0,
        [0.0; BAND_COUNT],
    )];
    for name in [
        "Dance",
        "dance",
        "DaNcE",
        "Full Bass & Treble",
        "MyMix",
        "mymix",
        "MymIx",
    ] {
        assert!(preset_name_is_accepted(name, &customs), "{name}");
    }
    // A built-in is accepted with no customs loaded either.
    assert!(preset_name_is_accepted("Dance", &[]));
    for name in ["Danc", "zzzq", "Bass", "", "   "] {
        assert!(!preset_name_is_accepted(name, &customs), "{name}");
    }
}
