//! A cached row element: rebuilds its contents only when its dependency
//! changes.
//!
//! The browse list is the heaviest part of the view tree, and iced rebuilds
//! the whole screen on every message — including the position and spectrum
//! polls while a preview plays. A row's widgets depend only on the list's
//! identity and epoch — which also revises its cached titles and labels — its position,
//! whether it is playing, and whether it is selected; a poll reply changes
//! none of those, so rebuilding every row for it throws away identical
//! widgets. [`LazyRow`] keeps the built element in the widget tree and reuses
//! it while its dependency is unchanged.
//!
//! This is a small non-overlay copy of iced's `lazy` widget, which the crate
//! does not enable. Two row lists share it — the browse list, whose rows are
//! buttons with text, and the Jump to File panel's match list (see
//! `views::jump_file`), whose element is a `Column` of such buttons — as does
//! the LCD's visualizer row (see `views::now_playing::visualizer`), whose
//! element is a fixed-height `Row` that changes only when the spectrum does.
//! None of them opens an overlay, so the `overlay` method returns `None` and
//! documents that restriction rather than carrying iced's self-referencing
//! overlay support.

use std::cell::RefCell;
use std::marker::PhantomData;
use std::rc::Rc;

use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer,
    widget::tree::{self, Tree},
};
use iced::{Element, Event, Length, Rectangle, Size, Vector};

/// The shared cell holding the built element: the widget and its tree state
/// both point at it so a reused row can hand its element to the next view.
type CachedElement<Message, Theme, Renderer> =
    Rc<RefCell<Option<Element<'static, Message, Theme, Renderer>>>>;

/// A widget that builds its `view` from `dependency` once and reuses the
/// built element until the dependency changes.
pub(in crate::ui::views) struct LazyRow<Message, Theme, Renderer, Dependency, Build>
where
    Renderer: iced::advanced::Renderer,
{
    dependency: Dependency,
    // The view builder is stored inline rather than boxed: a browse list
    // builds one row per song on every refresh, and a box per row would be a
    // heap allocation per row even when the row's cache hits and the builder
    // never runs.
    view: Build,
    element: RefCell<Option<CachedElement<Message, Theme, Renderer>>>,
    /// The size reported before the element is built, standing in for the
    /// element's own hint during the parent's `push`.
    unbuilt: Size<Length>,
}

impl<Message, Theme, Renderer, Dependency, Build>
    LazyRow<Message, Theme, Renderer, Dependency, Build>
where
    Renderer: iced::advanced::Renderer,
{
    /// The size a row reports before its element is built: a browse row
    /// button is full-width and content-height.
    const UNBUILT_SIZE: Size<Length> = Size {
        width: Length::Fill,
        height: Length::Shrink,
    };

    /// Creates a row whose element is `view(&dependency)`, rebuilt only when
    /// the dependency changes.
    pub(in crate::ui::views) fn new(dependency: Dependency, view: Build) -> Self {
        Self::with_size_hint(dependency, Self::UNBUILT_SIZE, view)
    }

    /// [`Self::new`] for a cached element that is not a browse button: the
    /// widget reports `unbuilt` until its element is built, so the parent's
    /// size hint matches the uncached element's own. A full-width,
    /// content-height browse row keeps [`Self::UNBUILT_SIZE`]; a fixed-height
    /// row such as the LCD's visualizer passes its real shape instead.
    pub(in crate::ui::views) fn with_size_hint(
        dependency: Dependency,
        unbuilt: Size<Length>,
        view: Build,
    ) -> Self {
        Self {
            dependency,
            view,
            element: RefCell::new(None),
            unbuilt,
        }
    }

    fn with_element<T>(
        &self,
        f: impl FnOnce(&Element<'_, Message, Theme, Renderer>) -> T,
    ) -> Option<T> {
        let element = self.element.borrow();
        let cell = element.as_ref()?;
        let element = cell.borrow();
        let element = element.as_ref()?;
        Some(f(element))
    }

    fn with_element_mut<T>(
        &self,
        f: impl FnOnce(&mut Element<'_, Message, Theme, Renderer>) -> T,
    ) -> Option<T> {
        let element = self.element.borrow();
        let cell = element.as_ref()?;
        let mut element = cell.borrow_mut();
        let element = element.as_mut()?;
        Some(f(element))
    }
}

// Counts row layouts the current test thread resolves, so a test can prove an
// unchanged row reuses the node it already laid out instead of measuring its
// text again.
#[cfg(test)]
thread_local! {
    static LAYOUT_COMPUTATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many row layouts the current test thread has resolved. Test-only.
#[cfg(test)]
pub(in crate::ui::views) fn layout_computation_count() -> usize {
    LAYOUT_COMPUTATIONS.with(std::cell::Cell::get)
}

/// The element, dependency, and last layout kept in the widget tree between
/// views. Comparing the stored dependency is cheaper than hashing the new
/// one: a browse list has one key per row, and the hasher's rounds dominated
/// a poll's diff of a large list. Keeping the key costs a few words
/// per row and cannot collide, so a changed dependency always rebuilds.
struct Internal<Message, Theme, Renderer, Dependency> {
    element: CachedElement<Message, Theme, Renderer>,
    dependency: Dependency,
    layout: Option<CachedLayout>,
}

/// The limits a cached layout was resolved under: a row's layout depends only
/// on its built element (which the dependency covers) and the limits the
/// parent hands it. A browse list's rows all receive the same limits on every
/// refresh of an unchanged viewport, so the resolved node can be reused
/// without laying the row's text out again.
#[derive(Clone, Copy, PartialEq)]
struct LimitsKey {
    min: Size,
    max: Size,
    compression: Size<bool>,
}

impl LimitsKey {
    fn of(limits: &layout::Limits) -> Self {
        Self {
            min: limits.min(),
            max: limits.max(),
            compression: limits.compression(),
        }
    }
}

/// A row's resolved layout and the limits it was resolved under.
struct CachedLayout {
    limits: LimitsKey,
    node: layout::Node,
}

impl<Message, Theme, Renderer, Dependency, Build> Widget<Message, Theme, Renderer>
    for LazyRow<Message, Theme, Renderer, Dependency, Build>
where
    Build: Fn(&Dependency) -> Element<'static, Message, Theme, Renderer>,
    Dependency: Clone + PartialEq + 'static,
    Message: 'static,
    Theme: 'static,
    Renderer: iced::advanced::Renderer + 'static,
{
    fn tag(&self) -> tree::Tag {
        // The dependency type identifies the list this widget belongs to; the
        // builder's output is always an `Element`, so it adds no identity.
        struct Tag<T>(PhantomData<fn(T)>);
        tree::Tag::of::<Tag<Dependency>>()
    }

    fn state(&self) -> tree::State {
        let element = Rc::new(RefCell::new(Some((self.view)(&self.dependency))));
        *self.element.borrow_mut() = Some(element.clone());
        tree::State::new(Internal {
            element,
            dependency: self.dependency.clone(),
            layout: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.with_element(|element| vec![Tree::new(element.as_widget())])
            .unwrap_or_default()
    }

    fn diff(&self, tree: &mut Tree) {
        let current = tree
            .state
            .downcast_mut::<Internal<Message, Theme, Renderer, Dependency>>();
        if current.dependency == self.dependency {
            *self.element.borrow_mut() = Some(current.element.clone());
            return;
        }
        current.dependency = self.dependency.clone();
        // The built element changed, so its previous layout no longer applies.
        current.layout = None;
        let element = Rc::new(RefCell::new(Some((self.view)(&self.dependency))));
        current.element = element.clone();
        *self.element.borrow_mut() = Some(element);
        let _ = self.with_element(|element| {
            tree.diff_children(std::slice::from_ref(&element.as_widget()));
        });
    }

    fn size(&self) -> Size<Length> {
        self.with_element(|element| element.as_widget().size())
            .unwrap_or(self.unbuilt)
    }

    fn size_hint(&self) -> Size<Length> {
        // `Column::push` asks a child's hint before any tree exists, so this
        // must name the element's own size instead of waiting for the one
        // `state` builds. A browse row is full-width and content-height; a
        // cached fixed-height element passes its own hint to
        // [`LazyRow::with_size_hint`].
        self.with_element(|element| element.as_widget().size_hint())
            .unwrap_or(self.unbuilt)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits_key = LimitsKey::of(limits);
        let cached = tree
            .state
            .downcast_ref::<Internal<Message, Theme, Renderer, Dependency>>();
        if let Some(cached_layout) = cached.layout.as_ref()
            && cached_layout.limits == limits_key
        {
            return cached_layout.node.clone();
        }
        let node = self
            .with_element_mut(|element| {
                element
                    .as_widget_mut()
                    .layout(&mut tree.children[0], renderer, limits)
            })
            .unwrap_or_else(|| layout::Node::new(Size::ZERO));
        #[cfg(test)]
        LAYOUT_COMPUTATIONS.with(|count| count.set(count.get() + 1));
        let cached = tree
            .state
            .downcast_mut::<Internal<Message, Theme, Renderer, Dependency>>();
        cached.layout = Some(CachedLayout {
            limits: limits_key,
            node: node.clone(),
        });
        node
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn iced::advanced::widget::Operation,
    ) {
        let _ = self.with_element_mut(|element| {
            element
                .as_widget_mut()
                .operate(&mut tree.children[0], layout, renderer, operation);
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let _ = self.with_element_mut(|element| {
            element.as_widget_mut().update(
                &mut tree.children[0],
                event,
                layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        });
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.with_element(|element| {
            element.as_widget().mouse_interaction(
                &tree.children[0],
                layout,
                cursor,
                viewport,
                renderer,
            )
        })
        .unwrap_or_default()
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let _ = self.with_element(|element| {
            element.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );
        });
    }

    fn overlay<'b>(
        &'b mut self,
        _tree: &'b mut Tree,
        _layout: Layout<'b>,
        _renderer: &Renderer,
        _viewport: &Rectangle,
        _translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        // A browse row is a button with text and never opens an overlay; a
        // cached element that did would need iced's `lazy` widget instead.
        None
    }
}

impl<'a, Message, Theme, Renderer, Dependency, Build>
    From<LazyRow<Message, Theme, Renderer, Dependency, Build>>
    for Element<'a, Message, Theme, Renderer>
where
    Build: Fn(&Dependency) -> Element<'static, Message, Theme, Renderer> + 'a,
    Message: 'static,
    Theme: 'static,
    Dependency: Clone + PartialEq + 'static + 'a,
    Renderer: iced::advanced::Renderer + 'static,
{
    fn from(lazy: LazyRow<Message, Theme, Renderer, Dependency, Build>) -> Self {
        Self::new(lazy)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use iced::advanced::Widget;

    use super::*;
    use crate::ui::Message;

    /// A row whose element build count is observable, so the test can prove a
    /// diff with an unchanged dependency reuses the element.
    fn row(
        builds: Rc<Cell<usize>>,
        dependency: u64,
    ) -> impl Widget<Message, iced::Theme, iced::Renderer> {
        LazyRow::new(dependency, move |_: &u64| {
            builds.set(builds.get() + 1);
            iced::widget::Text::new("row").into()
        })
    }

    #[test]
    fn reuses_the_element_until_the_dependency_changes() {
        let builds = Rc::new(Cell::new(0));
        let first = row(Rc::clone(&builds), 1);
        let mut tree = Tree::new(&first as &dyn Widget<Message, iced::Theme, iced::Renderer>);
        assert_eq!(builds.get(), 1, "the first view builds the row once");

        let same = row(Rc::clone(&builds), 1);
        tree.diff(&same as &dyn Widget<Message, iced::Theme, iced::Renderer>);
        assert_eq!(builds.get(), 1, "an unchanged dependency reuses the row");

        let changed = row(Rc::clone(&builds), 2);
        tree.diff(&changed as &dyn Widget<Message, iced::Theme, iced::Renderer>);
        assert_eq!(builds.get(), 2, "a changed dependency rebuilds the row");
    }

    // `Column::push` asks for a child's hint before any tree exists, so the
    // unbuilt fallback must report a full-width, content-height size. A
    // shrink-width fallback would collapse the list's column before its rows
    // are ever built.
    #[test]
    fn an_unbuilt_row_reports_a_full_width_content_height_hint() {
        let builds = Rc::new(Cell::new(0));
        let lazy = row(Rc::clone(&builds), 1);

        assert_eq!(
            lazy.size_hint(),
            Size {
                width: Length::Fill,
                height: Length::Shrink,
            }
        );
        assert_eq!(
            builds.get(),
            0,
            "asking for the hint must not build the row"
        );
    }

    // A cached element that is not a browse button carries its own unbuilt
    // hint, so a parent `push` sees the shape the element will have. The
    // LCD's visualizer row is fixed-height and shrink-width; reporting the
    // browse button's hint there would give the parent a different height.
    #[test]
    fn a_custom_unbuilt_hint_is_reported_until_the_element_is_built() {
        let builds = Rc::new(Cell::new(0));
        let unbuilt = Size {
            width: Length::Shrink,
            height: Length::Fixed(24.0),
        };
        let counter = Rc::clone(&builds);
        let lazy: LazyRow<Message, iced::Theme, iced::Renderer, u64, _> =
            LazyRow::with_size_hint(1_u64, unbuilt, move |_: &u64| {
                counter.set(counter.get() + 1);
                let row: Element<'static, Message, iced::Theme, iced::Renderer> =
                    iced::widget::Row::new().height(Length::Fixed(24.0)).into();
                row
            });

        assert_eq!(lazy.size_hint(), unbuilt);
        assert_eq!(
            builds.get(),
            0,
            "asking for the hint must not build the row"
        );
    }
}
