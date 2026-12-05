use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::{Glyph, Icon, Listener, color, metrics, theme};

#[derive(IntoElement)]
pub struct EscapeButton {
    id: ElementId,
    label: SharedString,
    click: Option<Listener<ClickEvent>>,
}

impl EscapeButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            click: None,
        }
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(std::rc::Rc::new(click));
        self
    }
}

impl RenderOnce for EscapeButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let (rest, lit, hover) = (
            color(theme.secondary),
            color(theme.text),
            color(theme.hover),
        );
        let mut circle = div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .size(px(metrics::ESCAPE_SIZE))
            .rounded_full()
            .border(px(metrics::BORDER_STRONG))
            .border_color(rest)
            .text_color(rest)
            .cursor_pointer()
            .hover(move |style| style.bg(hover).border_color(lit).text_color(lit))
            .child(Glyph::new(Icon::X).size(metrics::ICON_SMALL));
        if let Some(click) = self.click {
            circle = circle.on_click(move |event, window, cx| click(event, window, cx));
        }
        div()
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .child(circle)
            .child(
                div()
                    .text_size(px(metrics::TIME_TEXT_SIZE))
                    .line_height(px(metrics::TINY_LINE_HEIGHT))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rest)
                    .child(self.label),
            )
    }
}
