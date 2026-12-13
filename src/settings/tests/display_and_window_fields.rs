//! Settings display and window field tests: the elapsed/remaining time
//! readout, the visualizer mode with its legacy boolean, autoscroll, panel
//! visibility, and always-on-top round trips and their malformed-value
//! fallbacks.

use super::*;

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
