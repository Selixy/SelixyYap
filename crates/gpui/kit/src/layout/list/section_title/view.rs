use gpui::{
    App, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

use super::SectionTitle;
use crate::{Glyph, Icon, RichText, color, metrics, theme};

const CHEVRON: f32 = 12.0;

impl RenderOnce for SectionTitle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let (muted, text) = (color(theme.muted), color(theme.text));
        let chevron = self.collapsed.map(|collapsed| {
            let icon = if collapsed {
                Icon::ChevronRight
            } else {
                Icon::ChevronDown
            };
            Glyph::new(icon).size(CHEVRON).color(muted)
        });
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_XXS))
            .pt(px(self.spacing.0))
            .pb(px(self.spacing.1))
            .pl(px(metrics::SPACE_MD))
            .pr(px(metrics::SPACE_XXS))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .font_weight(FontWeight::MEDIUM)
            .text_color(muted)
            .child(div().min_w_0().truncate().child(RichText::new(self.label)))
            .children(chevron)
            .child(div().flex_1())
            .children(self.trailing)
            .when_some(self.click, |title, click| {
                title
                    .cursor_pointer()
                    .hover(move |style| style.text_color(text))
                    .on_click(move |event, window, cx| click(event, window, cx))
            })
    }
}
