use super::super::browse_context::HEADING;
use super::*;
use crate::ui::handlers::browse::context::context_rows_for;

/// The context menu over a blank full-space base for the browse level `view`,
/// laid out against the same window limits as the root view.
fn context_element(view: &CurrentView) -> Element<'static, Message> {
    super::super::view_browse_context_overlay(fill_base(), view)
}

/// The labels one browse level's context menu must draw: its action rows plus
/// Close.
fn expected_labels(view: &CurrentView) -> Vec<&'static str> {
    context_rows_for(view)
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
        let labels = expected_labels(&view);
        let mut element = context_element(&view);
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
    assert_eq!(expected_labels(&CurrentView::Songs).len(), 7);
    assert_eq!(expected_labels(&CurrentView::Artists).len(), 3);
    assert_eq!(expected_labels(&CurrentView::Albums).len(), 3);
    // The flat song lists offer File info but keep the browse buttons'
    // restriction: their Remove, Clear, and Save list buttons do not appear
    // there either.
    assert_eq!(expected_labels(&CurrentView::AllSongs).len(), 4);
    assert_eq!(expected_labels(&CurrentView::RecentlyPlayed).len(), 4);
}

#[test]
fn context_rows_publish_their_action_and_close_from_close_and_backdrop() {
    let mut renderer = layout_capture::headless_renderer();
    for row in context_rows_for(&CurrentView::Songs) {
        let mut element = context_element(&CurrentView::Songs);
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
        let mut element = context_element(&CurrentView::Songs);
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
