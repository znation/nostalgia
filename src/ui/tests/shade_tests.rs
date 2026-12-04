use super::*;

// The Home, End, Page Up, and Page Down keys all target the stable
// `BROWSE_LIST_ID` (pinned by the message tests in `src/ui/shortcuts/tests.rs`),
// but shade mode builds
// no browse list. This lays out the real root view in both modes and records
// every scrollable's id: the normal tree carries the browse target and the
// shaded tree carries none, so the same key press has nothing to move.
#[test]
fn shade_mode_builds_no_browse_scroll_target() {
    use iced::advanced::widget::Id;

    let (mut player, _state) = test_player();
    let browse_target = Some(Id::new(BROWSE_LIST_ID));
    assert!(
        root_scrollable_ids(&player).contains(&browse_target),
        "the open library must build the browse scroll target"
    );

    player.shaded = true;
    let shaded = root_scrollable_ids(&player);
    assert!(
        !shaded.contains(&browse_target),
        "shade mode must build no browse scroll target: {shaded:?}"
    );
}

#[test]
fn view_constructs_when_the_window_is_shaded() {
    let (mut player, _state) = test_player();
    player.shaded = true;

    // The rolled-up frame builds only the title bar, so it must not panic
    // over either the pre-load empty buffers or the loaded browse lists.
    construct_view_in_every_browse_view(&mut player);

    seed_browse_lists(&mut player);
    construct_view_in_every_browse_view(&mut player);

    // An About flag left set while shaded must not draw the panel: the shade
    // branch is the single shade bar whatever the flag says.
    player.about_visible = true;
    construct_view_in_every_browse_view(&mut player);
    let shaded = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = shaded.texts().collect();
    assert!(
        !texts.contains(&"ABOUT NOSTALGIA"),
        "shade mode must never draw the About panel: {texts:?}"
    );

    // The same holds for a File info flag left set while shaded.
    player.about_visible = false;
    player.file_info_visible = true;
    player
        .known_tracks
        .insert("song-1".to_string(), known_track("Opening", "", ""));
    _state.blocking_lock().current_track = Some("song-1".to_string());
    let shaded = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = shaded.texts().collect();
    assert!(
        !texts.contains(&"FILE INFO"),
        "shade mode must never draw the File info panel: {texts:?}"
    );

    // And for a Jump to time flag left set while shaded.
    player.file_info_visible = false;
    player.jump_time_visible = true;
    player.playback_duration = Some(std::time::Duration::from_secs(30));
    let shaded = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = shaded.texts().collect();
    assert!(
        !texts.contains(&"JUMP TO TIME"),
        "shade mode must never draw the Jump to time panel: {texts:?}"
    );
}

// `TITLE_BAR_HEIGHT` is the title bar row alone, and the rolled-up window is
// that same 12px row framed by the root view's two 1px window-edge rings:
// `views::SHADED_HEIGHT` owns the sum, and both the shaded root view and
// `resize_to_shade` read it. The shade tests above never read the value —
// they pass a stale literal only as a measurement argument — so a zero or
// oversized band could leave the rolled-up window blank or push the bar's
// controls out of view while every test stayed green. Pin the user-visible
// row height.
#[test]
fn title_bar_height_pins_the_shade_strip() {
    assert_eq!(views::TITLE_BAR_HEIGHT, 12.0);
    assert_eq!(views::SHADED_HEIGHT, 14.0);
}

// `resize_to_shade` sends `shade_target_size` to the window; pin the target
// itself, because the `Task` it returns is opaque and the shade tests above
// only see that some work was scheduled. A title-bar-only target would still
// schedule work while cutting the compact strip off below the window.
#[test]
fn shade_target_size_is_the_title_bar_plus_the_strip() {
    let target = handlers::window::shade_target_size(800.0);
    assert_eq!(target, iced::Size::new(800.0, views::SHADED_HEIGHT));
    assert_ne!(target.height, views::TITLE_BAR_HEIGHT);
}

// In shade mode the root view is the title bar over the compact strip, so the
// whole laid-out tree must resolve to `SHADED_HEIGHT` — the same height
// `resize_to_shade` gives the window. A title-bar-only tree would leave the
// controls cut off below the resized window and fail here.
#[test]
fn shaded_root_view_is_the_title_bar_plus_the_strip() {
    let (mut player, _state) = test_player();
    player.shaded = true;

    let capture = captured_root_view_text_bounds(&player);
    assert_eq!(capture.size().height, views::SHADED_HEIGHT);
}

// The rolled-up strip's seek slider previews through the readout the root
// view already derives from the player: a held drag shows its target there,
// over the preview's own length, so scrubbing works with the LCD hidden.
#[test]
fn shade_root_readout_previews_the_seek_drag() {
    let (mut player, _current_track) = play_song_1_then_browse_to_album_2();
    player.shaded = true;
    player.playback_position = Some(Duration::from_secs(45));
    player.playback_duration = Some(Duration::from_secs(180));

    // The shaded root must actually lay out the strip's seek control, not just
    // read the player's preview position: without this the readout assertions
    // below would also pass in a build with no shade seek slider at all.
    let seek = captured_root_view_container(&player, views::MINI_SEEK_ID)
        .expect("the shaded strip's seek slider must be laid out");
    let volume = captured_root_view_volume_slider(&player)
        .expect("the shaded strip's volume slider must be laid out");
    let before = captured_root_view_text_bounds(&player);
    let readout = before.find("00:45/3:30");
    assert!(
        readout.x + readout.width <= seek.x + 0.5,
        "the seek slider must follow the shaded readout: {readout:?} then {seek:?}"
    );
    assert!(
        seek.x + seek.width <= volume.x + 0.5,
        "the seek slider must precede the volume slider: {seek:?} then {volume:?}"
    );

    let _ = update(&mut player, Message::SeekPreviewChanged(12.0));
    let after = captured_root_view_text_bounds(&player);
    assert!(
        after.texts().any(|text| text == "00:12/3:30"),
        "the shaded readout must preview the held seek drag: {:?}",
        after.fragments()
    );
    assert!(
        !after.texts().any(|text| text == "00:45/3:30"),
        "the backend position must give way to the drag preview: {:?}",
        after.fragments()
    );
    assert_eq!(after.size().height, views::SHADED_HEIGHT);

    // Normal mode's library footer shares the compact row but never the seek
    // slider, so the same position and length must not lay one out there.
    player.shaded = false;
    assert!(
        captured_root_view_container(&player, views::MINI_SEEK_ID).is_none(),
        "the library footer must not gain a seek slider"
    );
}

// The strip is shade-mode-only. Both modes now draw a Previous glyph — the
// full transport row has one too — so pin where they land: in normal mode the
// first belongs to the full transport row and a second to the library footer,
// and in shade mode exactly one sits inside the strip between the title bar
// and `SHADED_HEIGHT`.
#[test]
fn shade_strip_draws_only_while_shaded() {
    let (mut player, _state) = test_player();

    let normal = captured_root_view_text_bounds(&player);
    let normal_previous: Vec<iced::Rectangle> = normal
        .fragments()
        .iter()
        .filter(|(text, _)| text == "◀◀")
        .map(|(_, bounds)| *bounds)
        .collect();
    assert_eq!(
        normal_previous.len(),
        2,
        "normal mode must draw the full transport row and the library footer: {:?}",
        normal.fragments()
    );
    assert!(
        normal_previous[0].y >= views::SHADED_HEIGHT,
        "normal mode's first Previous glyph belongs to the full transport row, not the strip: {:?}",
        normal.fragments()
    );
    assert!(
        normal_previous[1].y > normal_previous[0].y,
        "the library footer's Previous glyph must sit below the full transport row: {:?}",
        normal.fragments()
    );

    player.shaded = true;
    let shaded = captured_root_view_text_bounds(&player);
    let shaded_previous: Vec<iced::Rectangle> = shaded
        .fragments()
        .iter()
        .filter(|(text, _)| text == "◀◀")
        .map(|(_, bounds)| *bounds)
        .collect();
    assert_eq!(
        shaded_previous.len(),
        1,
        "shade mode must draw exactly the shade strip: {:?}",
        shaded.fragments()
    );
    assert!(
        shaded_previous[0].y >= 1.0 && shaded_previous[0].y < views::SHADED_HEIGHT,
        "shade mode's Previous glyph must sit on the rolled-up single shade bar: {:?}",
        shaded.fragments()
    );
}

// The section bands are part of the normal column, not the rolled-up frame:
// shade mode draws the base skin's single shade bar — the app bar's own chrome
// with the compact transport on it instead of the tape-and-label band, so the
// app name makes room for the controls, like the reference strip — and neither
// section label.
#[test]
fn shaded_root_view_draws_no_section_title_bands() {
    let (mut player, _state) = test_player();
    player.shaded = true;

    let capture = captured_root_view_text_bounds(&player);
    let texts: Vec<&str> = capture.texts().collect();
    assert!(
        texts.contains(&"M"),
        "the shaded bar must still draw the menu button: {texts:?}"
    );
    assert!(
        texts.contains(&"◀◀"),
        "the shaded bar must still draw the compact transport: {texts:?}"
    );
    assert!(
        !texts.contains(&"NOSTALGIA"),
        "the shaded bar must not draw the title tape and label: {texts:?}"
    );
    assert!(
        !texts.contains(&"NOSTALGIA EQUALIZER"),
        "shade mode must not draw the equalizer band: {texts:?}"
    );
    assert!(
        !texts.contains(&"NOSTALGIA LIBRARY"),
        "shade mode must not draw the library band: {texts:?}"
    );
}
