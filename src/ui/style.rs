//! Winamp widget chrome styles.
//!
//! Every iced widget this player dresses — buttons, the library search box, the preset pick list
//! and its menu, sliders (in the `slider_style` submodule), playlist rows, the playlist scroll
//! well, and the title bar — gets its base-skin colors and 1px chrome geometry here. Each style is
//! a pure `Status` → `Style` builder, so its color rule is testable without building a widget. The
//! reusable edge-color rule the buttons and search box draw from lives in the sibling `bevel`
//! module.

use iced::{
    Background, Border, Color, Shadow, Vector,
    widget::{button, container, overlay::menu, pick_list, scrollable, text_input},
};

use super::bevel::bevel_edges;
use super::theme;

mod level_tint;
pub use level_tint::volume_level_color;
mod slider_style;
pub use slider_style::{chrome_slider_style, level_slider_style};

/// Interpolates one RGB channel from `start` to `end` at `t` in `0.0..=1.0`.
/// The endpoint form returns each stop exactly, so the named gains can be
/// compared for equality rather than within a tolerance.
fn mix_channel(start: f32, end: f32, t: f32) -> f32 {
    start * (1.0 - t) + end * t
}

/// A 1px square-cornered [`Border`] in `color`.
///
/// The base skin's chrome edges are square 1px outlines; iced's [`Border`]
/// carries no `Default`, so this shared shape lives here rather than as a
/// struct literal at each style site. Pure, so it needs no widget to test.
fn square_border(color: Color) -> Border {
    Border {
        color,
        width: 1.0,
        radius: 0.0.into(),
    }
}

/// A 1px down-right [`Shadow`] in `color`, the bottom/right half of a bevel.
///
/// iced's [`Border`] draws a single color all around, so the other half of a
/// two-tone bevel is a no-blur shadow offset one pixel down and right; the
/// shared geometry lives here rather than as a struct literal at each style
/// site. Pure, so it needs no widget to test.
fn square_shadow(color: Color) -> Shadow {
    Shadow {
        color,
        offset: Vector::new(1.0, 1.0),
        blur_radius: 0.0,
    }
}

/// The chrome face shade for one step of the interaction ladder. The button, search box, preset
/// pick list, and slider map their own status enums onto this same ladder — the button by
/// Active/Hovered/Pressed, the search box by Active/Hovered/Focused, the pick list by
/// Active/Opened, and the slider by Active/Hovered/Dragged — so the ladder lives here once and
/// they stay in lockstep. The state is one value rather than a pair of flags, so a caller cannot
/// transpose hover with press or ask for both; a status that carries both (a focused, hovered
/// search box) maps to [`ChromeFace::Pressed`] before calling. Pure, so it needs no widget to test.
fn chrome_face(face: ChromeFace) -> Color {
    match face {
        ChromeFace::Pressed => theme::button_face_pressed(),
        ChromeFace::Hovered => theme::button_face_hovered(),
        ChromeFace::Rest => theme::button_face(),
    }
}

/// One step of the chrome face ladder: the resting metal face, the lifted face under the pointer,
/// or the sunken face a press, focus, or open menu shows. A status that is both hovered and active
/// maps to [`ChromeFace::Pressed`], so this type also settles the precedence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChromeFace {
    /// The resting metal face.
    Rest,
    /// The lifted face under the pointer.
    Hovered,
    /// The sunken face while pressed, focused, or open.
    Pressed,
}

/// The flat base-skin title-bar fill: a solid [`theme::title_bar_fill()`] navy
/// band with the white [`theme::title_text()`] color for the app name.
///
/// [`super::bevel::raised_panel`] composes with the window face and [`super::bevel::lcd_well`]
/// paints its own background, but neither sets a text color; the title bar paints both its own
/// opaque background and its own white text. Pure, so both fields are testable without a widget.
pub fn title_bar_style() -> container::Style {
    container::Style {
        background: Some(Background::Color(theme::title_bar_fill())),
        text_color: Some(theme::title_text()),
        ..container::Style::default()
    }
}

/// The raised (Active/Hovered) and sunken (Pressed) chrome style for a button.
///
/// iced's [`Border`] carries a single color, so the two-tone edge reuses [`bevel_edges`] for its
/// geometry: raised, it is a 1px border on the top/left and a dark no-blur [`Shadow`] offset
/// down-right on the bottom/right; pressing sinks the pair. The face comes from [`chrome_face`],
/// which lightens it on hover and sinks it while pressed. On the light metal face the window's
/// [`theme::panel_edge_light()`] bevel disappears, so a raised button takes the
/// near-white [`theme::button_edge_light()`] highlight and the engraved dark
/// [`theme::button_text()`] glyph the base skin's buttons carry. Pure, so the
/// color rule is testable without building a widget.
pub fn chrome_button_style(status: button::Status) -> button::Style {
    let raised = !matches!(status, button::Status::Pressed);
    let (top_left, bottom_right) = bevel_edges(raised);
    let face = chrome_face(match status {
        button::Status::Pressed => ChromeFace::Pressed,
        button::Status::Hovered => ChromeFace::Hovered,
        _ => ChromeFace::Rest,
    });

    let text_color = match status {
        button::Status::Disabled => theme::button_text().scale_alpha(0.5),
        _ => theme::button_text(),
    };

    button::Style {
        background: Some(Background::Color(face)),
        text_color,
        border: square_border(if raised {
            theme::button_edge_light()
        } else {
            top_left
        }),
        shadow: square_shadow(bottom_right),
        ..button::Style::default()
    }
}

/// The chrome style for a toggle button that reads as on: the sunken ([`button::Status::Pressed`])
/// chrome while `on`, and the ordinary chrome for `status` while off. The title bar's `M` and the
/// transport row's EQ and PL panel toggles all follow this one rule, so it lives here once. The LCD
/// strip's `A` is a lit letter, not sunken chrome, and the transport row's Repeat and Shuffle keep
/// raised chrome at rest in either state and mark their state on their lit glyph, so neither
/// follows this rule. Pure, so the rule is testable without building a widget.
pub fn toggle_button_style(on: bool, status: button::Status) -> button::Style {
    if on {
        chrome_button_style(button::Status::Pressed)
    } else {
        chrome_button_style(status)
    }
}

/// The chrome style for the library search box.
///
/// The raised face, near-white [`theme::button_edge_light()`] edge, and dark
/// [`theme::button_text()`] value mirror [`chrome_button_style`]: resting and hovered stay raised,
/// while focus sinks the face to [`theme::button_face_pressed()`] and reverses the edge to
/// [`theme::panel_edge_dark()`], the same press the buttons use. iced's [`text_input::Style`]
/// carries a single border color and no shadow, so the bevel's bottom-right dark half is not
/// drawn. The placeholder uses the darker [`theme::panel_edge_light()`] so an empty box reads as
/// empty, and the selection uses Winamp's selection blue [`theme::title_blue()`]. Pure, so the
/// color rule is testable without building a widget.
pub fn chrome_text_input_style(status: text_input::Status) -> text_input::Style {
    let focused = matches!(status, text_input::Status::Focused { .. });
    let hovered = matches!(status, text_input::Status::Hovered);
    let face = chrome_face(if focused {
        ChromeFace::Pressed
    } else if hovered {
        ChromeFace::Hovered
    } else {
        ChromeFace::Rest
    });
    let border = if focused {
        theme::panel_edge_dark()
    } else {
        theme::button_edge_light()
    };

    text_input::Style {
        background: Background::Color(face),
        border: square_border(border),
        icon: theme::button_text(),
        placeholder: theme::panel_edge_light(),
        value: theme::button_text(),
        selection: theme::title_blue(),
    }
}

/// The chrome style for a preference panel's pick list.
///
/// The closed control is flat chrome, like the transport buttons: a [`theme::button_face()`] metal
/// face with the dark 1px outline and the engraved [`theme::button_text()`] label. Unlike the
/// buttons and sliders, hovering the closed control does not lift the face — the base skin's combo
/// boxes give no hover feedback — but opening the menu sinks the face to
/// [`theme::button_face_pressed()`] through [`chrome_face`], the same press shade
/// the other chrome uses. The placeholder is drawn in [`theme::button_text()`] like a selected
/// value. Pure, so the color rule is testable without building a widget.
pub fn chrome_pick_list_style(status: pick_list::Status) -> pick_list::Style {
    let opened = matches!(status, pick_list::Status::Opened { .. });

    pick_list::Style {
        text_color: theme::button_text(),
        placeholder_color: theme::button_text(),
        handle_color: theme::button_text(),
        background: Background::Color(chrome_face(if opened {
            ChromeFace::Pressed
        } else {
            ChromeFace::Rest
        })),
        border: square_border(theme::panel_edge_dark()),
    }
}

/// The base-skin style for the equalizer's preset field: a small sunken well, not a combo box.
///
/// The classic EQ panel names the applied curve in a recessed field that opens a menu when pressed
/// — no dropdown arrow, no raised metal face. The closed field is the near-black
/// [`theme::lcd_background()`] well with the dark 1px [`theme::panel_edge_dark()`] outline the
/// slider grooves and the response-curve plot carry, and the preset name draws in the light
/// [`theme::text()`] so it reads on the dark well. Every status keeps the same well: the open
/// menu's own [`preset_menu_style`] panel marks the open state, so the closed field never needs to
/// change face. Pure, so the color rule is testable without building a widget.
pub fn eq_preset_field_style() -> pick_list::Style {
    pick_list::Style {
        text_color: theme::text(),
        placeholder_color: theme::text(),
        handle_color: theme::text(),
        background: Background::Color(theme::lcd_background()),
        border: square_border(theme::panel_edge_dark()),
    }
}

/// The base-skin style for the preset pick list's open menu.
///
/// The dropdown is a [`theme::button_face()`] metal panel with the dark 1px chrome outline; its
/// options are the engraved [`theme::button_text()`] on that face, and the highlighted option uses
/// Winamp's selection blue [`theme::title_blue()`] with light [`theme::text()`]. No drop shadow, so
/// the menu stays flat like the rest of the base-skin chrome. Pure, so
/// the color rule is testable without building a widget.
pub fn preset_menu_style() -> menu::Style {
    menu::Style {
        background: theme::button_face().into(),
        border: square_border(theme::panel_edge_dark()),
        text_color: theme::button_text(),
        selected_text_color: theme::text(),
        selected_background: theme::title_blue().into(),
        shadow: Shadow::default(),
    }
}

/// The flat playlist-entry style for a browse row.
///
/// The base skin's playlist rows are flat green text on the near-black well:
/// no bevel, so the resting and disabled faces are transparent and let the
/// well show through, while hover lifts the row to [`theme::panel_edge_light()`]
/// and press drops it to [`theme::panel_edge_dark()`] — a lift within the well's
/// dark chrome, not the light metal [`theme::button_face()`] ladder, whose face
/// would swallow the rows' green text. Pure and status-driven, so the row rule
/// is testable without building a widget.
pub fn playlist_row_style(status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => Some(Background::Color(theme::panel_edge_light())),
        button::Status::Pressed => Some(Background::Color(theme::panel_edge_dark())),
        button::Status::Active | button::Status::Disabled => None,
    };

    button::Style {
        background,
        text_color: theme::lcd_green(),
        ..button::Style::default()
    }
}

/// The sunken-playlist-well style for the browse list's [`scrollable::Style`].
///
/// The base skin's playlist editor is a pure-black well with a dark track scrollbar carrying a
/// raised chrome scroller. iced's [`scrollable::Style`] has no `Default`, so this builds every
/// field: the `container` paints the [`theme::playlist_background()`] well (black in the base
/// skin, a pack's `NormalBG`) with the same dark-border + light-offset sunken edge
/// [`chrome_button_style`] uses for its pressed state, both rails sit in
/// [`theme::window_background()`] with a [`theme::button_face()`] scroller carrying the near-white
/// [`theme::button_edge_light()`] highlight, and the touch `auto_scroll` overlay matches the well.
/// Classic Winamp scrollbars give no hover/drag
/// feedback, so the style ignores the [`scrollable::Status`] iced passes. Pure, so the color rule
/// is testable without building a widget.
pub fn playlist_scrollable_style() -> scrollable::Style {
    let rail = scrollable::Rail {
        background: Some(Background::Color(theme::window_background())),
        border: square_border(theme::panel_edge_dark()),
        scroller: scrollable::Scroller {
            background: Background::Color(theme::button_face()),
            border: square_border(theme::button_edge_light()),
        },
    };

    scrollable::Style {
        container: container::Style {
            text_color: Some(theme::text()),
            background: Some(theme::playlist_background().into()),
            border: square_border(theme::panel_edge_dark()),
            shadow: square_shadow(theme::panel_edge_light()),
            snap: false,
        },
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: scrollable::AutoScroll {
            background: Background::Color(theme::playlist_background()),
            border: square_border(theme::panel_edge_light()),
            shadow: square_shadow(theme::panel_edge_dark()),
            icon: theme::text(),
        },
    }
}

#[cfg(test)]
mod tests;
