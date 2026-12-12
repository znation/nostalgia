//! The shared modal chrome behind the transient panels: a dimming backdrop
//! over the base screen and a centered raised panel.

use iced::{
    Color, Element, Length,
    widget::{Column, Container, MouseArea, Row, Space, Stack, Text, container},
};

use crate::ui::{Message, bevel, theme};

use super::{PANEL_TEXT_SIZE, chrome_text_input, labeled_button};

/// The translucent scrim that dims the base screen behind the panel.
const BACKDROP: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.55);

/// A modal panel's widest allowed width, so it stays a compact dialog on a
/// wide window.
const PANEL_MAX_WIDTH: f32 = 420.0;

/// The gap the modal panels leave between their rows: the thirteen panels that
/// start from [`panel_column`] share this one value, so only this line moves
/// if the chrome is retuned. The Options menu keeps its own tighter 8-px
/// spacing and does not use it.
pub(super) const PANEL_ROW_SPACING: f32 = 10.0;

/// Draws a modal panel's heading: `title` at [`PANEL_TEXT_SIZE`] in
/// [`theme::title_tape()`], the tape-gold color every panel's title shares.
/// Sixteen panel headings draw through here: thirteen of them via
/// [`panel_column`] below, and the Options menu, the Sort panel, and the
/// browse context menu directly, since each keeps its own tighter row spacing
/// and builds its [`Column`] around this text.
pub(super) fn panel_heading(title: &str) -> Text<'_> {
    Text::new(title)
        .size(PANEL_TEXT_SIZE)
        .color(theme::title_tape())
}

/// Starts the centered, tape-heading [`Column`] every modal panel opens with:
/// rows spaced by [`PANEL_ROW_SPACING`], centered on the panel's axis, holding
/// one [`panel_heading`]. Each panel pushes its own body onto what this
/// returns; thirteen headings start their content here — About, File info, its
/// Edit note box, Jump to time, Jump to File, the Save list, Rename list,
/// Add to list, Save preset, and Rename preset naming panels, Play URL,
/// Bookmarks, and Preferences — while the Options menu, the Sort panel, and the
/// browse context menu share [`panel_heading`] but not the spacing.
pub(super) fn panel_column(title: &str) -> Column<'_, Message> {
    Column::new()
        .spacing(PANEL_ROW_SPACING)
        .align_x(iced::alignment::Horizontal::Center)
        .push(panel_heading(title))
}

/// Stacks a transient panel holding `content` over `base`.
///
/// The panel is modal: a full-window [`MouseArea`] backdrop publishes `close`
/// on any press, while the centered [`bevel::raised_panel`] swallows presses on
/// its own chrome with [`Message::Ignored`] (both also capture the mouse wheel
/// the same way, so a scroll never reaches the base beneath). It reuses the
/// existing raised-chrome bevel, window face, and button styles; no state or
/// playback is touched here.
pub(super) fn modal_overlay<'a>(
    base: Element<'a, Message>,
    content: Column<'a, Message>,
    close: Message,
) -> Element<'a, Message> {
    let backdrop = MouseArea::new(
        Container::new(Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(BACKDROP.into()),
                ..container::Style::default()
            }),
    )
    .on_press(close)
    .on_scroll(|_| Message::Ignored);

    let panel =
        bevel::raised_panel(
            Container::new(content)
                .padding(16)
                .style(|_theme| container::Style {
                    background: Some(theme::window_background().into()),
                    ..container::Style::default()
                }),
        );
    let panel = Container::new(
        MouseArea::new(panel)
            .on_press(Message::Ignored)
            .on_scroll(|_| Message::Ignored),
    )
    .width(Length::Fill)
    .max_width(PANEL_MAX_WIDTH);

    Stack::new()
        .width(Length::Fill)
        .height(Length::Fill)
        .push(base)
        .push(backdrop)
        .push(Container::new(panel).center(Length::Fill))
        .into()
}

/// What a naming panel draws: its own wording plus the messages its controls
/// publish. Seven panels pass one to [`view_naming_panel`]: the Save list,
/// Rename list, Add to list, and Save preset panels, Play URL, and the File
/// info panel's Edit note box.
pub(super) struct NamingPanel {
    /// The heading drawn above the box, e.g. `SAVE PRESET`.
    pub heading: &'static str,
    /// The box's placeholder, e.g. `Preset name`.
    pub placeholder: &'static str,
    /// The box's widget id, so the panel can focus it on opening.
    pub input_id: &'static str,
    /// Publishes the typed name as the box changes.
    pub on_input: fn(String) -> Message,
    /// Publishes on `Save` and on Enter in the box.
    pub submit: Message,
    /// Publishes on `Delete`, or `None` for a panel that deletes nothing:
    /// the row then reads `Save` / `Close` and no `Delete` button is drawn.
    /// Both Save panels pass a message; Play URL and the Edit note box pass
    /// none.
    pub delete: Option<Message>,
    /// An extra labelled button drawn between `Save` and `Delete`, or `None`
    /// for the panels that need only the shared row. The Play URL panel uses
    /// it for `Bookmark`.
    pub extra: Option<(&'static str, Message)>,
    /// Publishes on `Close` and on the backdrop.
    pub close: Message,
}

/// Stacks the naming panel `panel` describes over `base`: the tape-colored
/// heading, a name box holding `name`, the inline `note` (when present) a
/// refused submit stored, and the `Save` / (`extra`, when the panel carries
/// one) / (`Delete`, when the panel carries one) / `Close` row, wrapped in
/// [`modal_overlay`] closing with the panel's own `close`. None of the seven
/// naming panels draws any of this itself; each only names its wording and
/// messages.
pub(super) fn view_naming_panel<'a>(
    panel: NamingPanel,
    base: Element<'a, Message>,
    name: &'a str,
    note: Option<&'a str>,
) -> Element<'a, Message> {
    view_naming_panel_with(panel, base, name, note, None)
}

/// Like [`view_naming_panel`], with `extra` content drawn after the note line
/// and before the button row. The `ADD TO LIST` panel uses it for its saved-list
/// pick list; the six other naming panels pass `None` through
/// [`view_naming_panel`] and draw only the shared rows.
pub(super) fn view_naming_panel_with<'a>(
    panel: NamingPanel,
    base: Element<'a, Message>,
    name: &'a str,
    note: Option<&'a str>,
    extra: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let NamingPanel {
        heading,
        placeholder,
        input_id,
        on_input,
        submit,
        delete,
        extra: extra_button,
        close,
    } = panel;
    let mut content = panel_column(heading).push(chrome_text_input(
        placeholder,
        name,
        input_id,
        on_input,
        submit.clone(),
    ));
    if let Some(note) = note {
        content = content.push(Text::new(note).color(theme::text()));
    }
    if let Some(extra) = extra {
        content = content.push(extra);
    }
    let mut row = Row::new().spacing(10).push(labeled_button("Save", submit));
    if let Some((label, message)) = extra_button {
        row = row.push(labeled_button(label, message));
    }
    if let Some(delete) = delete {
        row = row.push(labeled_button("Delete", delete));
    }
    content = content.push(row.push(labeled_button("Close", close.clone())));
    modal_overlay(base, content, close)
}
