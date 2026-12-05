use gpui::{App, InteractiveElement, IntoElement, RenderOnce, Styled, Window, img, px, svg};

use super::Glyph;

impl RenderOnce for Glyph {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let side = px(self.size);
        if self.own_colors {
            return img(self.icon.path())
                .flex_none()
                .size(side)
                .into_any_element();
        }
        let color = self.color.unwrap_or_else(|| window.text_style().color);
        let drawn = svg()
            .path(self.icon.path())
            .flex_none()
            .size(side)
            .text_color(color);
        match self.hover {
            Some((group, lit)) => drawn
                .group_hover(group, move |style| style.text_color(lit))
                .into_any_element(),
            None => drawn.into_any_element(),
        }
    }
}
