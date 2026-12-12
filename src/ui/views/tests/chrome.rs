use super::options::options_overlay_element;
use super::*;

// The app bar's drag region spans only the space between the M button and the
// shade button. Putting the tapes inside it must center NOSTALGIA in that
// middle span, not in the whole window, while the edge controls keep their
// pinned places.
#[test]
fn title_bar_centers_its_name_between_its_edge_controls() {
    let renderer = layout_capture::headless_renderer();
    let mut element = view_title_bar(false);
    let capture = layout_capture::capture_text(&mut element, &renderer);

    let mut containers = CapturedContainers::default();
    layout_capture::operate(&mut element, &renderer, &mut containers);

    // The M button and the shade button each draw a container at their pinned
    // width. Read the M slot's right edge and the leftmost 22px button's left
    // edge from the laid-out tree rather than from their glyph bounds, whose
    // measured widths vary with the renderer.
    let menu_right = containers
        .0
        .iter()
        .filter(|bounds| (bounds.width - TITLE_BAR_LEFT_BUTTON_WIDTH).abs() < 0.5)
        .map(|bounds| bounds.x + bounds.width)
        .fold(f32::NEG_INFINITY, f32::max);
    let shade_left = containers
        .0
        .iter()
        .filter(|bounds| (bounds.width - TITLE_BAR_BUTTON_WIDTH).abs() < 0.5)
        .map(|bounds| bounds.x)
        .fold(f32::INFINITY, f32::min);
    let middle_center = (menu_right + shade_left) / 2.0;

    let name = capture.find("NOSTALGIA");
    let name_center = name.x + name.width / 2.0;
    assert!(
        (name_center - middle_center).abs() < 0.5,
        "NOSTALGIA must center between the M and shade controls: {name:?}, \
         span {menu_right:?}..{shade_left:?}"
    );
}

// The title bar's left slot is the classic main-menu M button, and a press
// publishes the About toggle. It must not still be an always-on-top control:
// the LCD strip's A keeps that job.
#[test]
fn title_bar_m_button_publishes_toggle_about() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element = view_title_bar(false);
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let menu = capture.find("M");
    let messages = layout_capture::click_at(
        element,
        &mut renderer,
        iced::Point::new(menu.center_x(), menu.center_y()),
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| matches!(message, Message::ToggleAbout))
            .count(),
        1,
        "a press on M must publish exactly one ToggleAbout: {messages:?}"
    );
    assert!(
        !messages
            .iter()
            .any(|message| matches!(message, Message::ToggleAlwaysOnTop)),
        "the title bar's left slot must no longer toggle always-on-top: {messages:?}"
    );
}

/// The About overlay over a blank full-space base, so its layout is measured
/// against the same window limits as the root view.
fn about_overlay_element(signed_in: bool) -> Element<'static, Message> {
    let base: Element<'static, Message> = fill_base();
    super::super::view_about_overlay(base, signed_in)
}

#[test]
fn about_overlay_draws_the_name_version_tagline_and_library_source() {
    let sources = [
        (false, "Library: Sample library"),
        (true, "Library: Apple Music"),
    ];
    for (signed_in, library_source) in sources {
        let mut element = about_overlay_element(signed_in);
        let capture =
            layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
        let texts: Vec<&str> = capture.texts().collect();
        for expected in [
            "ABOUT NOSTALGIA",
            concat!("v", env!("CARGO_PKG_VERSION")),
            "The classic Winamp look, rebuilt in Rust — with Apple Music as the library.",
            library_source,
            "Close",
        ] {
            assert!(
                texts.contains(&expected),
                "the About overlay must draw {expected:?} (signed in: {signed_in}): {texts:?}"
            );
        }
    }
}

// Close and the backdrop each dismiss the panel with one ToggleAbout; a press
// on the panel's own text chrome is swallowed with Ignored, so the panel stays
// open.
#[test]
fn about_overlay_closes_from_close_and_backdrop_but_ignores_its_chrome() {
    let mut renderer = layout_capture::headless_renderer();
    for target in ["Close", "ABOUT NOSTALGIA", "BACKDROP"] {
        let mut element = about_overlay_element(false);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let point = if target == "BACKDROP" {
            iced::Point::new(2.0, capture.size().height - 2.0)
        } else {
            let bounds = capture.find(target);
            iced::Point::new(bounds.center_x(), bounds.center_y())
        };
        let messages = layout_capture::click_at(element, &mut renderer, point);
        let toggles = messages
            .iter()
            .filter(|message| matches!(message, Message::ToggleAbout))
            .count();
        if target == "ABOUT NOSTALGIA" {
            assert_eq!(
                toggles, 0,
                "the panel's chrome must not dismiss it: {messages:?}"
            );
            assert_eq!(
                messages.len(),
                1,
                "the panel must publish exactly one message: {messages:?}"
            );
            assert!(
                matches!(messages.first(), Some(Message::Ignored)),
                "the panel must swallow the press with Ignored: {messages:?}"
            );
        } else {
            assert_eq!(
                toggles, 1,
                "{target} must publish exactly one ToggleAbout: {messages:?}"
            );
        }
    }
}

// The panel is modal for the wheel too: a scroll over the backdrop or the
// panel is captured, so a wheel handler in the base beneath never fires.
#[test]
fn about_overlay_captures_the_wheel_from_the_base_beneath() {
    let mut renderer = layout_capture::headless_renderer();
    for over_panel in [false, true] {
        let base: Element<'static, Message> = iced::widget::MouseArea::new(fill_space())
            .on_scroll(|_| Message::ToggleEqualizerPanel)
            .into();
        let mut element = super::super::view_about_overlay(base, false);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let point = if over_panel {
            let bounds = capture.find("ABOUT NOSTALGIA");
            iced::Point::new(bounds.center_x(), bounds.center_y())
        } else {
            iced::Point::new(2.0, capture.size().height - 2.0)
        };
        let messages = layout_capture::publish_at(
            element,
            &mut renderer,
            &[iced::Event::Mouse(iced::mouse::Event::WheelScrolled {
                delta: iced::mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
            })],
            point,
        );
        assert!(
            !messages
                .iter()
                .any(|message| matches!(message, Message::ToggleEqualizerPanel)),
            "a wheel over the overlay (panel: {over_panel}) must not reach the base: {messages:?}"
        );
    }
}

// Every modal panel's heading draws in the tape gold of `theme::title_tape()`,
// not the `theme::text()` color its body lines use. The heading comes from one
// shared builder (`views::modal::panel_heading`, reached through `panel_column`
// by every panel except the Options menu, the Sort panel, and the browse
// context menu, which use it directly), so one pin here covers the whole
// chrome: each sampled heading's pixels must carry the tape's red and must stay
// under the tape's blue, which the ordinary chrome text exceeds. The headings
// sampled here are eight through `panel_column` (About, Jump to time, Save
// preset, Rename preset, Save list, Add to list, Play URL, and Preferences) and
// Options, which shares only the heading.
#[test]
fn panel_headings_draw_in_tape_gold_not_the_chrome_text_color() {
    let mut renderer = layout_capture::headless_renderer();
    let tape = theme::title_tape().into_rgba8();
    let chrome = theme::text().into_rgba8();
    // The pin only separates the two fills if their blue channels differ.
    assert!(
        tape[2] < chrome[2],
        "tape {tape:?} vs chrome text {chrome:?}"
    );
    for (heading, mut element) in [
        ("ABOUT NOSTALGIA", about_overlay_element(false)),
        ("JUMP TO TIME", jump_time_element()),
        ("SAVE PRESET", save_preset_element()),
        ("RENAME PRESET", rename_preset_element()),
        ("DELETE PRESET", delete_preset_element()),
        ("SAVE LIST", save_list_element()),
        ("ADD TO LIST", add_to_list_element()),
        ("PLAY URL", play_url_element()),
        ("PREFERENCES", preferences_element()),
        ("OPTIONS", options_overlay_element(false)),
    ] {
        let (capture, pixels) = layout_capture::capture_text_and_pixels(
            &mut element,
            &mut renderer,
            &iced::Theme::Dark,
        );
        let bounds = capture.find(heading);
        assert!(
            pixels.max_red_in(bounds) >= tape[0],
            "the {heading} heading must draw in the tape gold {tape:?}"
        );
        assert!(
            pixels.max_blue_in(bounds) <= tape[2],
            "the {heading} heading must not draw in the chrome text color {chrome:?}"
        );
    }
}

// A section band must be exactly the title bar's height and carry only its
// centered label between the two filler tapes. The root-view tests check where
// the bands appear; this pins the band widget's own geometry and that no
// button or stray text rides along with the decorative label.
#[test]
fn title_band_centers_its_label_at_the_title_bar_height() {
    let mut element = view_title_band("NOSTALGIA EQUALIZER");
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());

    assert_eq!(capture.size().height, TITLE_BAR_HEIGHT);
    let texts: Vec<&str> = capture.texts().collect();
    assert_eq!(texts, vec!["NOSTALGIA EQUALIZER"]);

    let label = capture.find("NOSTALGIA EQUALIZER");
    let label_center = label.x + label.width / 2.0;
    let band_center = capture.size().width / 2.0;
    assert!(
        (label_center - band_center).abs() < 0.5,
        "the section label must be centered in its band: {label:?} in {:?}",
        capture.size()
    );
}

fn jump_time_element() -> Element<'static, Message> {
    let base: Element<'_, Message> = fill_base();
    super::super::view_jump_time_overlay(base, "", std::time::Duration::from_secs(30), None)
}

fn save_preset_element() -> Element<'static, Message> {
    let base: Element<'_, Message> = fill_base();
    super::super::view_save_preset_overlay(
        base,
        "Very Fuzzed",
        Some(crate::ui::naming::EMPTY_NAME_NOTE),
    )
}

fn rename_preset_element() -> Element<'static, Message> {
    let base: Element<'_, Message> = fill_base();
    super::super::view_rename_preset_overlay(
        base,
        "Very Fuzzed",
        Some(crate::ui::naming::EMPTY_NAME_NOTE),
    )
}

fn delete_preset_element() -> Element<'static, Message> {
    let base: Element<'_, Message> = fill_base();
    super::super::view_delete_preset_overlay(
        base,
        "Morning Drive",
        Some(crate::ui::naming::EMPTY_NAME_NOTE),
    )
}

fn save_list_element() -> Element<'static, Message> {
    let base: Element<'_, Message> = fill_base();
    super::super::view_save_list_overlay(
        base,
        "Morning Drive",
        Some(crate::ui::naming::EMPTY_NAME_NOTE),
    )
}

fn add_to_list_element() -> Element<'static, Message> {
    let base: Element<'_, Message> = fill_base();
    super::super::view_add_to_list_overlay(
        base,
        "Morning Drive",
        Some(crate::ui::naming::EMPTY_NAME_NOTE),
        &[],
    )
}

fn play_url_element() -> Element<'static, Message> {
    let base: Element<'_, Message> = fill_base();
    super::super::view_play_url_overlay(base, "https://example.com/live", None)
}

fn preferences_element() -> Element<'static, Message> {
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
            signed_in: false,
            signed_out: false,
            sign_in_available: false,
            note: None,
            skin_note: None,
        },
    )
}

// The Save list overlay draws its heading, box, note, and buttons through the
// same modal script the Save preset overlay uses.
#[test]
fn save_list_overlay_draws_its_heading_note_and_buttons() {
    let mut element = save_list_element();
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    for expected in ["SAVE LIST", "Type a name", "Save", "Delete", "Close"] {
        assert!(
            texts.contains(&expected),
            "the Save list overlay must draw {expected:?}: {texts:?}"
        );
    }
}

// A Save list panel without a stored note draws none, so a just-opened panel
// shows only the heading, the box, and the buttons.
#[test]
fn save_list_overlay_without_a_note_draws_no_note() {
    let base: Element<'_, Message> = fill_base();
    let mut element = super::super::view_save_list_overlay(base, "", None);
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        !texts.contains(&"Type a name"),
        "a fresh panel must not pre-draw the empty-name note: {texts:?}"
    );
}

// `Close` and the backdrop each publish one ToggleSaveList, `Save`
// publishes one SaveListSubmitted, and `Delete` publishes one
// DeleteListSubmitted: the same modal script the other naming panels use.
#[test]
fn save_list_overlay_buttons_and_backdrop_publish_their_messages() {
    let mut renderer = layout_capture::headless_renderer();
    for target in ["Save", "Delete"] {
        let mut element = save_list_element();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let bounds = capture.find(target);
        let point = iced::Point::new(bounds.center_x(), bounds.center_y());
        let messages = layout_capture::click_at(element, &mut renderer, point);
        if target == "Save" {
            assert!(
                matches!(messages.as_slice(), [Message::SaveListSubmitted]),
                "Save must publish one SaveListSubmitted: {messages:?}"
            );
        } else {
            assert!(
                matches!(messages.as_slice(), [Message::DeleteListSubmitted]),
                "Delete must publish one DeleteListSubmitted: {messages:?}"
            );
        }
    }
    // The `Delete` button sits between `Save` and `Close` in the row: its
    // center lands between their centers.
    let mut element = save_list_element();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let save_x = capture.find("Save").center_x();
    let delete_x = capture.find("Delete").center_x();
    let close_x = capture.find("Close").center_x();
    assert!(
        save_x < delete_x && delete_x < close_x,
        "the button row must read Save, Delete, Close: {save_x} {delete_x} {close_x}"
    );
    for target in ["Close", "BACKDROP"] {
        let mut element = save_list_element();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let point = if target == "BACKDROP" {
            iced::Point::new(2.0, capture.size().height - 2.0)
        } else {
            let bounds = capture.find(target);
            iced::Point::new(bounds.center_x(), bounds.center_y())
        };
        let messages = layout_capture::click_at(element, &mut renderer, point);
        assert!(
            matches!(messages.as_slice(), [Message::ToggleSaveList]),
            "{target} must publish one ToggleSaveList: {messages:?}"
        );
    }
}

// The Play URL overlay draws its heading, box, and buttons through the same
// modal script the Save naming panels use — with a `Bookmark` button and no
// `Delete`, since a URL is played or saved, never deleted here.
#[test]
fn play_url_overlay_draws_its_heading_and_buttons_without_delete() {
    let mut element = play_url_element();
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    for expected in ["PLAY URL", "Save", "Bookmark", "Close"] {
        assert!(
            texts.contains(&expected),
            "the Play URL overlay must draw {expected:?}: {texts:?}"
        );
    }
    assert!(
        !texts.contains(&"Delete"),
        "the Play URL overlay must draw no Delete button: {texts:?}"
    );
}

// A Play URL panel with a stored note draws it, so a refused submit shows
// its wording; the box's placeholder is the panel's own.
#[test]
fn play_url_overlay_draws_a_stored_note() {
    let base: Element<'_, Message> = fill_base();
    let mut element = super::super::view_play_url_overlay(
        base,
        "",
        Some(super::super::play_url::PLAY_URL_EMPTY_NOTE),
    );
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&"Type a URL"),
        "a stored note must draw: {texts:?}"
    );
}

// `Close` and the backdrop each publish one TogglePlayUrl, `Save` publishes
// one PlayUrlSubmitted, `Bookmark` publishes one BookmarkUrl, and no `Delete`
// sits in the row: the same modal script the other naming panels use, minus
// the delete.
#[test]
fn play_url_overlay_buttons_and_backdrop_publish_their_messages() {
    let mut renderer = layout_capture::headless_renderer();
    for target in ["Save", "Bookmark"] {
        let mut element = play_url_element();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let bounds = capture.find(target);
        let point = iced::Point::new(bounds.center_x(), bounds.center_y());
        let messages = layout_capture::click_at(element, &mut renderer, point);
        match target {
            "Save" => assert!(
                matches!(messages.as_slice(), [Message::PlayUrlSubmitted]),
                "Save must publish one PlayUrlSubmitted: {messages:?}"
            ),
            "Bookmark" => assert!(
                matches!(messages.as_slice(), [Message::BookmarkUrl]),
                "Bookmark must publish one BookmarkUrl: {messages:?}"
            ),
            _ => unreachable!(),
        }
    }
    for target in ["Close", "BACKDROP"] {
        let mut element = play_url_element();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let point = if target == "BACKDROP" {
            iced::Point::new(2.0, capture.size().height - 2.0)
        } else {
            let bounds = capture.find(target);
            iced::Point::new(bounds.center_x(), bounds.center_y())
        };
        let messages = layout_capture::click_at(element, &mut renderer, point);
        assert!(
            matches!(messages.as_slice(), [Message::TogglePlayUrl]),
            "{target} must publish one TogglePlayUrl: {messages:?}"
        );
    }
}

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

#[test]
fn save_preset_overlay_draws_its_heading_note_and_buttons() {
    // The box's own text is iced's, not an ordinary text draw, so the
    // captured texts pin the heading, the stored inline note, and the
    // buttons; the typed name is covered by the submit tests in
    // `src/ui/tests/save_preset_panel_tests.rs` and
    // `src/ui/tests/save_preset_validation_tests.rs`.
    let mut element = save_preset_element();
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    for expected in [
        "SAVE PRESET",
        crate::ui::naming::EMPTY_NAME_NOTE,
        "Save",
        "Delete",
        "Close",
    ] {
        assert!(
            texts.contains(&expected),
            "the Save preset overlay must draw {expected:?}: {texts:?}"
        );
    }
}

// A Save preset panel without a stored note draws none, so a just-opened
// panel shows only the heading, the box, and the buttons.
#[test]
fn save_preset_overlay_without_a_note_draws_no_note() {
    let base: Element<'_, Message> = fill_base();
    let mut element = super::super::view_save_preset_overlay(base, "", None);
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        !texts.contains(&crate::ui::naming::EMPTY_NAME_NOTE),
        "a fresh panel must not pre-draw the empty-name note: {texts:?}"
    );
}

#[test]
fn save_preset_overlay_buttons_and_backdrop_publish_their_messages() {
    let mut renderer = layout_capture::headless_renderer();
    for target in ["Save", "Delete"] {
        let mut element = save_preset_element();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let bounds = capture.find(target);
        let point = iced::Point::new(bounds.center_x(), bounds.center_y());
        let messages = layout_capture::click_at(element, &mut renderer, point);
        if target == "Save" {
            assert!(
                matches!(messages.as_slice(), [Message::SavePresetSubmitted]),
                "Save must publish one SavePresetSubmitted: {messages:?}"
            );
        } else {
            assert!(
                matches!(messages.as_slice(), [Message::DeletePresetSubmitted]),
                "Delete must publish one DeletePresetSubmitted: {messages:?}"
            );
        }
    }
    // The `Delete` button sits between `Save` and `Close` in the row: its
    // center lands between their centers.
    let mut element = save_preset_element();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let save_x = capture.find("Save").center_x();
    let delete_x = capture.find("Delete").center_x();
    let close_x = capture.find("Close").center_x();
    assert!(
        save_x < delete_x && delete_x < close_x,
        "the button row must read Save, Delete, Close: {save_x} {delete_x} {close_x}"
    );
    for target in ["Close", "BACKDROP"] {
        let mut element = save_preset_element();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let point = if target == "BACKDROP" {
            iced::Point::new(2.0, capture.size().height - 2.0)
        } else {
            let bounds = capture.find(target);
            iced::Point::new(bounds.center_x(), bounds.center_y())
        };
        let messages = layout_capture::click_at(element, &mut renderer, point);
        assert!(
            matches!(messages.as_slice(), [Message::ToggleSavePreset]),
            "{target} must publish one ToggleSavePreset: {messages:?}"
        );
    }
}

// The rename overlay reuses the naming-panel chrome: heading, stored note,
// and only the `Save` and `Close` buttons — no `Delete`, unlike the Save
// preset panel it came from.
#[test]
fn rename_preset_overlay_draws_its_heading_note_and_buttons() {
    let mut element = rename_preset_element();
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    for expected in [
        "RENAME PRESET",
        crate::ui::naming::EMPTY_NAME_NOTE,
        "Save",
        "Close",
    ] {
        assert!(
            texts.contains(&expected),
            "the Rename preset overlay must draw {expected:?}: {texts:?}"
        );
    }
    assert!(
        !texts.contains(&"Delete"),
        "the Rename preset overlay must draw no Delete button: {texts:?}"
    );
    assert!(
        !texts.contains(&"Rename"),
        "the Rename preset overlay must draw no Rename button: {texts:?}"
    );
}

// The box shows the `New name` placeholder while empty and the stored name
// when rename mode prefills it. The input widget's visible text is read
// through its operation, not the text capture.
#[test]
fn rename_preset_overlay_uses_the_new_name_placeholder_and_prefills_the_name() {
    use iced::advanced::widget::operation::TextInput;

    #[derive(Default)]
    struct CapturedInput(String);
    impl Operation for CapturedInput {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn text_input(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn TextInput) {
            if id == Some(&Id::new(crate::ui::views::SAVE_PRESET_INPUT_ID)) {
                self.0 = state.text().to_string();
            }
        }
    }

    let renderer = layout_capture::headless_renderer();
    for (name, expected) in [("", "New name"), ("Very Fuzzed", "Very Fuzzed")] {
        let base: Element<'_, Message> = fill_base();
        let mut element = super::super::view_rename_preset_overlay(base, name, None);
        let mut captured = CapturedInput::default();
        layout_capture::operate(&mut element, &renderer, &mut captured);
        assert_eq!(captured.0, expected, "box text for name {name:?}");
    }
}

#[test]
fn rename_preset_overlay_buttons_and_backdrop_publish_their_messages() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element = rename_preset_element();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let bounds = capture.find("Save");
    let messages = layout_capture::click_at(
        element,
        &mut renderer,
        iced::Point::new(bounds.center_x(), bounds.center_y()),
    );
    assert!(
        matches!(messages.as_slice(), [Message::RenamePresetSubmitted]),
        "Save must publish one RenamePresetSubmitted: {messages:?}"
    );

    let mut element = rename_preset_element();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let save_x = capture.find("Save").center_x();
    let close_x = capture.find("Close").center_x();
    assert!(
        save_x < close_x,
        "the button row must read Save, Close: {save_x} {close_x}"
    );
    for target in ["Close", "BACKDROP"] {
        let mut element = rename_preset_element();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let point = if target == "BACKDROP" {
            iced::Point::new(2.0, capture.size().height - 2.0)
        } else {
            let bounds = capture.find(target);
            iced::Point::new(bounds.center_x(), bounds.center_y())
        };
        let messages = layout_capture::click_at(element, &mut renderer, point);
        assert!(
            matches!(messages.as_slice(), [Message::ToggleSavePreset]),
            "{target} must publish one ToggleSavePreset: {messages:?}"
        );
    }
}

// The delete overlay heads itself `DELETE PRESET`, prefills the applied
// custom's stored name, and draws the stored note plus only `Delete` and
// `Close`: no `Save` button, because the panel only deletes.
#[test]
fn delete_preset_overlay_draws_its_heading_prefilled_name_and_buttons() {
    use iced::advanced::widget::operation::TextInput;

    #[derive(Default)]
    struct CapturedInput(String);
    impl Operation for CapturedInput {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn text_input(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn TextInput) {
            if id == Some(&Id::new(crate::ui::views::SAVE_PRESET_INPUT_ID)) {
                self.0 = state.text().to_string();
            }
        }
    }

    let renderer = layout_capture::headless_renderer();
    let mut element = delete_preset_element();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let texts: Vec<&str> = capture.texts().collect();
    for expected in [
        "DELETE PRESET",
        crate::ui::naming::EMPTY_NAME_NOTE,
        "Delete",
        "Close",
    ] {
        assert!(
            texts.contains(&expected),
            "the Delete preset overlay must draw {expected:?}: {texts:?}"
        );
    }
    assert!(
        !texts.contains(&"Save"),
        "the Delete preset overlay must draw no Save button: {texts:?}"
    );

    let mut element = delete_preset_element();
    let mut captured = CapturedInput::default();
    layout_capture::operate(&mut element, &renderer, &mut captured);
    assert_eq!(captured.0, "Morning Drive");
}

#[test]
fn delete_preset_overlay_buttons_and_backdrop_publish_their_messages() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element = delete_preset_element();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let bounds = capture.find("Delete");
    let messages = layout_capture::click_at(
        element,
        &mut renderer,
        iced::Point::new(bounds.center_x(), bounds.center_y()),
    );
    assert!(
        matches!(messages.as_slice(), [Message::DeletePresetSubmitted]),
        "Delete must publish one DeletePresetSubmitted: {messages:?}"
    );

    for target in ["Close", "BACKDROP"] {
        let mut element = delete_preset_element();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let point = if target == "BACKDROP" {
            iced::Point::new(2.0, capture.size().height - 2.0)
        } else {
            let bounds = capture.find(target);
            iced::Point::new(bounds.center_x(), bounds.center_y())
        };
        let messages = layout_capture::click_at(element, &mut renderer, point);
        assert!(
            matches!(messages.as_slice(), [Message::ToggleSavePreset]),
            "{target} must publish one ToggleSavePreset: {messages:?}"
        );
    }
}

// The Jump to time overlay draws the inline note the submit handler stores
// after a refused seek, which a just-opened panel (`None`) does not show.
#[test]
fn jump_time_overlay_draws_a_refused_seek_note() {
    let base: Element<'_, Message> = fill_base();
    let mut element = super::super::view_jump_time_overlay(
        base,
        "1:2x",
        std::time::Duration::from_secs(30),
        Some(super::super::JUMP_TIME_BAD_TIME_NOTE),
    );
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&super::super::JUMP_TIME_BAD_TIME_NOTE),
        "the Jump to time overlay must draw its note: {texts:?}"
    );
}

#[test]
fn jump_time_overlay_draws_its_heading_length_and_buttons() {
    let mut element = jump_time_element();
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    for expected in ["JUMP TO TIME", "Track length: 0:30", "Jump", "Close"] {
        assert!(
            texts.contains(&expected),
            "the Jump to time overlay must draw {expected:?}: {texts:?}"
        );
    }
}

#[test]
fn jump_time_overlay_buttons_and_backdrop_publish_their_messages() {
    let mut renderer = layout_capture::headless_renderer();
    for target in ["Close", "BACKDROP", "Jump"] {
        let mut element = jump_time_element();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let point = if target == "BACKDROP" {
            iced::Point::new(2.0, capture.size().height - 2.0)
        } else {
            let bounds = capture.find(target);
            iced::Point::new(bounds.center_x(), bounds.center_y())
        };
        let messages = layout_capture::click_at(element, &mut renderer, point);
        if target == "Jump" {
            assert!(
                matches!(messages.as_slice(), [Message::JumpTimeSubmitted]),
                "Jump must publish one JumpTimeSubmitted: {messages:?}"
            );
        } else {
            assert!(
                matches!(messages.as_slice(), [Message::ToggleJumpTime]),
                "{target} must publish one ToggleJumpTime: {messages:?}"
            );
        }
    }
}

#[test]
fn transport_options_button_publishes_toggle_options() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element = view_transport_controls(0.5, 0.0, false, false, true, true);
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let library = capture.find("PL");
    // Part 2/4 of the pixel-font split swapped the lightning glyph for `≡`,
    // which the shape face covers crisply.
    let options = capture.find("≡");
    assert!(
        options.x > library.x,
        "the options button must sit after PL: PL {:?}, options {:?}",
        library,
        options
    );
    let messages = layout_capture::click_at(
        element,
        &mut renderer,
        iced::Point::new(options.center_x(), options.center_y()),
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| matches!(message, Message::ToggleOptions))
            .count(),
        1,
        "a press on the options button must publish exactly one ToggleOptions: {messages:?}"
    );
}

// Part 2/4 of the pixel-font split put the app bar's label in the vendored
// Silkscreen face at the on-grid 16px size. A fixed-width button reports its
// content box rather than the text's advance, but the band's label is the one
// chrome text iced hands its own shrink width, so the pin carries the family's
// measured run: "NOSTALGIA" at the band label's 8px size measures 50.0 — the
// exact halving of the 100.0 the vendored face measured at the split's old
// 16px mapping (see part 1/4's seam test). A lost registration or a swapped
// family (the system sans measured `H` at 11.856 at 16px) moves the number,
// so the regression fails here instead of silently reaping the chrome look.
#[test]
fn title_band_label_draws_the_silkscreen_face() {
    let renderer = layout_capture::headless_renderer();
    let mut band: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
        view_title_band("NOSTALGIA");
    let capture = layout_capture::capture_text(&mut band, &renderer);
    let label = capture.find("NOSTALGIA");
    assert_eq!(
        label.width, 50.0,
        "the band label must draw in the vendored Silkscreen face: {label:?}"
    );
}

// The Add to list overlay draws its heading, box, note, and only Save and
// Close through the same shared naming-panel script as Save list.
#[test]
fn add_to_list_overlay_draws_its_heading_note_and_buttons() {
    let mut element = add_to_list_element();
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    for expected in ["ADD TO LIST", "Type a name", "Save", "Close"] {
        assert!(
            texts.contains(&expected),
            "the Add to list overlay must draw {expected:?}: {texts:?}"
        );
    }
    assert!(
        !texts.contains(&"Delete"),
        "the append panel draws no Delete button: {texts:?}"
    );
}

// A just-opened append panel carries no stored note, so it draws none.
#[test]
fn add_to_list_overlay_without_a_note_draws_no_note() {
    let base: Element<'_, Message> = fill_base();
    let mut element = super::super::view_add_to_list_overlay(base, "", None, &[]);
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        !texts.contains(&"Type a name"),
        "a fresh append panel must not pre-draw the empty-name note: {texts:?}"
    );
}

// The append panel lists every saved list beneath the box in stored order, and
// clicking one publishes exactly that list's name change, as typing does.
#[test]
fn add_to_list_overlay_lists_saved_lists_and_a_pick_fills_the_box() {
    let saved_lists = [
        crate::settings::SavedPlaylist {
            name: "Commute".to_string(),
            song_ids: Vec::new(),
        },
        crate::settings::SavedPlaylist {
            name: "Mid".to_string(),
            song_ids: Vec::new(),
        },
        crate::settings::SavedPlaylist {
            name: "Evening".to_string(),
            song_ids: Vec::new(),
        },
    ];
    let mut renderer = layout_capture::headless_renderer();
    let base: Element<'_, Message> = fill_base();
    let mut element = super::super::view_add_to_list_overlay(base, "", None, &saved_lists);
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let texts: Vec<&str> = capture.texts().collect();
    let positions: Vec<usize> = ["Commute", "Mid", "Evening"]
        .iter()
        .map(|name| {
            texts
                .iter()
                .position(|text| text == name)
                .unwrap_or_else(|| panic!("the pick list must draw {name:?}: {texts:?}"))
        })
        .collect();
    assert!(
        texts.contains(&"Saved lists"),
        "the pick list must carry its label: {texts:?}"
    );
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the pick list must draw the saved lists in stored order: {texts:?}"
    );

    let base: Element<'_, Message> = fill_base();
    let mut element = super::super::view_add_to_list_overlay(base, "", None, &saved_lists);
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let bounds = capture.find("Mid");
    let point = iced::Point::new(bounds.center_x(), bounds.center_y());
    let messages = layout_capture::click_at(element, &mut renderer, point);
    assert!(
        matches!(messages.as_slice(), [Message::AddToListNameChanged(name)] if name == "Mid"),
        "a pick must publish only its full stored name as a name change: {messages:?}"
    );
}

// With no saved list stored, the append panel draws no pick list at all.
#[test]
fn add_to_list_overlay_draws_no_pick_list_without_saved_lists() {
    let mut element = add_to_list_element();
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        !texts.contains(&"Saved lists"),
        "an empty saved-list set must draw no pick list: {texts:?}"
    );
}

// A long saved-list name draws clipped so it cannot widen the panel, while the
// click still carries the full stored name for the box.
#[test]
fn a_long_saved_list_name_draws_clipped_and_a_pick_fills_the_full_name() {
    let full = "abcdefghijklmnopqrstuvwxyzabcd";
    let clipped = "abcdefghijklmnopqrstuvwxyza…";
    let saved_lists = [crate::settings::SavedPlaylist {
        name: full.to_string(),
        song_ids: Vec::new(),
    }];
    let mut renderer = layout_capture::headless_renderer();
    let base: Element<'_, Message> = fill_base();
    let mut element = super::super::view_add_to_list_overlay(base, "", None, &saved_lists);
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&clipped),
        "the long name must draw clipped to 27 characters plus an ellipsis: {texts:?}"
    );
    assert!(
        !texts.contains(&full),
        "the long name must not draw in full: {texts:?}"
    );

    let base: Element<'_, Message> = fill_base();
    let mut element = super::super::view_add_to_list_overlay(base, "", None, &saved_lists);
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let bounds = capture.find(clipped);
    let point = iced::Point::new(bounds.center_x(), bounds.center_y());
    let messages = layout_capture::click_at(element, &mut renderer, point);
    assert!(
        matches!(messages.as_slice(), [Message::AddToListNameChanged(name)] if name == full),
        "the clipped pick must carry the full stored name: {messages:?}"
    );
}

// `Save` publishes one AddToListSubmitted, while `Close` and the backdrop each
// publish one CloseAddToList: the append panel's own messages, not Save list's.
#[test]
fn add_to_list_overlay_save_and_close_publish_their_messages() {
    let mut renderer = layout_capture::headless_renderer();
    let mut element = add_to_list_element();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let bounds = capture.find("Save");
    let point = iced::Point::new(bounds.center_x(), bounds.center_y());
    let messages = layout_capture::click_at(element, &mut renderer, point);
    assert!(
        matches!(messages.as_slice(), [Message::AddToListSubmitted]),
        "Save must publish one AddToListSubmitted: {messages:?}"
    );

    for target in ["Close", "BACKDROP"] {
        let mut element = add_to_list_element();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let point = if target == "BACKDROP" {
            iced::Point::new(2.0, capture.size().height - 2.0)
        } else {
            let bounds = capture.find(target);
            iced::Point::new(bounds.center_x(), bounds.center_y())
        };
        let messages = layout_capture::click_at(element, &mut renderer, point);
        assert!(
            matches!(messages.as_slice(), [Message::CloseAddToList]),
            "{target} must publish one CloseAddToList: {messages:?}"
        );
    }
}
