use super::super::browse_context::HEADING;
use super::*;
use crate::ui::handlers::browse::context::context_rows_for;

/// The context menu over a blank full-space base for the browse level `view`,
/// laid out against the same window limits as the root view.
fn context_element(
    view: &CurrentView,
    saved_playlist_selected: bool,
    saved_lists_exist: bool,
) -> Element<'static, Message> {
    super::super::view_browse_context_overlay(
        fill_base(),
        view,
        saved_playlist_selected,
        saved_lists_exist,
        false,
    )
}

/// The labels one browse level's context menu must draw: its action rows plus
/// Close.
fn expected_labels(
    view: &CurrentView,
    saved_playlist_selected: bool,
    saved_lists_exist: bool,
) -> Vec<&'static str> {
    context_rows_for(view, saved_playlist_selected, saved_lists_exist, false)
        .into_iter()
        .map(|row| row.label)
        .collect()
}

#[test]
fn context_menu_draws_the_heading_and_the_levels_rows() {
    let renderer = layout_capture::headless_renderer();
    for view in [
        CurrentView::Songs,
        CurrentView::Artists,
        CurrentView::Albums,
        CurrentView::AllSongs,
        CurrentView::Playlists,
    ] {
        let labels = expected_labels(&view, false, false);
        let mut element = context_element(&view, false, false);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let texts: Vec<&str> = capture.texts().collect();
        for expected in [HEADING]
            .into_iter()
            .chain(labels.iter().copied())
            .chain(["Close"])
        {
            assert!(
                texts.contains(&expected),
                "the context menu over {view:?} must draw {expected:?}: {texts:?}"
            );
        }
        // Every drawn row is one the handler accepts for this level, and the
        // menu draws no others: the count is the heading, the rows, and Close.
        assert_eq!(
            labels.len() + 2,
            texts.len(),
            "the context menu over {view:?} drew rows beyond its action list"
        );
    }
    // The songs level is the only one offering the list edits, so the levels'
    // row lists differ and the menu is not one fixed list.
    assert_eq!(expected_labels(&CurrentView::Songs, false, false).len(), 8);
    assert_eq!(
        expected_labels(&CurrentView::Artists, false, false).len(),
        3
    );
    assert_eq!(expected_labels(&CurrentView::Albums, false, false).len(), 3);
    // The flat song lists offer File info and Save list but keep the browse
    // buttons' restriction: their Remove and Clear buttons do not appear
    // there either.
    assert_eq!(
        expected_labels(&CurrentView::AllSongs, false, false).len(),
        6
    );
    assert_eq!(
        expected_labels(&CurrentView::RecentlyPlayed, false, false).len(),
        6
    );
}

#[test]
fn a_selected_saved_playlist_draws_one_delete_list_row() {
    let renderer = layout_capture::headless_renderer();
    let labels = expected_labels(&CurrentView::Playlists, true, false);
    assert_eq!(
        labels,
        ["Open", "Rename list", "Delete list", "Sort", "Reload"]
    );

    let mut element = context_element(&CurrentView::Playlists, true, false);
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let texts: Vec<&str> = capture.texts().collect();
    assert_eq!(
        texts.iter().filter(|text| **text == "Rename list").count(),
        1,
        "the saved-list menu must draw Rename list exactly once: {texts:?}"
    );
    assert_eq!(
        texts.iter().filter(|text| **text == "Delete list").count(),
        1,
        "the saved-list menu must draw Delete list exactly once: {texts:?}"
    );
    assert_eq!(
        labels.len() + 2,
        texts.len(),
        "a saved-list menu must draw only its action rows and Close: {texts:?}"
    );

    // The unsaved case keeps the menu it had: neither saved-list row.
    let mut element = context_element(&CurrentView::Playlists, false, false);
    let capture = layout_capture::capture_text(&mut element, &renderer);
    assert!(
        !capture.texts().any(|text| text == "Rename list"),
        "a library playlist row must draw no Rename list row"
    );
    assert!(
        !capture.texts().any(|text| text == "Delete list"),
        "a library playlist row must draw no Delete list row"
    );
}

#[test]
fn context_rows_publish_their_action_and_close_from_close_and_backdrop() {
    let mut renderer = layout_capture::headless_renderer();
    for row in context_rows_for(&CurrentView::Songs, false, false, false) {
        let mut element = context_element(&CurrentView::Songs, false, false);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let point = capture.find(row.label);
        let messages = layout_capture::click_at(
            element,
            &mut renderer,
            iced::Point::new(point.center_x(), point.center_y()),
        );
        let is_row_action = |message: &Message| matches!(message, Message::BrowseContextAction(action) if *action == row.action);
        assert_eq!(
            1,
            messages.iter().filter(|m| is_row_action(m)).count(),
            "a press on {} must publish one context action: {messages:?}",
            row.label,
        );
        // A row press must not also close the menu through the backdrop, or the
        // action would run against a panel that is already gone.
        assert!(
            !messages
                .iter()
                .any(|m| matches!(m, Message::CloseBrowseContext)),
            "{} must not also close the menu: {messages:?}",
            row.label,
        );
    }

    // Close and the backdrop each dismiss the menu with one CloseBrowseContext
    // and run no action.
    for label in ["Close", "BACKDROP"] {
        let mut element = context_element(&CurrentView::Songs, false, false);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let point = if label == "BACKDROP" {
            iced::Point::new(2.0, capture.size().height - 2.0)
        } else {
            let bounds = capture.find(label);
            iced::Point::new(bounds.center_x(), bounds.center_y())
        };
        let messages = layout_capture::click_at(element, &mut renderer, point);
        assert_eq!(
            1,
            messages
                .iter()
                .filter(|m| matches!(m, Message::CloseBrowseContext))
                .count(),
            "{label} must publish one CloseBrowseContext: {messages:?}"
        );
        assert!(
            !messages
                .iter()
                .any(|m| matches!(m, Message::BrowseContextAction(_))),
            "{label} must not also run an action: {messages:?}"
        );
    }
}

#[test]
fn add_to_list_draws_after_save_list_only_when_saved_lists_exist() {
    let renderer = layout_capture::headless_renderer();
    for view in [
        CurrentView::Songs,
        CurrentView::AllSongs,
        CurrentView::RecentlyPlayed,
    ] {
        let labels = expected_labels(&view, false, true);
        let save = labels
            .iter()
            .position(|label| *label == "Save list")
            .unwrap_or_else(|| panic!("{view:?} must draw Save list"));
        assert_eq!(
            labels.get(save + 1),
            Some(&"Add to list"),
            "{view:?} must draw Add to list directly after Save list: {labels:?}"
        );
        let mut element = context_element(&view, false, true);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let texts: Vec<&str> = capture.texts().collect();
        assert_eq!(
            texts.iter().filter(|text| **text == "Add to list").count(),
            1,
            "{view:?} must draw Add to list exactly once: {texts:?}"
        );

        // With no saved lists the append row is absent, so the menu never
        // offers an append with nowhere to go.
        let mut element = context_element(&view, false, false);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        assert!(
            !capture.texts().any(|text| text == "Add to list"),
            "{view:?} must draw no Add to list row without saved lists"
        );
    }

    // Every other level offers no append row even when saved lists exist.
    for view in [
        CurrentView::Artists,
        CurrentView::Albums,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
        CurrentView::Playlists,
        CurrentView::Genres,
        CurrentView::Years,
        CurrentView::Composers,
    ] {
        let mut element = context_element(&view, false, true);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        assert!(
            !capture.texts().any(|text| text == "Add to list"),
            "{view:?} must draw no Add to list row"
        );
    }
}

#[test]
fn play_next_draws_after_file_info_on_song_levels_and_flips_to_cancel() {
    let renderer = layout_capture::headless_renderer();
    for view in [
        CurrentView::Songs,
        CurrentView::AllSongs,
        CurrentView::RecentlyPlayed,
    ] {
        let labels = expected_labels(&view, false, false);
        let file_info = labels
            .iter()
            .position(|label| *label == "File info")
            .unwrap_or_else(|| panic!("{view:?} must draw File info"));
        assert_eq!(
            labels.get(file_info + 1),
            Some(&"Play next"),
            "{view:?} must draw Play next directly after File info: {labels:?}"
        );
        let mut element =
            super::super::view_browse_context_overlay(fill_base(), &view, false, false, true);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let texts: Vec<&str> = capture.texts().collect();
        assert_eq!(
            texts
                .iter()
                .filter(|text| **text == "Cancel play next")
                .count(),
            1,
            "a queued row must draw Cancel play next exactly once on {view:?}: {texts:?}"
        );
        assert!(
            !texts.contains(&"Play next"),
            "{view:?} must not also draw Play next beside Cancel play next: {texts:?}"
        );
    }

    // Every other level draws neither row, queued or not.
    for view in [
        CurrentView::Artists,
        CurrentView::Albums,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
        CurrentView::Playlists,
        CurrentView::Genres,
        CurrentView::Years,
        CurrentView::Composers,
    ] {
        let labels = expected_labels(&view, false, false);
        assert!(
            !labels.contains(&"Play next"),
            "{view:?} must draw no Play next row: {labels:?}"
        );
        let mut element =
            super::super::view_browse_context_overlay(fill_base(), &view, false, false, true);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        assert!(
            !capture.texts().any(|text| text == "Cancel play next"),
            "{view:?} must draw no Cancel play next row"
        );
    }
}
