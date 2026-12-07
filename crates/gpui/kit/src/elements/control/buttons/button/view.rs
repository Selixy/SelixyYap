use gpui::{
    App, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement, Refineable,
    RenderOnce, StatefulInteractiveElement, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder, px,
};

use super::Button;
use crate::{ButtonKind, Glyph, danger_text_color, metrics, theme};

const PRESSED_OPACITY: f32 = 0.85;

impl Button {
    pub fn on_click(
        mut self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(std::rc::Rc::new(listener));
        self
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut colors = self.kind.colors(&theme(cx));
        if self.kind == ButtonKind::SecondaryDanger {
            colors.ink = danger_text_color(cx);
        }
        let glyph = |icon| Glyph::new(icon).size(metrics::ICON_SMALL).color(colors.ink);
        let icon = self.icon.map(glyph);
        let trailing = self
            .trailing
            .map(glyph)
            .map(|trailing| div().ml(px(metrics::SPACE_XXS)).child(trailing));
        let click = self.click.filter(|_| !self.disabled);
        let mut button = div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(metrics::SPACE_XXS))
            .h(px(self.size.height()))
            .px(px(self.size.padding()))
            .rounded(px(self.size.radius()))
            .bg(colors.rest)
            .text_color(colors.ink)
            .text_size(px(self.size.text().0))
            .line_height(px(self.size.text().1))
            .font_weight(FontWeight::MEDIUM)
            .when(self.disabled, |button| {
                button.opacity(metrics::DISABLED_OPACITY)
            })
            .when(!self.disabled, |button| {
                button
                    .cursor_pointer()
                    .hover(move |style| style.bg(colors.hover))
                    .active(|style| style.opacity(PRESSED_OPACITY))
            })
            .children(icon)
            .children(self.emoji)
            .child(div().min_w_0().truncate().child(self.label))
            .children(trailing)
            .when_some(click, |button, click| {
                button.on_click(move |event, window, cx| click(event, window, cx))
            });
        button.style().refine(&self.style);
        button
    }
}
