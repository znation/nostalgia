use super::super::browse_context::HEADING;
use super::*;
use crate::ui::handlers::browse::context::{RowMoveActions, SavedListActions, context_rows_for};

/// The context menu over a blank full-space base for the browse level `view`,
/// laid out against the same window limits as the root view.
fn context_element_with_actions(
    view: &CurrentView,
    saved_list: Option<SavedListActions>,
    saved_lists_exist: bool,
) -> Element<'static, Message> {
    super::super::view_browse_context_overlay(
        fill_base(),
        view,
        saved_list,
        saved_lists_exist,
        false,
        None,
    )
}

/// The same menu with both move rows available, for the callers that only care
/// whether the saved-list rows appear at all.
fn context_element(
    view: &CurrentView,
    saved_playlist_selected: bool,
    saved_lists_exist: bool,
) -> Element<'static, Message> {
    context_element_with_actions(
        view,
        saved_playlist_selected.then_some(SavedListActions {
            can_move_up: true,
            can_move_down: true,
            can_move_to_top: true,
            can_move_to_bottom: true,
        }),
        saved_lists_exist,
    )
}

/// The labels one browse level's context menu must draw: its action rows plus
/// Close.
fn expected_labels_with_actions(
    view: &CurrentView,
    saved_list: Option<SavedListActions>,
    saved_lists_exist: bool,
) -> Vec<&'static str> {
    context_rows_for(view, saved_list, saved_lists_exist, false, None)
        .into_iter()
        .map(|row| row.label)
        .collect()
}

/// The labels with both move rows available.
fn expected_labels(
    view: &CurrentView,
    saved_playlist_selected: bool,
    saved_lists_exist: bool,
) -> Vec<&'static str> {
    expected_labels_with_actions(
        view,
        saved_playlist_selected.then_some(SavedListActions {
            can_move_up: true,
            can_move_down: true,
            can_move_to_top: true,
            can_move_to_bottom: true,
        }),
        saved_lists_exist,
    )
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
    assert_eq!(expected_labels(&CurrentView::Songs, false, false).len(), 10);
    assert_eq!(
        expected_labels(&CurrentView::Artists, false, false),
        ["Open", "Play artist", "Sort", "Reload"]
    );
    assert_eq!(
        expected_labels(&CurrentView::Playlists, false, false),
        ["Open", "Play list", "Sort", "Reload"]
    );
    assert_eq!(
        expected_labels(&CurrentView::Albums, false, false),
        ["Open", "Play album", "Sort", "Reload"]
    );
    for view in [CurrentView::AllAlbums, CurrentView::RecentlyAdded] {
        assert_eq!(
            expected_labels(&view, false, false),
            ["Open", "Play album", "Sort", "Reload"],
            "{view:?}"
        );
    }
    // With saved lists the album levels insert the append row directly after
    // Play album; without them that row is absent.
    for view in [
        CurrentView::Albums,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
    ] {
        assert_eq!(
            expected_labels(&view, false, true),
            ["Open", "Play album", "Add album to list", "Sort", "Reload"],
            "{view:?}"
        );
    }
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
fn a_selected_saved_playlist_draws_its_list_rows() {
    let renderer = layout_capture::headless_renderer();
    let labels = expected_labels(&CurrentView::Playlists, true, false);
    assert_eq!(
        labels,
        [
            "Open",
            "Play list",
            "Add list to list",
            "Rename list",
            "Move list up",
            "Move list down",
            "Move list to top",
            "Move list to bottom",
            "Delete list",
            "Sort",
            "Reload",
        ]
    );

    let mut element = context_element(&CurrentView::Playlists, true, false);
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let texts: Vec<&str> = capture.texts().collect();
    for label in [
        "Rename list",
        "Move list up",
        "Move list down",
        "Move list to top",
        "Move list to bottom",
        "Delete list",
    ] {
        assert_eq!(
            texts.iter().filter(|text| **text == label).count(),
            1,
            "the saved-list menu must draw {label} exactly once: {texts:?}"
        );
    }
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
    for label in [
        "Move list up",
        "Move list down",
        "Move list to top",
        "Move list to bottom",
    ] {
        assert!(
            !capture.texts().any(|text| text == label),
            "a library playlist row must draw no {label} row"
        );
    }
}

#[test]
fn move_rows_draw_only_for_a_side_with_a_stored_neighbour() {
    let renderer = layout_capture::headless_renderer();
    let saved_list = |can_move_up: bool, can_move_down: bool| {
        Some(SavedListActions {
            can_move_up,
            can_move_down,
            can_move_to_top: false,
            can_move_to_bottom: false,
        })
    };
    for (can_move_up, can_move_down, expected) in [
        (
            false,
            true,
            &[
                "Open",
                "Play list",
                "Add list to list",
                "Rename list",
                "Move list down",
                "Delete list",
                "Sort",
                "Reload",
            ][..],
        ),
        (
            true,
            false,
            &[
                "Open",
                "Play list",
                "Add list to list",
                "Rename list",
                "Move list up",
                "Delete list",
                "Sort",
                "Reload",
            ][..],
        ),
        (
            false,
            false,
            &[
                "Open",
                "Play list",
                "Add list to list",
                "Rename list",
                "Delete list",
                "Sort",
                "Reload",
            ][..],
        ),
    ] {
        let labels = expected_labels_with_actions(
            &CurrentView::Playlists,
            saved_list(can_move_up, can_move_down),
            false,
        );
        assert_eq!(labels, expected);
        let mut element = context_element_with_actions(
            &CurrentView::Playlists,
            saved_list(can_move_up, can_move_down),
            false,
        );
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let texts: Vec<&str> = capture.texts().collect();
        for label in ["Move list up", "Move list down"] {
            let drawn = texts.iter().filter(|text| **text == label).count();
            let wanted = expected.contains(&label) as usize;
            assert_eq!(
                drawn, wanted,
                "{label} must be drawn {wanted} time(s) with up={can_move_up}, down={can_move_down}: {texts:?}"
            );
        }
    }
}

#[test]
fn row_move_rows_draw_between_add_to_list_and_sort_and_fit_the_window() {
    let renderer = layout_capture::headless_renderer();
    let all_row_moves = RowMoveActions {
        can_move_up: true,
        can_move_down: true,
        can_move_to_top: true,
        can_move_to_bottom: true,
    };
    let move_labels = [
        "Move row up",
        "Move row down",
        "Move row to top",
        "Move row to bottom",
    ];
    for view in [
        CurrentView::Songs,
        CurrentView::Artists,
        CurrentView::Albums,
        CurrentView::AllSongs,
        CurrentView::Playlists,
        CurrentView::Genres,
        CurrentView::Years,
        CurrentView::Composers,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
        CurrentView::RecentlyPlayed,
    ] {
        let labels: Vec<&'static str> =
            context_rows_for(&view, None, true, false, Some(all_row_moves))
                .into_iter()
                .map(|row| row.label)
                .collect();
        let first_move = labels
            .iter()
            .position(|label| move_labels.contains(label))
            .unwrap_or_else(|| panic!("{view:?} must draw the row moves: {labels:?}"));
        assert_eq!(
            labels[first_move..first_move + move_labels.len()].to_vec(),
            move_labels,
            "{view:?} must draw the four row moves in order: {labels:?}"
        );
        let sort = labels
            .iter()
            .position(|label| *label == "Sort")
            .unwrap_or_else(|| panic!("{view:?} must draw Sort"));
        assert_eq!(first_move + move_labels.len(), sort, "{view:?}");
        if let Some(add) = labels.iter().position(|label| *label == "Add to list") {
            assert_eq!(
                labels.get(add + 1),
                Some(&"Add all to list"),
                "{view:?} must draw Add all to list directly after Add to list: {labels:?}"
            );
            assert_eq!(add + 2, first_move, "{view:?}");
        }

        let mut element = super::super::view_browse_context_overlay(
            fill_base(),
            &view,
            None,
            true,
            false,
            Some(all_row_moves),
        );
        let capture = layout_capture::capture_text_in_window(&mut element, &renderer);
        assert_eq!(capture.size(), iced::Size::new(1024.0, 768.0));
        for label in labels.iter().copied().chain(["Close"]) {
            let bounds = capture.find(label);
            assert!(
                bounds.y >= 0.0 && bounds.height > 0.0 && bounds.y + bounds.height <= 768.0,
                "{view:?}'s {label:?} must draw inside the 1024×768 window: {bounds:?}"
            );
        }
    }
}

#[test]
fn context_rows_publish_their_action_and_close_from_close_and_backdrop() {
    let mut renderer = layout_capture::headless_renderer();
    for row in context_rows_for(&CurrentView::Songs, None, false, false, None) {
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
        assert_eq!(
            labels.get(save + 2),
            Some(&"Add all to list"),
            "{view:?} must draw Add all to list directly after Add to list: {labels:?}"
        );
        let mut element = context_element(&view, false, true);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let texts: Vec<&str> = capture.texts().collect();
        assert_eq!(
            texts.iter().filter(|text| **text == "Add to list").count(),
            1,
            "{view:?} must draw Add to list exactly once: {texts:?}"
        );
        assert_eq!(
            texts
                .iter()
                .filter(|text| **text == "Add all to list")
                .count(),
            1,
            "{view:?} must draw Add all to list exactly once: {texts:?}"
        );

        // With no saved lists the append row is absent, so the menu never
        // offers an append with nowhere to go.
        let mut element = context_element(&view, false, false);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        assert!(
            !capture.texts().any(|text| text == "Add to list"),
            "{view:?} must draw no Add to list row without saved lists"
        );
        assert!(
            !capture.texts().any(|text| text == "Add all to list"),
            "{view:?} must draw no Add all to list row without saved lists"
        );
    }

    // The album levels draw `Add album to list` directly after Play album only
    // while saved lists exist, since with none there is nowhere to append.
    for view in [
        CurrentView::Albums,
        CurrentView::AllAlbums,
        CurrentView::RecentlyAdded,
    ] {
        let labels = expected_labels(&view, false, true);
        let play = labels
            .iter()
            .position(|label| *label == "Play album")
            .unwrap_or_else(|| panic!("{view:?} must draw Play album"));
        assert_eq!(
            labels.get(play + 1),
            Some(&"Add album to list"),
            "{view:?} must draw Add album to list directly after Play album: {labels:?}"
        );
        let mut element = context_element(&view, false, true);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        assert_eq!(
            capture
                .texts()
                .filter(|text| *text == "Add album to list")
                .count(),
            1,
            "{view:?} must draw Add album to list exactly once"
        );
        let mut element = context_element(&view, false, false);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        assert!(
            !capture.texts().any(|text| text == "Add album to list"),
            "{view:?} must draw no Add album to list row without saved lists"
        );
    }

    // Every other level offers no song-level append row even when saved lists
    // exist.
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
        assert!(
            !capture.texts().any(|text| text == "Add all to list"),
            "{view:?} must draw no Add all to list row"
        );
    }

    // No non-album level draws the album append row even with saved lists.
    for view in [
        CurrentView::Artists,
        CurrentView::Playlists,
        CurrentView::Genres,
        CurrentView::Years,
        CurrentView::Composers,
    ] {
        let mut element = context_element(&view, false, true);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        assert!(
            !capture.texts().any(|text| text == "Add album to list"),
            "{view:?} must draw no Add album to list row"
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
            super::super::view_browse_context_overlay(fill_base(), &view, None, false, true, None);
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
            super::super::view_browse_context_overlay(fill_base(), &view, None, false, true, None);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        assert!(
            !capture.texts().any(|text| text == "Cancel play next"),
            "{view:?} must draw no Cancel play next row"
        );
    }
}
