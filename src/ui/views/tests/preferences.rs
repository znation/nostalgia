//! The Preferences overlay: its heading, settings labels, key row, Preview
//! line, device, skin, and account rows, stored notes, buttons, and backdrop.

use super::*;

use super::chrome::preferences_element;

// The title-token hint names the composer, disc, and rating tokens beside the
// older ones, as one text row.
#[test]
fn the_title_token_hint_names_the_composer_disc_and_rating_tokens() {
    let hint = super::super::preferences::PREFERENCES_TITLE_HINT;
    for expected in ["%c composer", "%d disc", "%r rating"] {
        assert!(
            hint.contains(expected),
            "the title-token hint must name {expected:?}: {hint:?}"
        );
    }
}

// The Preferences overlay draws its heading, both settings labels, the
// title-token hint, and its `Close` button — the saved settings with a
// surface of their own.
#[test]
fn preferences_overlay_draws_its_heading_label_and_close() {
    let mut element = preferences_element();
    let mut renderer = layout_capture::headless_renderer();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let texts: Vec<&str> = capture.texts().collect();
    for expected in [
        "PREFERENCES",
        "Fade out (seconds):",
        "Title format:",
        super::super::preferences::PREFERENCES_TITLE_HINT,
        "Preview: The Sample Band - Opening",
        "Output device:",
        "Refresh",
        "Default",
        "Close",
    ] {
        assert!(
            texts.contains(&expected),
            "the Preferences overlay must draw {expected:?}: {texts:?}"
        );
    }
    assert!(
        !texts.contains(&"Save"),
        "the Preferences overlay saves on Enter, not a Save button: {texts:?}"
    );

    let bounds = capture.find(super::super::preferences::PREFERENCES_DEVICE_REFRESH_LABEL);
    let point = iced::Point::new(bounds.center_x(), bounds.center_y());
    let messages = layout_capture::click_at(element, &mut renderer, point);
    assert!(
        matches!(messages.as_slice(), [Message::RefreshPreferencesDevices]),
        "the Refresh button must publish RefreshPreferencesDevices: {messages:?}"
    );
}

// The key row draws its pick-list label, current binding, box label, four
// buttons, and a stored note; each button publishes its own message.
#[test]
fn preferences_key_row_draws_its_labels_and_buttons_publish_their_messages() {
    let devices = vec!["Speakers".to_string()];
    let element = || -> Element<'_, Message> {
        let base: Element<'_, Message> = fill_base();
        super::super::view_preferences_overlay(
            base,
            super::super::PreferencesState {
                fade_text: "2",
                title_text: "%a - %t",
                title_preview: String::new(),
                skin_text: "",
                devices: &devices,
                audio_device: None,
                signed_in: false,
                signed_out: false,
                sign_in_available: false,
                note: None,
                skin_note: None,
                key_action: "next",
                key_binding: "b (default)".to_string(),
                key_text: "",
                key_note: Some(super::super::preferences::PREFERENCES_KEY_EMPTY_NOTE),
            },
        )
    };

    let mut renderer = layout_capture::headless_renderer();
    let mut drawn = element();
    let capture = layout_capture::capture_text(&mut drawn, &renderer);
    let texts: Vec<&str> = capture.texts().collect();
    for expected in [
        super::super::preferences::PREFERENCES_KEY_ACTION_LABEL,
        "Current: b (default)",
        super::super::preferences::PREFERENCES_KEY_NEW_LABEL,
        super::super::preferences::PREFERENCES_KEY_SET_LABEL,
        super::super::preferences::PREFERENCES_KEY_CLEAR_LABEL,
        super::super::preferences::PREFERENCES_KEY_DEFAULT_LABEL,
        super::super::preferences::PREFERENCES_KEY_RESET_LABEL,
        super::super::preferences::PREFERENCES_KEY_EMPTY_NOTE,
    ] {
        assert!(
            texts.contains(&expected),
            "the key row must draw {expected:?}: {texts:?}"
        );
    }

    for (label, expected) in [
        (
            super::super::preferences::PREFERENCES_KEY_SET_LABEL,
            (|message: &Message| matches!(message, Message::PreferencesKeyBindingSubmitted))
                as fn(&Message) -> bool,
        ),
        (
            super::super::preferences::PREFERENCES_KEY_CLEAR_LABEL,
            (|message: &Message| matches!(message, Message::PreferencesKeyBindingCleared))
                as fn(&Message) -> bool,
        ),
        (
            super::super::preferences::PREFERENCES_KEY_DEFAULT_LABEL,
            (|message: &Message| matches!(message, Message::PreferencesKeyBindingDefaulted))
                as fn(&Message) -> bool,
        ),
        (
            super::super::preferences::PREFERENCES_KEY_RESET_LABEL,
            (|message: &Message| matches!(message, Message::PreferencesKeymapReset))
                as fn(&Message) -> bool,
        ),
    ] {
        let mut element = element();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let bounds = capture.find(label);
        let messages = layout_capture::click_at(
            element,
            &mut renderer,
            iced::Point::new(bounds.center_x(), bounds.center_y()),
        );
        assert!(
            matches!(messages.as_slice(), [message] if expected(message)),
            "{label} must publish its key-row message: {messages:?}"
        );
    }
}

// A blank preview text draws no `Preview:` line, so the panel gains no empty
// label at launch or when the preview resolves no track.
#[test]
fn preferences_overlay_omits_the_preview_line_without_preview_text() {
    let base: Element<'static, Message> = fill_base();
    let mut element = super::super::view_preferences_overlay(
        base,
        super::super::PreferencesState {
            fade_text: "2",
            title_text: "",
            title_preview: String::new(),
            skin_text: "",
            key_action: "next",
            key_binding: "b (default)".to_string(),
            key_text: "",
            key_note: None,
            devices: &[],
            audio_device: None,
            signed_in: false,
            signed_out: false,
            sign_in_available: false,
            note: None,
            skin_note: None,
        },
    );
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        !texts
            .iter()
            .any(|text| text.contains(super::super::preferences::PREFERENCES_TITLE_PREVIEW_LABEL)),
        "an empty preview must draw no Preview: line: {texts:?}"
    );
}

// The device row draws one button per enumerated name and highlights the
// saved one; a press publishes that name.
#[test]
fn preferences_overlay_draws_device_names_and_publishes_a_pick() {
    let devices = vec!["Speakers".to_string(), "Headphones".to_string()];
    let base: Element<'static, Message> = fill_base();
    let mut element = super::super::view_preferences_overlay(
        base,
        super::super::PreferencesState {
            fade_text: "2",
            title_text: "%a - %t",
            title_preview: "The Sample Band - Opening".to_string(),
            skin_text: "",
            key_action: "next",
            key_binding: "b (default)".to_string(),
            key_text: "",
            key_note: None,
            devices: &devices,
            audio_device: Some("Headphones"),
            signed_in: false,
            signed_out: false,
            sign_in_available: false,
            note: None,
            skin_note: None,
        },
    );
    let mut renderer = layout_capture::headless_renderer();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let texts: Vec<&str> = capture.texts().collect();
    for expected in ["Output device:", "Speakers", "Headphones"] {
        assert!(
            texts.contains(&expected),
            "the device row must draw {expected:?}: {texts:?}"
        );
    }

    let bounds = capture.find("Speakers");
    let point = iced::Point::new(bounds.center_x(), bounds.center_y());
    let messages = layout_capture::click_at(element, &mut renderer, point);
    assert!(
        matches!(
            messages.as_slice(),
            [Message::PreferencesDevicePicked(name)] if name == "Speakers"
        ),
        "a device press must publish its name: {messages:?}"
    );
}

// The skin row draws its label and a stored note beneath the box.
#[test]
fn preferences_overlay_draws_the_skin_row_and_its_note() {
    let base: Element<'static, Message> = fill_base();
    let mut element = super::super::view_preferences_overlay(
        base,
        super::super::PreferencesState {
            fade_text: "2",
            title_text: "%a - %t",
            title_preview: "The Sample Band - Opening".to_string(),
            skin_text: "/packs/classic.wsz",
            key_action: "next",
            key_binding: "b (default)".to_string(),
            key_text: "",
            key_note: None,
            devices: &[],
            audio_device: None,
            signed_in: false,
            signed_out: false,
            sign_in_available: false,
            note: None,
            skin_note: Some(super::super::preferences::PREFERENCES_SKIN_RESTART_NOTE),
        },
    );
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    for expected in [
        "Skin file:",
        super::super::preferences::PREFERENCES_SKIN_RESTART_NOTE,
    ] {
        assert!(
            texts.contains(&expected),
            "the skin row must draw {expected:?}: {texts:?}"
        );
    }
}

// The `Sign out` row draws only with a session stored, and a press publishes
// the sign-out message.
#[test]
fn preferences_overlay_draws_sign_out_only_when_signed_in() {
    fn element(signed_in: bool) -> Element<'static, Message> {
        let base: Element<'_, Message> = fill_base();
        super::super::view_preferences_overlay(
            base,
            super::super::PreferencesState {
                fade_text: "2",
                title_text: "%a - %t",
                title_preview: "The Sample Band - Opening".to_string(),
                skin_text: "",
                key_action: "next",
                key_binding: "b (default)".to_string(),
                key_text: "",
                key_note: None,
                devices: &[],
                audio_device: None,
                signed_in,
                signed_out: false,
                sign_in_available: false,
                note: None,
                skin_note: None,
            },
        )
    }

    let mut signed_in = element(true);
    let mut renderer = layout_capture::headless_renderer();
    let capture = layout_capture::capture_text(&mut signed_in, &renderer);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&super::super::preferences::PREFERENCES_SIGN_OUT_LABEL),
        "a stored session must draw the sign-out row: {texts:?}"
    );
    let bounds = capture.find(super::super::preferences::PREFERENCES_SIGN_OUT_LABEL);
    let point = iced::Point::new(bounds.center_x(), bounds.center_y());
    let messages = layout_capture::click_at(signed_in, &mut renderer, point);
    assert!(
        matches!(messages.as_slice(), [Message::SignOut]),
        "the sign-out row must publish SignOut: {messages:?}"
    );

    let mut signed_out = element(false);
    let capture =
        layout_capture::capture_text(&mut signed_out, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        !texts.contains(&super::super::preferences::PREFERENCES_SIGN_OUT_LABEL),
        "no stored session must omit the sign-out row: {texts:?}"
    );
}

// The `Sign in again` row draws only after a sign-out latch, never beside the
// `Sign out` row, and a press publishes the sign-in message.
#[test]
fn preferences_overlay_draws_sign_in_again_only_after_signing_out() {
    fn element(signed_in: bool, signed_out: bool) -> Element<'static, Message> {
        let base: Element<'_, Message> = fill_base();
        super::super::view_preferences_overlay(
            base,
            super::super::PreferencesState {
                fade_text: "2",
                title_text: "%a - %t",
                title_preview: "The Sample Band - Opening".to_string(),
                skin_text: "",
                key_action: "next",
                key_binding: "b (default)".to_string(),
                key_text: "",
                key_note: None,
                devices: &[],
                audio_device: None,
                signed_in,
                signed_out,
                sign_in_available: false,
                note: None,
                skin_note: None,
            },
        )
    }

    let mut signed_out = element(false, true);
    let mut renderer = layout_capture::headless_renderer();
    let capture = layout_capture::capture_text(&mut signed_out, &renderer);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&super::super::preferences::PREFERENCES_SIGN_IN_LABEL),
        "the latch must draw the sign-in recovery row: {texts:?}"
    );
    assert!(
        !texts.contains(&super::super::preferences::PREFERENCES_SIGN_OUT_LABEL),
        "the sign-out row must not draw beside the recovery row: {texts:?}"
    );
    let bounds = capture.find(super::super::preferences::PREFERENCES_SIGN_IN_LABEL);
    let point = iced::Point::new(bounds.center_x(), bounds.center_y());
    let messages = layout_capture::click_at(signed_out, &mut renderer, point);
    assert!(
        matches!(messages.as_slice(), [Message::SignInAgain]),
        "the recovery row must publish SignInAgain: {messages:?}"
    );

    let mut signed_in = element(true, false);
    let capture =
        layout_capture::capture_text(&mut signed_in, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        !texts.contains(&super::super::preferences::PREFERENCES_SIGN_IN_LABEL),
        "a stored session must omit the recovery row: {texts:?}"
    );

    let mut neither = element(false, false);
    let capture = layout_capture::capture_text(&mut neither, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        !texts.contains(&super::super::preferences::PREFERENCES_SIGN_IN_LABEL)
            && !texts.contains(&super::super::preferences::PREFERENCES_SIGN_OUT_LABEL),
        "no session and no latch must draw neither row: {texts:?}"
    );
}

// The `Sign in` row draws only when no session and no sign-out latch holds a
// row of its own but a failed launch sign-in retained its developer token; a
// press publishes the same sign-in message, and a stored session or the latch
// still wins the single account row.
#[test]
fn preferences_overlay_draws_sign_in_for_a_retained_launch_token() {
    fn element(
        signed_in: bool,
        signed_out: bool,
        sign_in_available: bool,
    ) -> Element<'static, Message> {
        let base: Element<'_, Message> = fill_base();
        super::super::view_preferences_overlay(
            base,
            super::super::PreferencesState {
                fade_text: "2",
                title_text: "%a - %t",
                title_preview: "The Sample Band - Opening".to_string(),
                skin_text: "",
                key_action: "next",
                key_binding: "b (default)".to_string(),
                key_text: "",
                key_note: None,
                devices: &[],
                audio_device: None,
                signed_in,
                signed_out,
                sign_in_available,
                note: None,
                skin_note: None,
            },
        )
    }

    let mut retry = element(false, false, true);
    let mut renderer = layout_capture::headless_renderer();
    let capture = layout_capture::capture_text(&mut retry, &renderer);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&super::super::preferences::PREFERENCES_SIGN_IN_FRESH_LABEL),
        "a retained launch token must draw the sign-in row: {texts:?}"
    );
    assert!(
        !texts.contains(&super::super::preferences::PREFERENCES_SIGN_IN_LABEL)
            && !texts.contains(&super::super::preferences::PREFERENCES_SIGN_OUT_LABEL),
        "the fresh row must be the only account row: {texts:?}"
    );
    let bounds = capture.find(super::super::preferences::PREFERENCES_SIGN_IN_FRESH_LABEL);
    let point = iced::Point::new(bounds.center_x(), bounds.center_y());
    let messages = layout_capture::click_at(retry, &mut renderer, point);
    assert!(
        matches!(messages.as_slice(), [Message::SignInAgain]),
        "the fresh row must publish SignInAgain: {messages:?}"
    );

    let mut unavailable = element(false, false, false);
    let capture =
        layout_capture::capture_text(&mut unavailable, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        !texts.contains(&super::super::preferences::PREFERENCES_SIGN_IN_FRESH_LABEL),
        "a run with no retained token must omit the sign-in row: {texts:?}"
    );

    let mut signed_in = element(true, false, true);
    let capture =
        layout_capture::capture_text(&mut signed_in, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&super::super::preferences::PREFERENCES_SIGN_OUT_LABEL)
            && !texts.contains(&super::super::preferences::PREFERENCES_SIGN_IN_FRESH_LABEL),
        "a stored session must draw only the sign-out row: {texts:?}"
    );

    let mut latched = element(false, true, true);
    let capture = layout_capture::capture_text(&mut latched, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&super::super::preferences::PREFERENCES_SIGN_IN_LABEL)
            && !texts.contains(&super::super::preferences::PREFERENCES_SIGN_IN_FRESH_LABEL),
        "the sign-out latch must draw only the recovery row: {texts:?}"
    );
}

// A refused submit's inline note draws beneath the box; `Close` and the
// backdrop each publish the panel's own toggle.
#[test]
fn preferences_overlay_draws_a_stored_note_and_closes_from_close_and_backdrop() {
    let base: Element<'static, Message> = fill_base();
    let mut element = super::super::view_preferences_overlay(
        base,
        super::super::PreferencesState {
            fade_text: "11",
            title_text: "%a - %t",
            title_preview: "The Sample Band - Opening".to_string(),
            skin_text: "",
            key_action: "next",
            key_binding: "b (default)".to_string(),
            key_text: "",
            key_note: None,
            devices: &[],
            audio_device: None,
            signed_in: false,
            signed_out: false,
            sign_in_available: false,
            note: Some(super::super::preferences::PREFERENCES_INVALID_NOTE),
            skin_note: None,
        },
    );
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&super::super::preferences::PREFERENCES_INVALID_NOTE),
        "a stored note must draw: {texts:?}"
    );

    let mut renderer = layout_capture::headless_renderer();
    for target in ["Close", "BACKDROP"] {
        let mut element = preferences_element();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let point = if target == "BACKDROP" {
            iced::Point::new(2.0, capture.size().height - 2.0)
        } else {
            let bounds = capture.find(target);
            iced::Point::new(bounds.center_x(), bounds.center_y())
        };
        let messages = layout_capture::click_at(element, &mut renderer, point);
        assert!(
            matches!(messages.as_slice(), [Message::TogglePreferences]),
            "{target} must publish one TogglePreferences: {messages:?}"
        );
    }
}
