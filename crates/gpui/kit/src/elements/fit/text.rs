use std::{cell::Cell, ops::Range, rc::Rc};

use gpui::{
    App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, HighlightStyle,
    InspectorElementId, IntoElement, LayoutId, Pixels, SharedString, Style, Window, point, px,
    relative, size,
};

use super::line::Line;

pub struct FitText {
    words: Line,
    fallback: Line,
    reserve: Pixels,
    strong: HighlightStyle,
}

impl FitText {
    pub fn new(
        words: impl Into<SharedString>,
        marks: Vec<Range<usize>>,
        fallback: impl Into<SharedString>,
        fallback_marks: Vec<Range<usize>>,
    ) -> Self {
        Self {
            words: Line {
                text: words.into(),
                marks,
            },
            fallback: Line {
                text: fallback.into(),
                marks: fallback_marks,
            },
            reserve: px(0.),
            strong: HighlightStyle::default(),
        }
    }

    pub fn reserve(mut self, reserve: Pixels) -> Self {
        self.reserve = reserve;
        self
    }

    pub fn strong(mut self, strong: HighlightStyle) -> Self {
        self.strong = strong;
        self
    }
}

impl IntoElement for FitText {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for FitText {
    type RequestLayoutState = Rc<Cell<bool>>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector: Option<&InspectorElementId>,
        window: &mut Window,
        _cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let overflow = Rc::new(Cell::new(false));
        let flag = overflow.clone();
        let base = window.text_style();
        let row = window.line_height();
        let (words, reserve, strong) = (self.words.clone(), self.reserve, self.strong);
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let id = window.request_measured_layout(style, move |known, available, window, _| {
            let full = words.width(&base, strong, window);
            let width = known.width.or(match available.width {
                AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });
            flag.set(width.is_some_and(|width| full + reserve > width));
            size(width.unwrap_or(full), row)
        });
        (id, overflow)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _overflow: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        overflow: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let line = if overflow.get() {
            &self.fallback
        } else {
            &self.words
        };
        let shaped = line.shape(&window.text_style(), self.strong, window);
        let row = window.line_height();
        shaped
            .paint(point(bounds.origin.x, bounds.origin.y), row, window, cx)
            .ok();
    }
}
