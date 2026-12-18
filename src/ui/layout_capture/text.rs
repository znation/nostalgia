//! The text fragments a laid-out tree draws: the capture struct the harness
//! hands back, the recording [`Operation`] that fills it, and the conversion
//! the capture entry points use.

use iced::advanced::widget::{Id, operation::Operation};
use iced::{Rectangle, Size};

/// The text fragments a laid-out tree draws and the resolved root size.
#[derive(Debug, Default)]
pub(crate) struct TextCapture {
    fragments: Vec<(String, Rectangle)>,
    size: Size,
}

impl TextCapture {
    /// The fragments in draw order, each with its absolute bounds.
    pub(crate) fn fragments(&self) -> &[(String, Rectangle)] {
        &self.fragments
    }

    /// The fragments' text in draw order.
    pub(crate) fn texts(&self) -> impl Iterator<Item = &str> {
        self.fragments.iter().map(|(text, _)| text.as_str())
    }

    /// The root's resolved size under the harness's [`limits`](super::limits).
    pub(crate) fn size(&self) -> Size {
        self.size
    }

    /// The bounds of `label`'s first fragment.
    ///
    /// Panics with every captured fragment when the label was not drawn, so a
    /// missing control shows what the tree drew instead.
    pub(crate) fn find(&self, label: &str) -> Rectangle {
        self.fragments
            .iter()
            .find(|(text, _)| text == label)
            .map(|(_, bounds)| *bounds)
            .unwrap_or_else(|| {
                panic!(
                    "no {label} text fragment was drawn: {:?}",
                    self.texts().collect::<Vec<_>>()
                )
            })
    }
}

/// The recording [`Operation`]: it collects the text fragments a laid-out tree
/// draws, and [`CapturedText::into_capture`] resolves them into a
/// [`TextCapture`] under the root size.
#[derive(Default)]
pub(crate) struct CapturedText(Vec<(String, Rectangle)>);

impl CapturedText {
    /// The `TextCapture` this operation recorded, under the tree's resolved
    /// root `size`.
    pub(crate) fn into_capture(self, size: Size) -> TextCapture {
        TextCapture {
            fragments: self.0,
            size,
        }
    }
}

impl Operation for CapturedText {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text(&mut self, _id: Option<&Id>, bounds: Rectangle, text: &str) {
        self.0.push((text.to_string(), bounds));
    }
}

#[cfg(test)]
mod tests {
    use iced::{Element, Size};

    use super::super::{capture_text, headless_renderer};

    fn two_label_column() -> Element<'static, (), iced::Theme, iced::Renderer> {
        iced::widget::container(
            iced::widget::Column::new()
                .push(iced::widget::Text::new("alpha"))
                .push(iced::widget::Text::new("beta")),
        )
        .width(iced::Length::Fixed(200.0))
        .height(iced::Length::Fixed(100.0))
        .into()
    }

    // The harness itself: a known fixed-size column must report both labels in
    // draw order, a root size equal to the fixed container, and bounds that
    // place the second label below the first. A broken capture would fail
    // here directly instead of as a confusing geometry assertion elsewhere.
    #[test]
    fn capture_text_returns_fragments_with_bounds_and_the_root_size() {
        let renderer = headless_renderer();
        let mut element = two_label_column();
        let capture = capture_text(&mut element, &renderer);

        assert_eq!(capture.texts().collect::<Vec<_>>(), vec!["alpha", "beta"]);
        assert_eq!(capture.size(), Size::new(200.0, 100.0));

        let alpha = capture.find("alpha");
        let beta = capture.find("beta");
        assert!(
            beta.y >= alpha.y + alpha.height,
            "beta must sit below alpha: {alpha:?}, {beta:?}"
        );
    }

    // A missing label names every fragment the tree did draw, so a failing
    // geometry test points at what the tree actually rendered.
    #[test]
    #[should_panic(expected = "alpha")]
    fn find_lists_the_captured_fragments_when_a_label_is_missing() {
        let renderer = headless_renderer();
        let mut element = two_label_column();
        let capture = capture_text(&mut element, &renderer);

        capture.find("missing");
    }
}
