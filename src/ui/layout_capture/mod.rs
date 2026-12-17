//! Test-only harness for laying a widget tree out headlessly, reading the
//! text fragments it would draw, and dispatching mouse events at a point.
//!
//! `iced`'s `Element` API gives no way to read the text a tree carries, so the
//! harness lays the tree out under a fixed [`Limits`] and records every `text`
//! operation it performs with its absolute [`Rectangle`]. The same entry point
//! serves the null renderer and the headless tiny-skia renderer — the latter
//! measures text for real, so a test can assert where a label actually lands.
//!
//! Layout bugs previously needed a hand-run window measurement; a test can
//! now lay out the real root view and confirm the geometry offline.
//!
//! This module keeps the layout bounds and the capture entry points that lay
//! a tree out and apply the recording operations; the text recording and its
//! [`Operation`] live in `text`, the rendered-pixel queries in `pixels`, the
//! mouse-event dispatch in `events`, and the headless renderer seam that
//! measures text in software in `renderer`.

use iced::advanced::{
    Layout,
    layout::{Limits, Node},
    renderer::Headless,
    widget::{Tree, operation::Operation},
};
use iced::{Element, Rectangle, Size};

use self::text::CapturedText;

pub(crate) use self::events::{click_at, publish_at};
pub(crate) use self::pixels::PixelCapture;
pub(crate) use self::renderer::headless_renderer;
pub(crate) use self::text::TextCapture;

mod events;
mod pixels;
mod renderer;
mod text;

/// The bounds every captured tree is laid out in.
pub(crate) fn limits() -> Limits {
    Limits::new(Size::ZERO, Size::new(1000.0, 1000.0))
}

/// The main window's default bounds, for a capture that must prove a view
/// fits the real window rather than the generous [`limits`] square.
pub(crate) fn window_limits() -> Limits {
    Limits::new(Size::ZERO, Size::new(1024.0, 768.0))
}

/// Lays `element` out under [`limits`], returning its state tree and resolved
/// layout node so a test can run one or more widget operations over the same
/// layout.
pub(crate) fn layout_tree<'a, Message, Theme, Renderer>(
    element: &mut Element<'a, Message, Theme, Renderer>,
    renderer: &Renderer,
) -> (Tree, Node)
where
    Renderer: iced::advanced::Renderer,
{
    layout_tree_in(element, renderer, limits())
}

/// Lays `element` out under `bounds`, returning its state tree and resolved
/// layout node.
fn layout_tree_in<'a, Message, Theme, Renderer>(
    element: &mut Element<'a, Message, Theme, Renderer>,
    renderer: &Renderer,
    bounds: Limits,
) -> (Tree, Node)
where
    Renderer: iced::advanced::Renderer,
{
    let mut tree = Tree::new(element.as_widget());
    let node = element.as_widget_mut().layout(&mut tree, renderer, &bounds);
    (tree, node)
}

/// Applies `operation` to `element`'s already laid-out `tree` and `node`.
pub(crate) fn apply_operation<'a, Message, Theme, Renderer>(
    element: &mut Element<'a, Message, Theme, Renderer>,
    renderer: &Renderer,
    tree: &mut Tree,
    node: &Node,
    operation: &mut dyn Operation,
) where
    Renderer: iced::advanced::Renderer,
{
    element
        .as_widget_mut()
        .operate(tree, Layout::new(node), renderer, operation);
}

/// Lays `element` out under [`limits`] and applies `operation` to its tree.
pub(crate) fn operate<'a, Message, Theme, Renderer>(
    element: &mut Element<'a, Message, Theme, Renderer>,
    renderer: &Renderer,
    operation: &mut dyn Operation,
) where
    Renderer: iced::advanced::Renderer,
{
    let (mut tree, node) = layout_tree(element, renderer);
    apply_operation(element, renderer, &mut tree, &node, operation);
}

/// Lays `element` out under [`limits`] and records its draw operations,
/// returning the state tree, the resolved layout node, and the text fragments
/// plus root size. Both capture entry points start from this same tree, node,
/// and text capture; the pixel variant then also draws the laid-out tree.
fn layout_and_capture<'a, Message, Theme, Renderer>(
    element: &mut Element<'a, Message, Theme, Renderer>,
    renderer: &Renderer,
) -> (Tree, Node, TextCapture)
where
    Renderer: iced::advanced::Renderer,
{
    layout_and_capture_in(element, renderer, limits())
}

/// Lays `element` out under `bounds` and records its draw operations, returning
/// the state tree, the resolved layout node, and the text fragments plus root
/// size.
fn layout_and_capture_in<'a, Message, Theme, Renderer>(
    element: &mut Element<'a, Message, Theme, Renderer>,
    renderer: &Renderer,
    bounds: Limits,
) -> (Tree, Node, TextCapture)
where
    Renderer: iced::advanced::Renderer,
{
    let (mut tree, node) = layout_tree_in(element, renderer, bounds);
    let size = node.size();
    let mut captured = CapturedText::default();
    apply_operation(element, renderer, &mut tree, &node, &mut captured);
    (tree, node, captured.into_capture(size))
}

/// Lays `element` out under [`limits`] with `renderer` and returns the text
/// fragments it would draw plus its resolved root size.
pub(crate) fn capture_text<'a, Message, Theme, Renderer>(
    element: &mut Element<'a, Message, Theme, Renderer>,
    renderer: &Renderer,
) -> TextCapture
where
    Renderer: iced::advanced::Renderer,
{
    let (_tree, _node, capture) = layout_and_capture(element, renderer);
    capture
}

/// Like [`capture_text`], but lays the tree out at the main window's default
/// 1024×768 bounds so a test can prove a view fits the real window.
pub(crate) fn capture_text_in_window<'a, Message, Theme, Renderer>(
    element: &mut Element<'a, Message, Theme, Renderer>,
    renderer: &Renderer,
) -> TextCapture
where
    Renderer: iced::advanced::Renderer,
{
    let (_tree, _node, capture) = layout_and_capture_in(element, renderer, window_limits());
    capture
}

/// Lays `element` out and draws it with `renderer`, returning the text
/// fragments it would draw, the RGBA pixels it actually paints, and the root
/// size. A test can use the rendered pixels to check a label's color, which
/// the text operation alone does not carry.
pub(crate) fn capture_text_and_pixels<'a, Message, Theme, Renderer>(
    element: &mut Element<'a, Message, Theme, Renderer>,
    renderer: &mut Renderer,
    theme: &Theme,
) -> (TextCapture, PixelCapture)
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer + Headless,
{
    let (tree, node, capture) = layout_and_capture(element, renderer);

    let style = iced::advanced::renderer::Style {
        text_color: iced::Color::BLACK,
    };
    let viewport = Rectangle::with_size(node.size());
    element.as_widget().draw(
        &tree,
        renderer,
        theme,
        &style,
        Layout::new(&node),
        iced::mouse::Cursor::Unavailable,
        &viewport,
    );

    let size = capture.size();
    let pixel_size = Size::new(size.width.ceil() as u32, size.height.ceil() as u32);
    let pixels = renderer.screenshot(pixel_size, 1.0, iced::Color::TRANSPARENT);
    (capture, PixelCapture::new(pixels, pixel_size))
}
