//! Tests for the chrome style builders in [`super`]: the bevel/shadow/face
//! helpers and the widget styles.

use super::*;

/// Asserts `status`'s chrome bevel keeps `active`'s 1px square geometry.
///
/// Interaction statuses change the face and edge colors; they must not change the bevel's
/// shape. The three non-resting button-status tests each pin that, so the geometry contract
/// lives here once.
fn assert_same_edge_geometry(active: &button::Style, status: &button::Style) {
    assert_eq!(status.border.width, active.border.width);
    assert_eq!(status.border.radius, active.border.radius);
    assert_eq!(status.shadow.offset, active.shadow.offset);
    assert_eq!(status.shadow.blur_radius, active.shadow.blur_radius);
}

#[test]
fn mix_channel_returns_each_stop_exactly_and_blends_between() {
    // The endpoint form returns each stop exactly, so equality (not a
    // tolerance) is enough. A lerp written as `start + (end - start) * t`
    // would miss the midpoint case: it rounds `0.6 - 0.2` up before
    // halving, landing on 0.40000004 rather than 0.4.
    assert_eq!(mix_channel(0.1, 0.7, 0.0), 0.1);
    assert_eq!(mix_channel(0.1, 0.7, 1.0), 0.7);
    assert_eq!(mix_channel(0.2, 0.6, 0.5), 0.4);
    // Descending channels interpolate downward.
    assert_eq!(mix_channel(1.0, 0.0, 0.25), 0.75);
}

#[test]
fn square_border_is_a_one_pixel_square_outline_in_the_color() {
    let border = square_border(theme::panel_edge_dark());
    assert_eq!(border.color, theme::panel_edge_dark());
    assert_eq!(border.width, 1.0);
    assert_eq!(border.radius, 0.0.into());
}

#[test]
fn square_shadow_is_a_sharp_one_pixel_down_right_offset_in_the_color() {
    let shadow = square_shadow(theme::panel_edge_light());
    assert_eq!(shadow.color, theme::panel_edge_light());
    assert_eq!(shadow.offset, Vector::new(1.0, 1.0));
    assert_eq!(shadow.blur_radius, 0.0);
}

#[test]
fn chrome_face_is_the_rest_hover_press_ladder() {
    assert_eq!(chrome_face(ChromeFace::Rest), theme::button_face());
    assert_eq!(
        chrome_face(ChromeFace::Hovered),
        theme::button_face_hovered()
    );
    assert_eq!(
        chrome_face(ChromeFace::Pressed),
        theme::button_face_pressed()
    );
}

#[test]
fn chrome_button_style_active_is_raised_chrome() {
    let style = chrome_button_style(button::Status::Active);
    assert_eq!(
        style.background,
        Some(Background::Color(theme::button_face()))
    );
    assert_eq!(style.text_color, theme::button_text());
    assert_eq!(style.border.color, theme::button_edge_light());
    assert_eq!(style.border.width, 1.0);
    assert_eq!(style.border.radius, 0.0.into());
    assert_eq!(style.shadow.color, theme::panel_edge_dark());
    assert_eq!(style.shadow.offset, Vector::new(1.0, 1.0));
    assert_eq!(style.shadow.blur_radius, 0.0);
}

#[test]
fn chrome_text_input_style_active_is_raised_chrome() {
    let style = chrome_text_input_style(text_input::Status::Active);
    assert_eq!(style.background, Background::Color(theme::button_face()));
    assert_eq!(style.value, theme::button_text());
    assert_eq!(style.placeholder, theme::panel_edge_light());
    assert_eq!(style.selection, theme::title_blue());
    assert_eq!(style.border.color, theme::button_edge_light());
    assert_eq!(style.border.width, 1.0);
    assert_eq!(style.border.radius, 0.0.into());
}

#[test]
fn chrome_text_input_style_hover_lifts_the_face_and_focus_still_wins() {
    let active = chrome_text_input_style(text_input::Status::Active);
    let hovered = chrome_text_input_style(text_input::Status::Hovered);

    // The search box's doc promises "resting and hovered stay raised":
    // hovering lifts only the face, keeping the light top-left edge and
    // the 1px square geometry. Without this assertion a regression that
    // dropped the hover branch would leave the box looking inert under
    // the cursor while every other style test stayed green.
    assert_eq!(
        hovered.background,
        Background::Color(theme::button_face_hovered())
    );
    assert_eq!(hovered.border.color, active.border.color);
    assert_eq!(hovered.border.width, active.border.width);
    assert_eq!(hovered.border.radius, active.border.radius);
    assert_eq!(hovered.placeholder, active.placeholder);
    assert_eq!(hovered.selection, active.selection);

    // Focus outranks hover: a focused box looks the same whether the
    // pointer is over it or not, so moving the cursor over a focused box
    // cannot lift it back out of the sunken face.
    let focused = chrome_text_input_style(text_input::Status::Focused { is_hovered: false });
    let focused_hovered = chrome_text_input_style(text_input::Status::Focused { is_hovered: true });
    assert_eq!(focused_hovered.background, focused.background);
    assert_eq!(focused_hovered.border.color, focused.border.color);
}

#[test]
fn chrome_text_input_style_focus_sinks_the_face_and_reverses_the_edge() {
    let active = chrome_text_input_style(text_input::Status::Active);
    let focused = chrome_text_input_style(text_input::Status::Focused { is_hovered: false });
    assert_eq!(
        focused.background,
        Background::Color(theme::button_face_pressed())
    );
    assert_eq!(focused.border.color, theme::panel_edge_dark());
    assert_eq!(focused.value, theme::button_text());
    // Focus changes the face and edge colors, not the 1px square
    // geometry.
    assert_eq!(focused.border.width, active.border.width);
    assert_eq!(focused.border.radius, active.border.radius);
}

#[test]
fn chrome_button_style_hovered_lifts_the_face() {
    let active = chrome_button_style(button::Status::Active);
    let hovered = chrome_button_style(button::Status::Hovered);
    assert_eq!(
        hovered.background,
        Some(Background::Color(theme::button_face_hovered()))
    );
    assert_eq!(hovered.border.color, active.border.color);
    assert_eq!(hovered.shadow.color, active.shadow.color);
    // Only Disabled dims the text (its own test pins the alpha drop), so a
    // hovered button keeps full-strength chrome text. The Active test above
    // pins `theme::button_text()` for the shared `_` arm's first status; assert it
    // here for Hovered too, or a match split that dimmed Hovered would clear
    // every other test while the hovered label faded.
    assert_eq!(hovered.text_color, theme::button_text());
    // "Lifts the face" is the name's contract: hovering swaps only the
    // background. The edge colors are asserted unchanged above; assert the
    // geometry too, or a change that made (say) a hovered button's border
    // thicker or its shadow offset would clear every other test while the
    // chrome distorted under the cursor.
    assert_same_edge_geometry(&active, &hovered);
}

#[test]
fn chrome_button_style_pressed_sinks_and_reverses_the_edge() {
    let active = chrome_button_style(button::Status::Active);
    let pressed = chrome_button_style(button::Status::Pressed);
    assert_eq!(
        pressed.background,
        Some(Background::Color(theme::button_face_pressed()))
    );
    assert_eq!(pressed.border.color, theme::panel_edge_dark());
    assert_eq!(pressed.shadow.color, theme::panel_edge_light());
    // The Pressed twin of the Hovered text-color assertion above.
    assert_eq!(pressed.text_color, theme::button_text());
    // "Sinks and reverses the edge" is the name's contract: pressing swaps
    // the two edge colors and the face, but the 1px geometry stays. Assert
    // it, or a status-dependent border width, radius, or shadow offset
    // could pass every test while the pressed bevel changed shape.
    assert_same_edge_geometry(&active, &pressed);
}

// The base skin's metal buttons are a light face with the glyph engraved
// dark (`winamp-2.x-stack.png` reads (189,198,198)/(173,181,181) faces
// against near-black glyphs; the mockups agree, reading (185,196,209)
// against (57,57,90)). A chrome face darker than its own text renders the
// photographic negative, so pin the order for every status.
#[test]
fn chrome_button_face_is_lighter_than_its_glyph_text() {
    for status in [
        button::Status::Active,
        button::Status::Hovered,
        button::Status::Pressed,
        button::Status::Disabled,
    ] {
        let style = chrome_button_style(status);
        let face = match style.background {
            Some(Background::Color(face)) => face,
            other => panic!("chrome buttons paint a flat face, got {other:?}"),
        };
        let text = style.text_color;
        assert!(
            face.r + face.g + face.b > text.r + text.g + text.b,
            "{status:?}: the chrome face {face:?} must be lighter than the engraved glyph text {text:?}, or the buttons render the base skin's photographic negative"
        );
    }
}

#[test]
fn chrome_button_style_disabled_dims_the_text_but_keeps_the_edges() {
    let active = chrome_button_style(button::Status::Active);
    let disabled = chrome_button_style(button::Status::Disabled);
    assert_eq!(disabled.border.color, active.border.color);
    assert_eq!(disabled.shadow.color, active.shadow.color);
    assert_eq!(disabled.background, active.background);
    assert!(disabled.text_color.a < theme::button_text().a);
    // "Keeps the edges" is the name's contract: Disabled dims only the
    // text, so the face and both edge colors (asserted above) and the 1px
    // geometry all stay. Assert the geometry too, or a status-dependent
    // width, radius, or shadow offset could pass every other test while the
    // disabled bevel changed shape.
    assert_same_edge_geometry(&active, &disabled);
}

// The M, EQ, and PL toggles all read as on by sinking the chrome; this
// pins that rule for every status an off button can report, against the
// shared chrome faces, so a changed face, edge, or shadow cannot leave a
// toggle reading wrong.
#[test]
fn toggle_button_style_sinks_while_on() {
    for status in [
        button::Status::Active,
        button::Status::Hovered,
        button::Status::Disabled,
    ] {
        let on = toggle_button_style(true, status);
        let pressed = chrome_button_style(button::Status::Pressed);
        assert_eq!(on.background, pressed.background);
        assert_eq!(on.text_color, pressed.text_color);
        assert_eq!(on.border, pressed.border);
        assert_eq!(on.shadow, pressed.shadow);

        let off = toggle_button_style(false, status);
        let ordinary = chrome_button_style(status);
        assert_eq!(off.background, ordinary.background);
        assert_eq!(off.text_color, ordinary.text_color);
        assert_eq!(off.border, ordinary.border);
        assert_eq!(off.shadow, ordinary.shadow);
    }
}

#[test]
fn playlist_row_style_is_a_flat_entry_that_lifts_and_sinks() {
    assert_eq!(playlist_row_style(button::Status::Active).background, None);
    assert_eq!(
        playlist_row_style(button::Status::Hovered).background,
        Some(Background::Color(theme::panel_edge_light()))
    );
    assert_eq!(
        playlist_row_style(button::Status::Pressed).background,
        Some(Background::Color(theme::panel_edge_dark()))
    );
    assert_eq!(
        playlist_row_style(button::Status::Disabled).background,
        None
    );

    // Playlist rows are flat: they carry no bevel of their own, so the
    // well's near-black shows through at rest. Pin that the border and
    // shadow stay at the iced default rather than a raised or sunken edge.
    let active = playlist_row_style(button::Status::Active);
    let default = button::Style::default();
    assert_eq!(active.border, default.border);
    assert_eq!(active.shadow, default.shadow);

    for status in [
        button::Status::Active,
        button::Status::Hovered,
        button::Status::Pressed,
        button::Status::Disabled,
    ] {
        assert_eq!(playlist_row_style(status).text_color, theme::lcd_green());
    }
}

#[test]
fn playlist_scrollable_style_sinks_the_well_and_raises_the_scroller() {
    let style = playlist_scrollable_style();

    assert_eq!(
        style.container.background,
        Some(Background::Color(theme::playlist_background()))
    );
    assert_eq!(style.container.text_color, Some(theme::text()));
    assert_eq!(style.container.border.color, theme::panel_edge_dark());
    assert_eq!(style.container.border.width, 1.0);
    assert_eq!(style.container.border.radius, 0.0.into());
    assert_eq!(style.container.shadow.color, theme::panel_edge_light());
    assert_eq!(style.container.shadow.offset, Vector::new(1.0, 1.0));
    assert_eq!(style.container.shadow.blur_radius, 0.0);
    assert!(!style.container.snap);
    assert_eq!(style.gap, None);

    // Both rails are the same dark track with a raised chrome scroller; a
    // change that styled only one axis would leave a bare track on the
    // other. Pin each field of each rail.
    assert_eq!(style.vertical_rail, style.horizontal_rail);
    for rail in [style.vertical_rail, style.horizontal_rail] {
        assert_eq!(
            rail.background,
            Some(Background::Color(theme::window_background()))
        );
        assert_eq!(rail.border.color, theme::panel_edge_dark());
        assert_eq!(rail.border.width, 1.0);
        assert_eq!(
            rail.scroller.background,
            Background::Color(theme::button_face())
        );
        assert_eq!(rail.scroller.border.color, theme::button_edge_light());
        assert_eq!(rail.scroller.border.width, 1.0);
    }

    // The touch auto-scroll overlay matches the well it scrolls.
    assert_eq!(
        style.auto_scroll.background,
        Background::Color(theme::playlist_background())
    );
    assert_eq!(style.auto_scroll.border.color, theme::panel_edge_light());
    assert_eq!(style.auto_scroll.icon, theme::text());
}

#[test]
fn title_bar_style_is_navy_with_white_text() {
    let style = title_bar_style();
    assert_eq!(
        style.background,
        Some(Background::Color(theme::title_bar_fill()))
    );
    assert_eq!(style.text_color, Some(theme::title_text()));
}

#[test]
fn chrome_pick_list_style_sinks_the_face_when_opened() {
    let active = chrome_pick_list_style(pick_list::Status::Active);
    assert_eq!(active.background, Background::Color(theme::button_face()));
    assert_eq!(active.text_color, theme::button_text());
    assert_eq!(active.placeholder_color, theme::button_text());
    assert_eq!(active.handle_color, theme::button_text());
    assert_eq!(active.border.color, theme::panel_edge_dark());
    assert_eq!(active.border.width, 1.0);
    assert_eq!(active.border.radius, 0.0.into());

    // Hovering the closed control gives no lift: the pick list only
    // changes face when the menu opens.
    let hovered = chrome_pick_list_style(pick_list::Status::Hovered);
    assert_eq!(hovered.background, Background::Color(theme::button_face()));
    assert_eq!(hovered.text_color, theme::button_text());

    let opened = chrome_pick_list_style(pick_list::Status::Opened { is_hovered: false });
    assert_eq!(
        opened.background,
        Background::Color(theme::button_face_pressed())
    );
    assert_eq!(opened.text_color, theme::button_text());
}

// The equalizer's preset field is the classic EQ's sunken well, not a raised
// combo box: the near-black groove with the dark 1px outline the slider rails
// and the curve plot carry, and the light text the dark wells draw their
// values in. The builder takes no status — the open menu's own panel marks
// the open state, so the closed well never changes face.
#[test]
fn eq_preset_field_style_is_a_dark_sunken_well() {
    let style = eq_preset_field_style();
    assert_eq!(style.background, Background::Color(theme::lcd_background()));
    assert_eq!(style.text_color, theme::text());
    assert_eq!(style.placeholder_color, theme::text());
    assert_eq!(style.handle_color, theme::text());
    assert_eq!(style.border.color, theme::panel_edge_dark());
    assert_eq!(style.border.width, 1.0);
    assert_eq!(style.border.radius, 0.0.into());
}

#[test]
fn preset_menu_style_uses_the_base_skin_face_and_selection_blue() {
    let style = preset_menu_style();
    assert_eq!(style.background, Background::Color(theme::button_face()));
    assert_eq!(style.border.color, theme::panel_edge_dark());
    assert_eq!(style.border.width, 1.0);
    assert_eq!(style.text_color, theme::button_text());
    assert_eq!(style.selected_text_color, theme::text());
    assert_eq!(
        style.selected_background,
        Background::Color(theme::title_blue())
    );
    assert_eq!(style.shadow, Shadow::default());
}
