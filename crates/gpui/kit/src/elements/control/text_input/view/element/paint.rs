use gpui::{
    App, AvailableSpace, Bounds, ContentMask, Element, ElementId, ElementInputHandler,
    GlobalElementId, InspectorElementId, LayoutId, PaintQuad, Pixels, Style, TextAlign, Window,
    point, px, relative, size,
};

use super::{TextElement, float::place};
use crate::{
    color,
    elements::control::text_input::view::layout::{TextLayout, ViewState},
    theme,
};

const SELECTION_OPACITY: f32 = 0.35;

pub(crate) struct Prepared {
    view: ViewState,
    grounds: Vec<PaintQuad>,
    selection: Vec<PaintQuad>,
    caret: PaintQuad,
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = Option<Prepared>;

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
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let (text, runs) = self.shown(window, cx);
        let (max, empty) = {
            let input = self.input.read(cx);
            (input.max_lines, input.content.is_empty())
        };
        let font = window.text_style().font_size.to_pixels(window.rem_size());
        let row = window.line_height();
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let id = window.request_measured_layout(style, move |known, available, window, _| {
            let width = known.width.or(match available.width {
                AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });
            let wrap = width.filter(|_| max > 1 && !empty);
            let layout = TextLayout::shape(text.clone(), &runs, font, wrap, row, window);
            let height = row * layout.rows().clamp(1, max);
            size(width.unwrap_or_default(), height)
        });
        (id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let (text, runs) = self.shown(window, cx);
        let input = self.input.read(cx);
        let (selected, cursor) = (input.selection(), input.cursor());
        let wrap = (input.is_multiline() && !input.content.is_empty()).then_some(bounds.size.width);
        let font = window.text_style().font_size.to_pixels(window.rem_size());
        let row = window.line_height();
        let layout = TextLayout::shape(text, &runs, font, wrap, row, window).masking(input);
        let scroll = self.scrolled(&layout, bounds, cx);
        let origin = point(bounds.origin.x - scroll.x, bounds.origin.y - scroll.y);
        if self.input.read(cx).floating.is_some() {
            self.input
                .update(cx, |input, cx| place(input, &layout, origin, window, cx));
        }
        let width = bounds.size.width.max(px(0.));
        let mut grounds = Vec::new();
        let shown = self.input.read(cx);
        for span in shown.spans.iter().filter(|_| !shown.content.is_empty()) {
            let Some(ground) = span.ground else {
                continue;
            };
            for mut quad in layout.selection_quads(&span.range, origin, width, ground) {
                quad.bounds.origin.x -= px(span.pad);
                quad.bounds.size.width += px(span.pad * 2.);
                grounds.push(quad.corner_radii(px(span.radius)));
            }
        }
        let theme = theme(cx);
        let ink = color(theme.accent).opacity(SELECTION_OPACITY);
        Some(Prepared {
            grounds,
            selection: layout.selection_quads(&selected, origin, width, ink),
            caret: layout.caret_quad(cursor, origin, color(theme.text)),
            view: ViewState {
                layout,
                origin,
                scroll,
            },
        })
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _state: &mut Self::RequestLayoutState,
        prepared: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus = self.input.read(cx).focus.clone();
        let handler = ElementInputHandler::new(bounds, self.input.clone());
        window.handle_input(&focus, handler, cx);
        let Some(prepared) = prepared.take() else {
            return;
        };
        window.with_content_mask(Some(ContentMask::clip(bounds)), |window| {
            for quad in prepared.grounds.into_iter().chain(prepared.selection) {
                window.paint_quad(quad);
            }
            let layout = &prepared.view.layout;
            let mut origin = prepared.view.origin;
            for line in layout.lines() {
                let row = layout.line_height();
                if let Err(error) = line.paint(origin, row, TextAlign::Left, None, window, cx) {
                    tracing::warn!(%error, "text input line not painted");
                }
                origin.y += line.size(row).height;
            }
            if focus.is_focused(window) {
                window.paint_quad(prepared.caret);
            }
        });
        self.input.update(cx, |input, _| input.view = prepared.view);
    }
}
