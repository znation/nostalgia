//! The Jump to File overlay: its filter, its rows, and the messages each
//! control publishes.

use std::rc::Rc;

use super::super::jump_file::{
    JUMP_FILE_LIST_HEIGHT, MatchCache, filter_run_count, jump_file_matches, label_build_count,
    lowercase_title_run_count, match_list_build_count, match_row_build_count, title_check_count,
};
use super::super::{
    JUMP_FILE_LIST_PADDING, JUMP_FILE_PAGE_ROWS, JUMP_FILE_ROW_HEIGHT, JUMP_FILE_ROW_SPACING,
    jump_file_highlighted, jump_file_row_label, jump_file_row_style, view_jump_file_overlay,
};
use super::*;

fn overlay<'a>(
    query: &'a str,
    titles: &'a [String],
    epoch: u64,
    selected: Option<usize>,
) -> Element<'a, Message> {
    let base: Element<'a, Message> = fill_base();
    view_jump_file_overlay(base, query, titles, epoch, selected, None, None)
}

fn press_label(query: &str, titles: &[String], epoch: u64, label: &str) -> Vec<Message> {
    let mut element = overlay(query, titles, epoch, None);
    let mut renderer = layout_capture::headless_renderer();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let bounds = capture.find(label);
    layout_capture::click_at(
        element,
        &mut renderer,
        iced::Point::new(bounds.center_x(), bounds.center_y()),
    )
}

#[test]
fn matches_blank_all_case_insensitive_trimmed_in_order() {
    let titles = vec![
        "Opening".to_string(),
        "Middle".to_string(),
        "Closing".to_string(),
    ];
    assert_eq!(jump_file_matches(&titles, ""), vec![0, 1, 2]);
    assert_eq!(jump_file_matches(&titles, "  "), vec![0, 1, 2]);
    assert_eq!(jump_file_matches(&titles, " MID "), vec![1]);
    assert_eq!(jump_file_matches(&titles, "ing"), vec![0, 2]);
    assert_eq!(jump_file_matches(&titles, "zzz"), Vec::<usize>::new());
}

#[test]
fn matches_every_whitespace_separated_word_in_any_order() {
    let titles = vec![
        "The Sample Band - One".to_string(),
        "The Sample Band - Two".to_string(),
        "Other Act - Two Step".to_string(),
    ];
    assert_eq!(jump_file_matches(&titles, "band two"), vec![1]);
    assert_eq!(jump_file_matches(&titles, "two band"), vec![1]);
    assert_eq!(jump_file_matches(&titles, "TWO"), vec![1, 2]);
    assert_eq!(jump_file_matches(&titles, "two  step"), vec![2]);
    assert_eq!(jump_file_matches(&titles, "two\tstep"), vec![2]);
    assert_eq!(jump_file_matches(&titles, "band zzz"), Vec::<usize>::new());
    assert_eq!(jump_file_matches(&titles, "- two"), vec![1, 2]);
}

#[test]
fn jump_file_page_step_fits_the_visible_list() {
    let page_height = JUMP_FILE_PAGE_ROWS as f32 * JUMP_FILE_ROW_HEIGHT
        + (JUMP_FILE_PAGE_ROWS as f32 - 1.0) * JUMP_FILE_ROW_SPACING
        + 2.0 * JUMP_FILE_LIST_PADDING;
    assert!(
        page_height <= JUMP_FILE_LIST_HEIGHT,
        "a page of {JUMP_FILE_PAGE_ROWS} rows must fit the {JUMP_FILE_LIST_HEIGHT}px list, but it needs {page_height}px"
    );
    let with_one_more_row = page_height + JUMP_FILE_ROW_HEIGHT + JUMP_FILE_ROW_SPACING;
    assert!(
        with_one_more_row > JUMP_FILE_LIST_HEIGHT,
        "one more row must overflow the {JUMP_FILE_LIST_HEIGHT}px list, but {with_one_more_row}px would fit"
    );
}

#[test]
fn jump_file_row_label_numbers_the_showing_list_position() {
    assert_eq!(jump_file_row_label(0, "Opening"), "1. Opening");
    assert_eq!(jump_file_row_label(1, "Middle"), "2. Middle");
    assert_eq!(jump_file_row_label(9, "Closing"), "10. Closing");
    // A title that already carries a number gains exactly one new prefix.
    assert_eq!(jump_file_row_label(1, "2. Middle"), "2. 2. Middle");
}

#[test]
fn jump_file_highlighted_prefers_a_selected_match_and_falls_back_to_first() {
    let matches = [2, 5, 9];
    assert_eq!(jump_file_highlighted(&matches, Some(5)), Some(5));
    assert_eq!(jump_file_highlighted(&matches, None), Some(2));
    // A selection that outlived a filter change falls back to the first match.
    assert_eq!(jump_file_highlighted(&matches, Some(7)), Some(2));
    assert_eq!(jump_file_highlighted(&[], Some(5)), None);
    assert_eq!(jump_file_highlighted(&[], None), None);
}

#[test]
fn jump_file_row_style_highlights_only_the_highlighted_row() {
    use iced::widget::button::Status;

    let default = jump_file_row_style(true, Status::Active);
    assert_eq!(
        default.background,
        Some(iced::Background::Color(theme::row_highlight()))
    );
    assert_eq!(default.text_color, theme::playing_row_text());

    let plain = jump_file_row_style(false, Status::Active);
    assert_eq!(plain.background, None);
    assert_eq!(plain.text_color, theme::lcd_green());

    let hovered = jump_file_row_style(false, Status::Hovered);
    assert_eq!(
        hovered.background,
        style::playlist_row_style(Status::Hovered).background
    );
}

#[test]
fn overlay_draws_the_heading_matching_rows_and_buttons() {
    let titles = vec![
        "Opening".to_string(),
        "Middle".to_string(),
        "Closing".to_string(),
    ];
    let mut element = overlay("mid", &titles, 7, None);
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    for expected in ["JUMP TO FILE", "2. Middle", "Jump", "Close"] {
        assert!(
            texts.contains(&expected),
            "the Jump to File overlay must draw {expected:?}: {texts:?}"
        );
    }
    for omitted in ["1. Opening", "3. Closing"] {
        assert!(
            !texts.contains(&omitted),
            "the filter must omit {omitted:?}: {texts:?}"
        );
    }
}

#[test]
fn the_match_list_reuses_its_rows_until_the_filter_or_highlight_changes() {
    let titles = vec![
        "Opening".to_string(),
        "Middle".to_string(),
        "Closing".to_string(),
    ];
    let before = match_list_build_count();
    let first = overlay("", &titles, 7, None);
    let mut tree = Tree::new(first.as_widget());
    assert_eq!(
        match_list_build_count() - before,
        1,
        "the first view builds the match list once"
    );

    let same = overlay("", &titles, 7, None);
    tree.diff(same.as_widget());
    assert_eq!(
        match_list_build_count() - before,
        1,
        "an unchanged filter and highlight reuses the built rows"
    );

    let filtered = overlay("ing", &titles, 7, None);
    tree.diff(filtered.as_widget());
    assert_eq!(
        match_list_build_count() - before,
        2,
        "a changed query rebuilds the list"
    );

    let highlighted = overlay("ing", &titles, 7, Some(2));
    tree.diff(highlighted.as_widget());
    assert_eq!(
        match_list_build_count() - before,
        3,
        "a moved highlight rebuilds the list"
    );

    let reloaded = overlay("ing", &titles, 8, Some(2));
    tree.diff(reloaded.as_widget());
    assert_eq!(
        match_list_build_count() - before,
        4,
        "a new list epoch rebuilds the list"
    );

    // The title count is in the key so a list that changes length without
    // bumping its epoch still rebuilds: `BrowseList::clear`/`fail` empty the
    // titles that way, and the `No songs` wording depends on the rebuilt rows.
    let shortened = overlay("ing", &titles[..2], 8, Some(2));
    tree.diff(shortened.as_widget());
    assert_eq!(
        match_list_build_count() - before,
        5,
        "a changed title count rebuilds the list at an unchanged epoch"
    );
}

// Moving the highlight changes the style of only the row it leaves and the
// row it lands on. Each match row is cached by its own key, so a move must not
// rebuild the rest of a long match list.
#[test]
fn a_moved_highlight_rebuilds_only_the_rows_whose_highlight_changed() {
    let titles: Vec<String> = (0..100).map(|index| format!("Track {index}")).collect();
    let before = match_row_build_count();
    let first = overlay("", &titles, 7, None);
    let mut tree = Tree::new(first.as_widget());
    assert_eq!(
        match_row_build_count() - before,
        100,
        "the first view builds one row per match"
    );

    let same = overlay("", &titles, 7, None);
    tree.diff(same.as_widget());
    assert_eq!(
        match_row_build_count() - before,
        100,
        "an unchanged highlight reuses every row"
    );

    // With no explicit selection the first match draws highlighted. Moving
    // the highlight to the last row changes only those two rows.
    let moved = overlay("", &titles, 7, Some(99));
    tree.diff(moved.as_widget());
    assert_eq!(
        match_row_build_count() - before,
        102,
        "a moved highlight rebuilds only the row it left and the row it landed on"
    );
}

#[test]
fn a_shared_highlight_reuses_every_row_on_a_highlight_move() {
    let titles: Vec<String> = (0..100).map(|index| format!("Track {index}")).collect();
    let mut cache = MatchCache::default();
    let _ = cache.matches(&CurrentView::Songs, &titles, 7, "");
    let cell = cache.highlight_cell();
    let before_list = match_list_build_count();
    let before_rows = match_row_build_count();

    let first = view_jump_file_overlay(
        fill_base(),
        "",
        &titles,
        7,
        None,
        cache.current(&CurrentView::Songs, titles.len(), 7, ""),
        Some(Rc::clone(&cell)),
    );
    let mut tree = Tree::new(first.as_widget());
    assert_eq!(
        match_row_build_count() - before_rows,
        100,
        "the first view builds one row per match"
    );
    assert_eq!(
        cell.get(),
        Some(0),
        "no selection highlights the first match"
    );

    let moved = view_jump_file_overlay(
        fill_base(),
        "",
        &titles,
        7,
        Some(99),
        cache.current(&CurrentView::Songs, titles.len(), 7, ""),
        Some(Rc::clone(&cell)),
    );
    tree.diff(moved.as_widget());
    assert_eq!(
        match_list_build_count() - before_list,
        1,
        "a shared highlight keeps the built match list"
    );
    assert_eq!(
        match_row_build_count() - before_rows,
        100,
        "a shared highlight rebuilds no match row"
    );
    assert_eq!(
        cell.get(),
        Some(99),
        "the shared cell follows the selection"
    );
}

#[test]
fn overlay_highlights_the_selected_row() {
    let titles = vec![
        "Opening".to_string(),
        "Middle".to_string(),
        "Closing".to_string(),
    ];
    let mut element = overlay("", &titles, 7, Some(2));
    let mut renderer = layout_capture::headless_renderer();
    let (capture, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);
    // The highlighted row draws the selection's white text; a plain row keeps
    // the LCD green, whose red channel stays low.
    let selected_red = pixels.max_red_in(capture.find("3. Closing"));
    let plain_red = pixels.max_red_in(capture.find("1. Opening"));
    assert!(
        selected_red > plain_red,
        "the selected row must draw the white selection text (selected red {selected_red}, plain red {plain_red})"
    );
}

#[test]
fn a_shared_highlight_highlights_the_selected_row() {
    let titles = vec![
        "Opening".to_string(),
        "Middle".to_string(),
        "Closing".to_string(),
    ];
    let cell = Rc::new(std::cell::Cell::new(None));
    let mut element = view_jump_file_overlay(
        fill_base(),
        "",
        &titles,
        7,
        Some(2),
        None,
        Some(Rc::clone(&cell)),
    );
    let mut renderer = layout_capture::headless_renderer();
    let (capture, pixels) =
        layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark);
    assert_eq!(cell.get(), Some(2));
    let selected_red = pixels.max_red_in(capture.find("3. Closing"));
    let plain_red = pixels.max_red_in(capture.find("1. Opening"));
    assert!(
        selected_red > plain_red,
        "the shared-cell row must draw the white selection text (selected red {selected_red}, plain red {plain_red})"
    );
}

#[test]
fn row_and_buttons_publish_their_messages() {
    let titles = vec![
        "Opening".to_string(),
        "Middle".to_string(),
        "Closing".to_string(),
    ];
    assert!(matches!(
        press_label("mid", &titles, 7, "2. Middle").as_slice(),
        [Message::JumpFileRowSelected { epoch: 7, index: 1 }]
    ));
    assert!(matches!(
        press_label("mid", &titles, 7, "Jump").as_slice(),
        [Message::JumpFileSubmitted]
    ));
    assert!(matches!(
        press_label("mid", &titles, 7, "Enqueue").as_slice(),
        [Message::JumpFileEnqueued]
    ));
    assert!(matches!(
        press_label("mid", &titles, 7, "Close").as_slice(),
        [Message::ToggleJumpFile]
    ));

    let mut element = overlay("mid", &titles, 7, None);
    let mut renderer = layout_capture::headless_renderer();
    let capture = layout_capture::capture_text(&mut element, &renderer);
    let backdrop = iced::Point::new(2.0, capture.size().height - 2.0);
    assert!(matches!(
        layout_capture::click_at(element, &mut renderer, backdrop).as_slice(),
        [Message::ToggleJumpFile]
    ));
}

#[test]
fn empty_and_no_match_lists_have_their_own_wording() {
    let empty: Vec<String> = Vec::new();
    let mut element = overlay("", &empty, 0, None);
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(texts.contains(&"No songs"), "{texts:?}");
    assert!(!texts.contains(&"No matching songs"), "{texts:?}");

    let titles = vec!["Opening".to_string()];
    let mut element = overlay("zzz", &titles, 0, None);
    let capture = layout_capture::capture_text(&mut element, &layout_capture::headless_renderer());
    let texts: Vec<&str> = capture.texts().collect();
    assert!(texts.contains(&"No matching songs"), "{texts:?}");
    assert!(!texts.contains(&"Opening"), "{texts:?}");
}

// A highlight move must reuse the player's filtered match list instead of
// rescanning every title. The view is handed that cache when it is current
// for this list revision and query, and filters itself when it is not.
#[test]
fn extending_a_query_filters_only_the_previous_matches() {
    use crate::ui::CurrentView;

    let titles: Vec<String> = ["Opening", "Middle", "Closing", "Ending"]
        .iter()
        .map(|title| title.to_string())
        .collect();
    let mut cache = MatchCache::default();
    assert_eq!(
        cache.matches(&CurrentView::Songs, &titles, 3, "ing"),
        &[0, 2, 3],
        "the first query matches the three titles containing ing"
    );

    let before = title_check_count();
    assert_eq!(
        cache.matches(&CurrentView::Songs, &titles, 3, "ing c"),
        &[2],
        "only Closing contains both ing and c"
    );
    assert_eq!(
        title_check_count() - before,
        3,
        "an extended query checks only the three previous matches"
    );

    let before = title_check_count();
    assert_eq!(
        cache.matches(&CurrentView::Songs, &titles, 3, "ing"),
        &[0, 2, 3],
        "the shortened query matches the three titles containing ing"
    );
    assert_eq!(
        title_check_count() - before,
        4,
        "a shortened query checks every title again"
    );
}

#[test]
fn a_current_match_cache_saves_the_view_from_filtering_again() {
    use crate::ui::CurrentView;

    let titles: Vec<String> = ["Opening", "Middle", "Closing"]
        .iter()
        .map(|title| title.to_string())
        .collect();
    let mut cache = MatchCache::default();

    let before = filter_run_count();
    assert_eq!(
        cache.matches(&CurrentView::Songs, &titles, 7, "ing"),
        &[0, 2]
    );
    assert_eq!(
        filter_run_count() - before,
        1,
        "the first refresh filters the titles once"
    );

    let cached = cache.current(&CurrentView::Songs, titles.len(), 7, "ing");
    assert!(
        cached.is_some(),
        "an unchanged list revision and query keeps the cached matches"
    );

    let labels_before = label_build_count();
    let element = view_jump_file_overlay(fill_base(), "ing", &titles, 7, None, cached, None);
    let _tree = Tree::new(element.as_widget());
    assert_eq!(
        filter_run_count() - before,
        1,
        "a view handed the current matches reuses them instead of filtering"
    );
    assert_eq!(
        label_build_count() - labels_before,
        0,
        "a view handed the current labels does not format them again"
    );

    let unfiltered = view_jump_file_overlay(fill_base(), "ing", &titles, 7, None, None, None);
    let _tree = Tree::new(unfiltered.as_widget());
    assert_eq!(
        filter_run_count() - before,
        2,
        "a view with no current matches filters itself"
    );
    assert_eq!(
        label_build_count() - labels_before,
        2,
        "a view with no current labels formats one per match"
    );

    assert_eq!(
        cache.current(&CurrentView::AllSongs, titles.len(), 7, "ing"),
        None,
        "another list with the same epoch and query is not the cache"
    );
    assert_eq!(
        cache.current(&CurrentView::Songs, titles.len() + 1, 7, "ing"),
        None,
        "a changed title count is not the cache"
    );
    assert_eq!(
        cache.current(&CurrentView::Songs, titles.len(), 7, "mid"),
        None,
        "a changed query is not the cache"
    );
}

#[test]
fn a_typed_query_reuses_the_lowercased_titles_until_the_list_revision_changes() {
    use crate::ui::CurrentView;

    let titles: Vec<String> = ["Opening", "Middle", "Closing"]
        .iter()
        .map(|title| title.to_string())
        .collect();
    let mut cache = MatchCache::default();

    let before = lowercase_title_run_count();
    assert_eq!(
        cache.matches(&CurrentView::Songs, &titles, 7, "ing"),
        &[0, 2]
    );
    assert_eq!(
        lowercase_title_run_count() - before,
        titles.len(),
        "the first filter lowercases each title once"
    );

    let before = lowercase_title_run_count();
    assert_eq!(
        cache.matches(&CurrentView::Songs, &titles, 7, "ing c"),
        &[2]
    );
    assert_eq!(
        lowercase_title_run_count() - before,
        0,
        "typing on reuses the revision's lowercased titles"
    );

    let before = lowercase_title_run_count();
    assert_eq!(
        cache.matches(&CurrentView::Songs, &titles, 8, "ing"),
        &[0, 2]
    );
    assert_eq!(
        lowercase_title_run_count() - before,
        titles.len(),
        "a new list revision lowercases its titles once"
    );
}

#[test]
fn releasing_the_lowercased_titles_makes_the_next_query_build_them_again() {
    use crate::ui::CurrentView;

    let titles: Vec<String> = ["Opening", "Middle", "Closing"]
        .iter()
        .map(|title| title.to_string())
        .collect();
    let mut cache = MatchCache::default();
    assert_eq!(
        cache.matches(&CurrentView::Songs, &titles, 7, "ing"),
        &[0, 2]
    );

    cache.release_titles();
    let before = lowercase_title_run_count();
    assert_eq!(
        cache.matches(&CurrentView::Songs, &titles, 7, "ing c"),
        &[2]
    );
    assert_eq!(
        lowercase_title_run_count() - before,
        titles.len(),
        "a released copy is rebuilt once for the next query"
    );
}

#[test]
fn a_blank_query_matches_every_title_without_lowercasing_any() {
    use crate::ui::CurrentView;

    let titles: Vec<String> = ["Opening", "Middle", "Closing"]
        .iter()
        .map(|title| title.to_string())
        .collect();
    let mut cache = MatchCache::default();

    let before = lowercase_title_run_count();
    assert_eq!(
        cache.matches(&CurrentView::Songs, &titles, 4, ""),
        &[0, 1, 2]
    );
    assert_eq!(
        lowercase_title_run_count() - before,
        0,
        "a blank query needs no lowercased title"
    );
}
