use std::rc::Rc;

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, FontWeight, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, div, px,
};

use crate::{RichText, color, floating_shadow, metrics, theme};

type Content = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

pub struct Tooltip {
    content: Content,
}

impl Tooltip {
    pub fn text(label: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView {
        let label = label.into();
        Self::build(move |_, _| RichText::new(label.clone()).into_any_element())
    }

    pub fn build(
        content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> impl Fn(&mut Window, &mut App) -> AnyView {
        let content: Content = Rc::new(content);
        move |_, cx| {
            let content = content.clone();
            cx.new(|_| Self { content }).into()
        }
    }
}

impl Render for Tooltip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = theme(cx);
        div()
            .max_w(px(metrics::TOOLTIP_MAX_WIDTH))
            .px(px(metrics::SPACE_SM))
            .py(px(metrics::SPACE_XS))
            .rounded(px(metrics::TOOLTIP_RADIUS))
            .bg(color(theme.tooltip))
            .text_color(color(theme.text))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .font_weight(FontWeight::MEDIUM)
            .shadow(floating_shadow())
            .child((self.content)(window, cx))
    }
}
