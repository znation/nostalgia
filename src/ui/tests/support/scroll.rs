//! Captures the browse-list scroll operations a task emits and asserts that a
//! task scrolls only the browse list id.

use super::super::*;
use super::{TASK_TIMEOUT, await_or_timeout};

/// The browse-list scroll operations a task emitted: a relative snap-to-top,
/// an absolute scroll-to-row, and a relative page scroll are captured
/// separately, so a test pins which one an arm schedules (and that it
/// schedules no other).
#[derive(Default)]
pub(in crate::ui::tests) struct BrowseScrollEffects {
    pub(in crate::ui::tests) snapped:
        Option<iced::advanced::widget::operation::scrollable::RelativeOffset<Option<f32>>>,
    pub(in crate::ui::tests) scrolled:
        Option<iced::advanced::widget::operation::scrollable::AbsoluteOffset<Option<f32>>>,
    pub(in crate::ui::tests) scrolled_by:
        Option<iced::advanced::widget::operation::scrollable::AbsoluteOffset>,
}

impl BrowseScrollEffects {
    /// Whether the capture recorded any browse scroll effect.
    pub(in crate::ui::tests) fn any(&self) -> bool {
        self.snapped.is_some() || self.scrolled.is_some() || self.scrolled_by.is_some()
    }
}

/// Applies an iced widget operation to a capture under `id` and returns the
/// browse scroll effects it produced. An operation aimed at another id must
/// produce none, so each caller checks the unrelated id too.
pub(in crate::ui::tests) fn browse_scroll_effects_by(
    operation: &mut dyn iced::advanced::widget::Operation<()>,
    id: &iced::advanced::widget::Id,
    bounds: iced::Rectangle,
    translation: iced::Vector,
) -> BrowseScrollEffects {
    use iced::advanced::widget::operation::scrollable::{
        AbsoluteOffset, RelativeOffset, Scrollable as ScrollableOperation,
    };

    #[derive(Default)]
    struct Capture {
        effects: BrowseScrollEffects,
    }

    impl ScrollableOperation for Capture {
        fn snap_to(&mut self, offset: RelativeOffset<Option<f32>>) {
            self.effects.snapped = Some(offset);
        }

        fn scroll_to(&mut self, offset: AbsoluteOffset<Option<f32>>) {
            self.effects.scrolled = Some(offset);
        }

        fn scroll_by(
            &mut self,
            offset: AbsoluteOffset,
            _bounds: iced::Rectangle,
            _content_bounds: iced::Rectangle,
        ) {
            self.effects.scrolled_by = Some(offset);
        }
    }

    let mut capture = Capture::default();
    operation.scrollable(
        Some(id),
        bounds,
        iced::Rectangle::default(),
        translation,
        &mut capture,
    );
    capture.effects
}

/// Drives `task` until it runs a browse-list scroll operation, returning the
/// effects it captured, or until the task ends with none. A batched browse
/// fetch (or a batched stepping selection) and its scroll effect are separate
/// stream actions, so the operation is captured under the browse list's id and
/// under an unrelated id: only the first may produce an effect. The task may
/// emit non-widget actions first, so they are skipped rather than treated as
/// the scroll.
pub(in crate::ui::tests) async fn browse_scroll_effects(
    task: Task<Message>,
    what: &str,
) -> BrowseScrollEffects {
    browse_scroll_effects_in(
        task,
        what,
        iced::Rectangle::default(),
        iced::Vector::default(),
    )
    .await
}

/// Like [`browse_scroll_effects`], but the list reports a viewport of
/// `viewport_height` scrolled to `scroll_top`, for operations that read them.
pub(in crate::ui::tests) async fn browse_scroll_effects_at(
    task: Task<Message>,
    what: &str,
    viewport_height: f32,
    scroll_top: f32,
) -> BrowseScrollEffects {
    let bounds = iced::Rectangle {
        height: viewport_height,
        ..iced::Rectangle::default()
    };
    browse_scroll_effects_in(task, what, bounds, iced::Vector::new(0.0, scroll_top)).await
}

/// Drains `task`'s stream until a widget operation scrolls the browse list, and
/// returns the scroll effects found (`what` names the task in a failure,
/// `bounds` and `translation` are the list's captured bounds and offset). Every
/// operation is replayed against a foreign widget id and asserted to scroll
/// nothing, so a stray scroll of another list fails; a stream that yields no
/// matching operation before the timeout reports none.
pub(in crate::ui::tests) async fn browse_scroll_effects_in(
    task: Task<Message>,
    what: &str,
    bounds: iced::Rectangle,
    translation: iced::Vector,
) -> BrowseScrollEffects {
    use futures::StreamExt;
    use iced::advanced::widget::Id;

    let mut stream = iced_runtime::task::into_stream(task)
        .unwrap_or_else(|| panic!("{what} must schedule a task"));
    loop {
        let Some(action) = await_or_timeout(what, TASK_TIMEOUT, stream.next()).await else {
            return BrowseScrollEffects::default();
        };
        let iced_runtime::Action::Widget(mut operation) = action else {
            continue;
        };
        let matching = browse_scroll_effects_by(
            &mut operation,
            &Id::new(BROWSE_LIST_ID),
            bounds,
            translation,
        );
        let unrelated = browse_scroll_effects_by(
            &mut operation,
            &Id::new("not-the-browse-list"),
            bounds,
            translation,
        );
        assert!(
            !unrelated.any(),
            "{what} must scroll only the browse list id"
        );
        if matching.any() {
            return matching;
        }
    }
}

/// Drives `task` until it runs an iced scroll operation and asserts that
/// operation snaps the browse list to `offset`. This distinguishes the real
/// scroll task from any other follow-up work a navigation arm might schedule,
/// and pins that the same arm does not also scroll to a row.
pub(in crate::ui::tests) async fn assert_task_snaps_browse_list_to(
    offset: iced::advanced::widget::operation::scrollable::RelativeOffset<Option<f32>>,
    task: Task<Message>,
    what: &str,
) {
    let effects = browse_scroll_effects(task, what).await;
    assert_eq!(
        effects.snapped,
        Some(offset),
        "{what} must snap the browse list to the expected row"
    );
    assert_eq!(
        effects.scrolled, None,
        "{what} must not scroll the browse list to a row"
    );
    assert_eq!(
        effects.scrolled_by, None,
        "{what} must not scroll the browse list by a page"
    );
}

/// Drives `task` until it runs an iced scroll operation and asserts that
/// operation snaps the browse list to its first row.
pub(in crate::ui::tests) async fn assert_task_snaps_browse_list_to_top(
    task: Task<Message>,
    what: &str,
) {
    use iced::advanced::widget::operation::scrollable::RelativeOffset;

    assert_task_snaps_browse_list_to(RelativeOffset::START.into(), task, what).await;
}

/// Drives `task` until it runs an iced scroll operation and asserts that
/// operation snaps the browse list to its last row.
pub(in crate::ui::tests) async fn assert_task_snaps_browse_list_to_end(
    task: Task<Message>,
    what: &str,
) {
    use iced::advanced::widget::operation::scrollable::RelativeOffset;

    assert_task_snaps_browse_list_to(RelativeOffset::END.into(), task, what).await;
}

/// Drives `task` until it runs an iced scroll operation and asserts that
/// operation reveals the browse row at absolute offset `expected` in a list
/// reporting `viewport_height` scrolled to `scroll_top`.
pub(in crate::ui::tests) async fn assert_task_reveals_browse_row(
    task: Task<Message>,
    what: &str,
    viewport_height: f32,
    scroll_top: f32,
    expected: f32,
) {
    use iced::advanced::widget::operation::scrollable::AbsoluteOffset;

    let effects = browse_scroll_effects_at(task, what, viewport_height, scroll_top).await;
    assert_eq!(
        effects.scrolled,
        Some(AbsoluteOffset {
            x: None,
            y: Some(expected),
        }),
        "{what} must scroll only as far as needed to reveal its row"
    );
    assert_eq!(
        effects.snapped, None,
        "{what} must not snap the browse list to the top"
    );
    assert_eq!(
        effects.scrolled_by, None,
        "{what} must not scroll the browse list by a page"
    );
}

/// Drives `task` until it runs an iced scroll operation and asserts that
/// operation scrolls the browse list by `expected_y` pixels from its current
/// offset, without snapping or scrolling to an absolute row.
pub(in crate::ui::tests) async fn assert_task_scrolls_browse_list_by(
    task: Task<Message>,
    what: &str,
    expected_y: f32,
) {
    use iced::advanced::widget::operation::scrollable::AbsoluteOffset;

    let effects = browse_scroll_effects(task, what).await;
    assert_eq!(
        effects.scrolled_by,
        Some(AbsoluteOffset {
            x: 0.0,
            y: expected_y,
        }),
        "{what} must scroll the browse list by {expected_y} pixels"
    );
    assert_eq!(
        effects.snapped, None,
        "{what} must not snap the browse list to the top"
    );
    assert_eq!(
        effects.scrolled, None,
        "{what} must not scroll the browse list to a row"
    );
}

/// Drives `task` until it runs an iced widget operation and returns it, so a
/// test can apply the operation to a laid-out widget tree.
pub(in crate::ui::tests) async fn widget_operation(
    task: Task<Message>,
    what: &str,
) -> Box<dyn iced::advanced::widget::Operation> {
    use futures::StreamExt;

    let mut stream = iced_runtime::task::into_stream(task)
        .unwrap_or_else(|| panic!("{what} must schedule a task"));
    loop {
        let Some(action) = await_or_timeout(what, TASK_TIMEOUT, stream.next()).await else {
            panic!("{what} task ended without a widget operation");
        };
        if let iced_runtime::Action::Widget(operation) = action {
            return operation;
        }
    }
}

/// Drives `task` to its end and asserts it never scrolls the browse list,
/// neither to the top nor to a row.
pub(in crate::ui::tests) async fn assert_task_scrolls_nothing(task: Task<Message>, what: &str) {
    let effects = browse_scroll_effects(task, what).await;
    assert_eq!(
        effects.scrolled, None,
        "{what} must not scroll the browse list to a row"
    );
    assert_eq!(
        effects.snapped, None,
        "{what} must not snap the browse list to the top"
    );
    assert_eq!(
        effects.scrolled_by, None,
        "{what} must not scroll the browse list by a page"
    );
}
