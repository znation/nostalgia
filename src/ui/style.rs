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
pub use level_tint::{balance_level_color, volume_level_color};
mod slider_style;
#[cfg(test)]
pub use slider_style::band_gain_color;
pub use slider_style::{band_slider_style, chrome_slider_style, level_slider_style};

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

/// The chrome face shade for an interaction state: pressed when `pressed`, hovered when `hovered`,
/// and the resting shade otherwise. The button, search box, preset pick list, and slider map their
/// own status enums onto this same ladder — the button by Active/Hovered/Pressed, the search box by
/// Active/Hovered/Focused, the pick list by Active/Opened, and the slider by Active/Hovered/Dragged
/// — so the ladder lives here once and they stay in lockstep. `pressed` wins when both are true,
/// though no current status is both. Pure, so it needs no widget to test.
fn chrome_face(hovered: bool, pressed: bool) -> Color {
    if pressed {
        theme::BUTTON_FACE_PRESSED
    } else if hovered {
        theme::BUTTON_FACE_HOVERED
    } else {
        theme::BUTTON_FACE
    }
}

/// The flat base-skin title-bar fill: a solid [`theme::TITLE_BAR_FILL`] navy
/// band with the white [`theme::TITLE_TEXT`] color for the app name.
///
/// [`super::bevel::raised_panel`] composes with the window face and [`super::bevel::lcd_well`]
/// paints its own background, but neither sets a text color; the title bar paints both its own
/// opaque background and its own white text. Pure, so both fields are testable without a widget.
pub fn title_bar_style() -> container::Style {
    container::Style {
        background: Some(Background::Color(theme::TITLE_BAR_FILL)),
        text_color: Some(theme::TITLE_TEXT),
        ..container::Style::default()
    }
}

/// The raised (Active/Hovered) and sunken (Pressed) chrome style for a button.
///
/// iced's [`Border`] carries a single color, so the two-tone edge reuses [`bevel_edges`] for its
/// geometry: raised, it is a 1px border on the top/left and a dark no-blur [`Shadow`] offset
/// down-right on the bottom/right; pressing sinks the pair. The face comes from [`chrome_face`],
/// which lightens it on hover and sinks it while pressed. On the light metal face the window's
/// [`theme::PANEL_EDGE_LIGHT`] bevel disappears, so a raised button takes the near-white
/// [`theme::BUTTON_EDGE_LIGHT`] highlight and the engraved dark [`theme::BUTTON_TEXT`] glyph the
/// base skin's buttons carry. Pure, so the color rule is testable without building a widget.
pub fn chrome_button_style(status: button::Status) -> button::Style {
    let raised = !matches!(status, button::Status::Pressed);
    let (top_left, bottom_right) = bevel_edges(raised);
    let face = chrome_face(matches!(status, button::Status::Hovered), !raised);

    let text_color = match status {
        button::Status::Disabled => theme::BUTTON_TEXT.scale_alpha(0.5),
        _ => theme::BUTTON_TEXT,
    };

    button::Style {
        background: Some(Background::Color(face)),
        text_color,
        border: square_border(if raised {
            theme::BUTTON_EDGE_LIGHT
        } else {
            top_left
        }),
        shadow: square_shadow(bottom_right),
        ..button::Style::default()
    }
}

/// The chrome style for a toggle button that reads as on: the sunken ([`button::Status::Pressed`])
/// chrome while `on`, and the ordinary chrome for `status` while off. The title bar's `M`, the
/// transport row's EQ and PL panel toggles, and the transport row's Repeat and Shuffle toggles all
/// follow this one rule, so it lives here once. The LCD strip's A is a lit letter, not sunken
/// chrome, so it does not. Pure, so the rule is testable without building a widget.
pub fn toggle_button_style(on: bool, status: button::Status) -> button::Style {
    if on {
        chrome_button_style(button::Status::Pressed)
    } else {
        chrome_button_style(status)
    }
}

/// The chrome style for the library search box.
///
/// The raised face and dark [`theme::BUTTON_TEXT`] value mirror [`chrome_button_style`]: resting
/// and hovered stay raised, while focus sinks the face to [`theme::BUTTON_FACE_PRESSED`] and
/// reverses the edge to [`theme::PANEL_EDGE_DARK`], the same press the buttons use. iced's
/// [`text_input::Style`] carries a single border color and no shadow, so the bevel's bottom-right
/// dark half is not drawn. The placeholder uses the darker [`theme::PANEL_EDGE_LIGHT`] so an empty
/// box reads as empty, and the selection uses Winamp's selection blue
/// [`theme::TITLE_BLUE`]. Pure, so the
/// color rule is testable without building a widget.
pub fn chrome_text_input_style(status: text_input::Status) -> text_input::Style {
    let focused = matches!(status, text_input::Status::Focused { .. });
    let (top_left, _) = bevel_edges(!focused);
    let face = chrome_face(matches!(status, text_input::Status::Hovered), focused);

    text_input::Style {
        background: Background::Color(face),
        border: square_border(top_left),
        icon: theme::BUTTON_TEXT,
        placeholder: theme::PANEL_EDGE_LIGHT,
        value: theme::BUTTON_TEXT,
        selection: theme::TITLE_BLUE,
    }
}

/// The chrome style for the equalizer's preset pick list.
///
/// The closed control is flat chrome, like the transport buttons: a [`theme::BUTTON_FACE`] metal
/// face with the dark 1px outline and the engraved [`theme::BUTTON_TEXT`] label. Unlike the
/// buttons and sliders, hovering the closed control does not lift the face — the base skin's combo
/// boxes give no hover feedback — but opening the menu sinks the face to
/// [`theme::BUTTON_FACE_PRESSED`] through [`chrome_face`], the same press shade the other chrome
/// uses. The placeholder (the `Custom` custom-curve label) is drawn in [`theme::BUTTON_TEXT`] like
/// a selected preset, because it names a real curve rather than an empty control. Pure, so the
/// color rule is testable without building a widget.
pub fn chrome_pick_list_style(status: pick_list::Status) -> pick_list::Style {
    let opened = matches!(status, pick_list::Status::Opened { .. });

    pick_list::Style {
        text_color: theme::BUTTON_TEXT,
        placeholder_color: theme::BUTTON_TEXT,
        handle_color: theme::BUTTON_TEXT,
        background: Background::Color(chrome_face(false, opened)),
        border: square_border(theme::PANEL_EDGE_DARK),
    }
}

/// The base-skin style for the preset pick list's open menu.
///
/// The dropdown is a [`theme::BUTTON_FACE`] metal panel with the dark 1px chrome outline; its
/// options are the engraved [`theme::BUTTON_TEXT`] on that face, and the highlighted option uses
/// Winamp's selection blue [`theme::TITLE_BLUE`] with light [`theme::TEXT`]. No drop shadow, so
/// the menu stays flat like the rest of the base-skin chrome. Pure, so
/// the color rule is testable without building a widget.
pub fn preset_menu_style() -> menu::Style {
    menu::Style {
        background: theme::BUTTON_FACE.into(),
        border: square_border(theme::PANEL_EDGE_DARK),
        text_color: theme::BUTTON_TEXT,
        selected_text_color: theme::TEXT,
        selected_background: theme::TITLE_BLUE.into(),
        shadow: Shadow::default(),
    }
}

/// The flat playlist-entry style for a browse row.
///
/// The base skin's playlist rows are flat green text on the near-black well:
/// no bevel, so the resting and disabled faces are transparent and let the
/// well show through, while hover lifts the row to [`theme::PANEL_EDGE_LIGHT`]
/// and press drops it to [`theme::PANEL_EDGE_DARK`] — a lift within the well's
/// dark chrome, not the light metal [`theme::BUTTON_FACE`] ladder, whose face
/// would swallow the rows' green text. Pure and status-driven, so the row rule
/// is testable without building a widget.
pub fn playlist_row_style(status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => Some(Background::Color(theme::PANEL_EDGE_LIGHT)),
        button::Status::Pressed => Some(Background::Color(theme::PANEL_EDGE_DARK)),
        button::Status::Active | button::Status::Disabled => None,
    };

    button::Style {
        background,
        text_color: theme::LCD_GREEN,
        ..button::Style::default()
    }
}

/// The sunken-playlist-well style for the browse list's [`scrollable::Style`].
///
/// The base skin's playlist editor is a pure-black well with a dark track scrollbar carrying a
/// raised chrome scroller. iced's [`scrollable::Style`] has no `Default`, so this builds every
/// field: the `container` paints the [`theme::LCD_INSET_BLACK`] well with the same dark-border +
/// light-offset sunken edge [`chrome_button_style`] uses for its pressed state, both rails sit in
/// [`theme::WINDOW_BACKGROUND`] with a [`theme::BUTTON_FACE`] scroller bordered light, and the
/// touch `auto_scroll` overlay matches the well. Classic Winamp scrollbars give no hover/drag
/// feedback, so the style ignores the [`scrollable::Status`] iced passes. Pure, so the color rule
/// is testable without building a widget.
pub fn playlist_scrollable_style() -> scrollable::Style {
    let rail = scrollable::Rail {
        background: Some(Background::Color(theme::WINDOW_BACKGROUND)),
        border: square_border(theme::PANEL_EDGE_DARK),
        scroller: scrollable::Scroller {
            background: Background::Color(theme::BUTTON_FACE),
            border: square_border(theme::PANEL_EDGE_LIGHT),
        },
    };

    scrollable::Style {
        container: container::Style {
            text_color: Some(theme::TEXT),
            background: Some(theme::LCD_INSET_BLACK.into()),
            border: square_border(theme::PANEL_EDGE_DARK),
            shadow: square_shadow(theme::PANEL_EDGE_LIGHT),
            snap: false,
        },
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: scrollable::AutoScroll {
            background: Background::Color(theme::LCD_INSET_BLACK),
            border: square_border(theme::PANEL_EDGE_LIGHT),
            shadow: square_shadow(theme::PANEL_EDGE_DARK),
            icon: theme::TEXT,
        },
    }
}

#[cfg(test)]
mod tests;
