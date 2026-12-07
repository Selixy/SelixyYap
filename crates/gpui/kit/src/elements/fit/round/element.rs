use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels,
    ShapedLine, Style, TextStyle, Window, point, size,
};

use super::text::RoundText;

impl Element for RoundText {
    type RequestLayoutState = (ShapedLine, TextStyle, Pixels);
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
        let style = window.text_style();
        let line = self.shaped(&style, window);
        let row = window.line_height();
        let width = line.width.round();
        let id =
            window.request_measured_layout(Style::default(), move |_, _, _, _| size(width, row));
        (id, (line, style, row))
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _state: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (line, style, row) = state;
        let color = window.text_style().color;
        if style.color != color {
            style.color = color;
            *line = self.shaped(style, window);
        }
        line.paint(point(bounds.origin.x, bounds.origin.y), *row, window, cx)
            .ok();
    }
}
