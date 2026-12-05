use super::super::sort_rows_for;
use super::*;

/// The Sort panel over a blank full-space base for the browse level `view`, so
/// its layout is measured against the same window limits as the root view.
fn sort_menu_element(view: &CurrentView) -> Element<'static, Message> {
    super::super::view_sort_menu_overlay(fill_base(), view)
}

/// The labels one browse level's Sort panel rows must draw.
fn expected_labels(view: &CurrentView) -> Vec<&'static str> {
    sort_rows_for(view)
        .into_iter()
        .map(|row| row.label)
        .collect()
}

#[test]
fn sort_menu_overlay_draws_the_heading_and_the_levels_rows() {
    for view in [
        CurrentView::Songs,
        CurrentView::Albums,
        CurrentView::Artists,
        CurrentView::Playlists,
    ] {
        let labels = expected_labels(&view);
        let mut element = sort_menu_element(&view);
        let capture =
            layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
        let texts: Vec<&str> = capture.texts().collect();
        for expected in ["SORT"]
            .into_iter()
            .chain(labels.iter().copied())
            .chain(["Close"])
        {
            assert!(
                texts.contains(&expected),
                "the Sort panel over {view:?} must draw {expected:?}: {texts:?}"
            );
        }
        // Every drawn row is one the handler accepts for this level, and the
        // panel draws no others: the text count is the heading, the rows, and
        // Close.
        assert_eq!(
            labels.len() + 2,
            texts.len(),
            "the Sort panel over {view:?} drew rows beyond its field list"
        );
    }
    // The levels' field lists differ, so the panel is not one fixed list.
    assert_eq!(expected_labels(&CurrentView::Songs).len(), 10);
    assert_eq!(expected_labels(&CurrentView::Albums).len(), 8);
    assert_eq!(expected_labels(&CurrentView::Artists).len(), 2);
}

#[test]
fn sort_menu_rows_publish_their_sort_and_close_from_close_and_backdrop() {
    let mut renderer = layout_capture::headless_renderer();
    for row in sort_rows_for(&CurrentView::Songs) {
        let mut element = sort_menu_element(&CurrentView::Songs);
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let point = capture.find(row.label);
        let messages = layout_capture::click_at(
            element,
            &mut renderer,
            iced::Point::new(point.center_x(), point.center_y()),
        );
        let is_row_sort = |message: &Message| {
            matches!(message, Message::SortFieldSelected(field, order)
                if *field == row.field && *order == row.order)
        };
        assert_eq!(
            1,
            messages.iter().filter(|m| is_row_sort(m)).count(),
            "a press on {} must publish one sort message: {messages:?}",
            row.label
        );
    }

    // Close and the backdrop each dismiss the panel with one ToggleSortMenu and
    // no sort, so Escape/backdrop cannot reorder the list.
    for label in ["Close", "BACKDROP"] {
        let mut element = sort_menu_element(&CurrentView::Songs);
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
                .filter(|m| matches!(m, Message::ToggleSortMenu))
                .count(),
            "{label} must publish one ToggleSortMenu: {messages:?}"
        );
        assert!(
            !messages
                .iter()
                .any(|m| matches!(m, Message::SortFieldSelected(..))),
            "{label} must not also sort: {messages:?}"
        );
    }
}
