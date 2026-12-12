//! The Save, Rename, and Delete preset overlays: their headings, stored notes,
//! prefilled names, button rows, and what their buttons and backdrops publish.

use super::chrome::{delete_preset_element, rename_preset_element, save_preset_element};
use super::*;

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
