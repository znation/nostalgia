use super::*;

// The channel label mapping follows the reported channel count: one channel
// is mono, and any other count is stereo.
#[test]
fn channel_mode_label_names_the_reported_channels() {
    assert_eq!(channel_mode_label(1), "MONO");
    assert_eq!(channel_mode_label(2), "STEREO");
    assert_eq!(channel_mode_label(0), "STEREO");
}

// The status row lights only the reported channel mode: stereo lights
// `STEREO` and dims `MONO`, mono does the reverse, and no reported format
// leaves both labels dim. The exact palette values are pinned here too, so a
// recolored dim green is caught rather than shipped.
#[test]
fn channel_label_color_lights_only_the_reported_mode() {
    assert_eq!(channel_label_color(Some(2), "STEREO"), theme::lcd_green());
    assert_eq!(channel_label_color(Some(2), "MONO"), theme::lcd_green_dim());
    assert_eq!(channel_label_color(Some(1), "MONO"), theme::lcd_green());
    assert_eq!(
        channel_label_color(Some(1), "STEREO"),
        theme::lcd_green_dim()
    );
    assert_eq!(channel_label_color(None, "MONO"), theme::lcd_green_dim());
    assert_eq!(channel_label_color(None, "STEREO"), theme::lcd_green_dim());
    assert_eq!(theme::lcd_green(), iced::Color::from_rgb8(0, 198, 0));
    assert_eq!(
        theme::lcd_green_dim(),
        iced::Color::from_rgb(0.0, 0.35, 0.0)
    );
}

/// Lays the LCD status row out with the headless tiny-skia renderer and returns
/// the text fragments it draws, the RGBA pixels it paints, and its height.
fn captured_status_row(
    format: Option<PlaybackFormat>,
) -> (layout_capture::TextCapture, layout_capture::PixelCapture) {
    let mut renderer = layout_capture::headless_renderer();
    let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
        now_playing_status_row(format).into();
    layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark)
}

// The status row lays out in the mockup's two ends: the bitrate/sample-rate
// prefix at the left edge and both channel labels at the right. It lights only
// the reported channel mode by drawing it brighter green than the other label,
// so a row that drew both labels lit would fail here even though its text
// still matched. With no reported format both labels stay dim, and the row
// keeps its fixed height either way so the bar does not jump when a preview
// loads.
#[test]
fn now_playing_status_row_lights_the_reported_channel_mode() {
    let (capture, pixels) = captured_status_row(Some(PlaybackFormat {
        sample_rate_hz: 44_100,
        channels: 2,
        bitrate_kbps: Some(256),
    }));
    assert_eq!(
        capture.texts().collect::<Vec<_>>(),
        vec!["256 KBPS  44 KHZ", "MONO", "STEREO"]
    );
    let prefix = capture.find("256 KBPS  44 KHZ");
    let mono = capture.find("MONO");
    let stereo = capture.find("STEREO");
    assert!(
        prefix.x < 10.0,
        "the prefix must sit at the row's left edge: {prefix:?}"
    );
    assert!(
        mono.x > prefix.x + prefix.width,
        "the labels must follow the prefix, not overlap it: prefix {prefix:?}, mono {mono:?}"
    );
    assert!(
        stereo.x + stereo.width > 990.0,
        "the label pair must sit at the row's right edge: {stereo:?}"
    );

    let stereo_green = pixels.max_green_in(stereo);
    let mono_green = pixels.max_green_in(mono);
    assert!(
        stereo_green > mono_green + 100,
        "stereo must be lit and mono dim: stereo green {stereo_green}, mono green {mono_green}"
    );

    let (mono_capture, mono_pixels) = captured_status_row(Some(PlaybackFormat {
        sample_rate_hz: 44_100,
        channels: 1,
        bitrate_kbps: None,
    }));
    let lit_mono = mono_pixels.max_green_in(mono_capture.find("MONO"));
    let dim_stereo = mono_pixels.max_green_in(mono_capture.find("STEREO"));
    assert!(
        lit_mono > dim_stereo + 100,
        "mono must be lit and stereo dim: mono green {lit_mono}, stereo green {dim_stereo}"
    );

    let (blank, blank_pixels) = captured_status_row(None);
    assert_eq!(blank.texts().collect::<Vec<_>>(), vec!["MONO", "STEREO"]);
    let blank_mono = blank_pixels.max_green_in(blank.find("MONO"));
    let blank_stereo = blank_pixels.max_green_in(blank.find("STEREO"));
    assert!(
        blank_mono < 128 && blank_stereo < 128,
        "no reported format must leave both labels dim: mono green {blank_mono}, \
         stereo green {blank_stereo}"
    );
    assert!(
        blank.find("STEREO").x + blank.find("STEREO").width > 990.0,
        "the dim label pair must still sit at the row's right edge"
    );
    assert_eq!(
        capture.size().height,
        blank.size().height,
        "the status row must keep its height whether or not a format is reported"
    );
    assert_eq!(capture.size().height, 16.0, "the status row's fixed height");
}

// The seek bar's thumb never exceeds the preview's own length, and a missing
// position, a missing length, or a zero length hides the bar entirely: the
// bar only appears once both a position and a scale are reported.
#[test]
fn seek_bar_value_clamps_the_thumb_and_hides_without_a_length() {
    assert_eq!(
        seek_bar_value(Some(Duration::from_secs(45)), Some(Duration::from_secs(30))),
        Some((30.0, 30.0))
    );
    assert_eq!(seek_bar_value(None, Some(Duration::from_secs(30))), None);
    assert_eq!(seek_bar_value(Some(Duration::from_secs(5)), None), None);
    assert_eq!(
        seek_bar_value(Some(Duration::from_secs(5)), Some(Duration::ZERO)),
        None
    );
    assert_eq!(seek_bar_value(None, None), None);
}

// Both shapes of the strip must construct: the slider when a preview length
// is known and the empty fixed-height stand-in when it is not.
#[test]
fn view_seek_bar_constructs_with_and_without_a_length() {
    let _known = view_seek_bar::<()>(Some(Duration::from_secs(10)), Some(Duration::from_secs(30)));
    let _unknown = view_seek_bar::<()>(Some(Duration::from_secs(10)), None);
}

// Part 2/4 of the pixel-font split re-based the LCD's text onto the vendored
// faces at on-grid sizes: the title line's green fragments and the right-end
// time readout — which shares the one line size — 24px in Silkscreen, and the
// transport glyph 24px in the Tiny5 shape face (crisp numbers recorded by
// part 1/4's grid probe: Tiny5's ▶ advance at 16 is 8.0, Silkscreen's H at 16
// is 12.0 — the ▶/II/■ at 24 measure 12.0; the retired large elapsed block's
// 32 px measured the four-glyph readout at 84.0, so the same readout at 24
// measures 63.0, matching the total's recorded 24 px advance). The captured
// bounds are the fragments' own advances, so a lost registration, a swapped
// family, or an off-grid size moves the numbers.
#[test]
fn the_lcd_draws_the_vendored_pixel_faces() {
    let renderer = layout_capture::headless_renderer();
    let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> = now_playing_row(
        Cow::Borrowed("0:42"),
        Cow::Borrowed("Roxanne"),
        Cow::Borrowed("AC/DC"),
        Cow::Borrowed("7."),
        0,
        TransportMode::Playing,
        true,
        None,
    )
    .into();
    let capture = layout_capture::capture_text(&mut element, &renderer);

    // The bounds surface f32 rounding on the way out of the layout replay,
    // so the pins compare within a hundredth of a pixel.
    let within = |a: f32, b: f32| (a - b).abs() < 0.01;

    let glyph = capture.find("▶");
    assert!(
        within(glyph.width, 12.0),
        "the LCD transport glyph must draw Tiny5's advance at 24: {glyph:?}"
    );
    assert_eq!(
        glyph.x, 0.0,
        "the glyph must keep its fixed slot at the row's left edge: {glyph:?}"
    );
    let elapsed = capture.find("0:42");
    assert!(
        within(elapsed.width, 63.0),
        "the time readout must draw Silkscreen's advance at 24: {elapsed:?}"
    );
    assert!(
        within(elapsed.x + elapsed.width, capture.size().width),
        "the time readout must sit at the row's right end: {elapsed:?} in {:?}",
        capture.size()
    );
    // The caption is retired: the classic title line carries only the
    // scrolling title, so no "Now Playing: " fragment may draw.
    assert!(
        !capture.texts().any(|text| text == "Now Playing: "),
        "the retired caption must not draw: {:?}",
        capture.fragments()
    );
}

/// Lays out the indicator strip (with its live `O`, `A`, `I`, and `V` controls)
/// and returns the text fragments it would draw and the width the column
/// occupies.
fn captured_indicator_texts() -> (Vec<String>, f32) {
    let mut element: iced::Element<'_, Message, iced::Theme, ()> =
        lcd_indicator_strip(IndicatorModes::default()).into();
    let capture = layout_capture::capture_text(&mut element, &());
    (
        capture.texts().map(str::to_string).collect(),
        capture.size().width,
    )
}

/// Lays the indicator strip out with the headless renderer for `modes` and
/// returns the text fragments it draws and the pixels it paints.
fn captured_indicator(
    modes: IndicatorModes,
) -> (layout_capture::TextCapture, layout_capture::PixelCapture) {
    let mut renderer = layout_capture::headless_renderer();
    let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
        lcd_indicator_strip(modes).into();
    layout_capture::capture_text_and_pixels(&mut element, &mut renderer, &iced::Theme::Dark)
}

// Each live letter lights only for its own mode: O for the options menu, A for
// always-on-top, I for File info, and V for the visualizer. Every other case
// stays dim, including the decorative D under every combination.
#[test]
fn indicator_label_color_lights_only_the_active_mode() {
    for label in LCD_INDICATOR_LABELS {
        assert_eq!(
            indicator_label_color(label, IndicatorModes::default()),
            theme::lcd_green_dim(),
            "no mode on must leave {label} dim"
        );
    }

    let all_on = IndicatorModes {
        options_visible: true,
        always_on_top: true,
        file_info_visible: true,
        visualizer_visible: true,
    };
    for label in LCD_INDICATOR_LABELS {
        let expected = if matches!(label, "O" | "A" | "I" | "V") {
            theme::lcd_green()
        } else {
            theme::lcd_green_dim()
        };
        assert_eq!(
            indicator_label_color(label, all_on),
            expected,
            "all modes on must leave only the live letters lit: {label}"
        );
    }

    for (modes, lit) in [
        (
            IndicatorModes {
                options_visible: true,
                ..Default::default()
            },
            "O",
        ),
        (
            IndicatorModes {
                always_on_top: true,
                ..Default::default()
            },
            "A",
        ),
        (
            IndicatorModes {
                file_info_visible: true,
                ..Default::default()
            },
            "I",
        ),
        (
            IndicatorModes {
                visualizer_visible: true,
                ..Default::default()
            },
            "V",
        ),
    ] {
        for label in LCD_INDICATOR_LABELS {
            let expected = if label == lit {
                theme::lcd_green()
            } else {
                theme::lcd_green_dim()
            };
            assert_eq!(
                indicator_label_color(label, modes),
                expected,
                "only {lit} must light under {modes:?}, not {label}"
            );
        }
    }
}

// The drawn strip really renders the active letters brighter than the dim
// ones, rather than only exposing the right colors: lay it out all-off and
// all-on and compare the green of each letter's pixels.
#[test]
fn lcd_indicator_strip_lights_the_active_letters_and_dims_the_rest() {
    let (dim_capture, dim_pixels) = captured_indicator(IndicatorModes::default());
    for label in LCD_INDICATOR_LABELS {
        let green = dim_pixels.max_green_in(dim_capture.find(label));
        assert!(
            green < 128,
            "every letter must be dim with no mode on: {label} green {green}"
        );
    }

    let (lit_capture, lit_pixels) = captured_indicator(IndicatorModes {
        options_visible: true,
        always_on_top: true,
        file_info_visible: true,
        visualizer_visible: true,
    });
    assert_eq!(
        lit_capture.texts().collect::<Vec<_>>(),
        vec!["O", "A", "I", "D", "V"],
        "lighting the letters must not change their order"
    );
    for lit in ["O", "A", "I", "V"] {
        let lit_green = lit_pixels.max_green_in(lit_capture.find(lit));
        let dim_green = lit_pixels.max_green_in(lit_capture.find("D"));
        // A lit letter runs theme::lcd_green(), the base skin's ordinary (0,198,0)
        // — not the pure #00FF00 this threshold was first tuned to — so the lit
        // capture tops out at 181 and the gap over the (0,89,0)-dim letter is
        // 94: bright enough to read, but no longer crossed at 100.
        assert!(
            lit_green >= 170,
            "{lit} must light with a bright green: {lit} green {lit_green}"
        );
        assert!(
            lit_green > dim_green + 80,
            "{lit} must be lit and D dim: {lit} green {lit_green}, D green {dim_green}"
        );
    }
}

// The LCD's left edge draws the five classic indicator letters in the
// mockup's order, one per line, at the fixed strip width so the content
// beside it never shifts.
#[test]
fn lcd_indicator_strip_draws_each_label_in_order_at_a_fixed_width() {
    let (texts, width) = captured_indicator_texts();
    assert_eq!(texts, vec!["O", "A", "I", "D", "V"]);
    assert_eq!(width, 12.0, "the strip's fixed width");
}

// All four non-D letters are live: O opens the options menu, A reuses the
// always-on-top toggle, I opens File info, V toggles the LCD visualizer, and D
// publishes nothing.
#[test]
fn lcd_indicator_message_arms_o_a_i_and_v_and_leaves_d_inert() {
    assert!(matches!(
        lcd_indicator_message("O"),
        Some(Message::ToggleOptions)
    ));
    assert!(matches!(
        lcd_indicator_message("A"),
        Some(Message::ToggleAlwaysOnTop)
    ));
    assert!(matches!(
        lcd_indicator_message("I"),
        Some(Message::ToggleFileInfo)
    ));
    assert!(matches!(
        lcd_indicator_message("V"),
        Some(Message::ToggleVisualizer)
    ));
    assert!(
        lcd_indicator_message("D").is_none(),
        "D must stay decorative"
    );
}

// The strip must wire the mapping up, not just expose it: drive a real left
// press at each letter's bounds. O publishes the options toggle, A publishes
// the always-on-top toggle, I publishes the File info toggle, V publishes the
// visualizer toggle, and D publishes nothing.
#[test]
fn lcd_indicator_strip_publishes_options_on_o_always_on_top_on_a_visualizer_on_v_and_file_info_on_i()
 {
    let mut renderer = layout_capture::headless_renderer();
    for label in ["O", "A", "I", "V", "D"] {
        let mut element: iced::Element<'_, Message, iced::Theme, iced::Renderer> =
            lcd_indicator_strip(IndicatorModes::default()).into();
        let capture = layout_capture::capture_text(&mut element, &renderer);
        let letter = capture.find(label);
        let messages = layout_capture::publish_at(
            element,
            &mut renderer,
            &[iced::Event::Mouse(iced::mouse::Event::ButtonPressed(
                iced::mouse::Button::Left,
            ))],
            iced::Point::new(letter.center_x(), letter.center_y()),
        );
        match label {
            "O" => assert!(
                messages
                    .iter()
                    .any(|message| matches!(message, Message::ToggleOptions)),
                "a press on O must publish ToggleOptions: {messages:?}"
            ),
            "A" => assert!(
                messages
                    .iter()
                    .any(|message| matches!(message, Message::ToggleAlwaysOnTop)),
                "a press on A must publish ToggleAlwaysOnTop: {messages:?}"
            ),
            "I" => assert!(
                messages
                    .iter()
                    .any(|message| matches!(message, Message::ToggleFileInfo)),
                "a press on I must publish ToggleFileInfo: {messages:?}"
            ),
            "V" => assert!(
                messages
                    .iter()
                    .any(|message| matches!(message, Message::ToggleVisualizer)),
                "a press on V must publish ToggleVisualizer: {messages:?}"
            ),
            _ => assert!(
                messages.is_empty(),
                "a press on {label} must publish nothing: {messages:?}"
            ),
        }
    }
}
