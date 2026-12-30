use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, Refineable, RenderOnce,
    StyleRefinement, Styled, Window, div, linear_color_stop, linear_gradient, px,
};

use super::palette::auth_box as auth;
use crate::{Glyph, Icon, floating_shadow, metrics, rgb_color as auth_color};

#[derive(IntoElement, Default)]
pub struct AuthPage {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl AuthPage {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Styled for AuthPage {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for AuthPage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AuthPage {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let artwork = linear_gradient(
            auth::ARTWORK_ANGLE,
            linear_color_stop(auth_color(auth::ARTWORK_FROM), 0.0),
            linear_color_stop(auth_color(auth::ARTWORK_TO), 1.0),
        );
        let middle = linear_gradient(
            auth::ARTWORK_ANGLE,
            linear_color_stop(auth_color(auth::ARTWORK_MIDDLE).opacity(0.0), 0.0),
            linear_color_stop(auth_color(auth::ARTWORK_MIDDLE), 0.5),
        );
        let wordmark = div()
            .absolute()
            .top(px(auth::WORDMARK_INSET))
            .left(px(auth::WORDMARK_INSET))
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .h(px(auth::WORDMARK_HEIGHT))
            .text_size(px(metrics::TITLE_TEXT_SIZE))
            .font_weight(FontWeight::EXTRA_BOLD)
            .text_color(auth_color(auth::TITLE))
            .child(Glyph::new(Icon::Discord).size(metrics::ICON))
            .child("Discord");
        let mut card = div()
            .flex()
            .w(px(auth::CARD_WIDTH))
            .p(px(auth::CARD_PADDING))
            .gap(px(auth::COLUMN_GAP))
            .rounded(px(metrics::RADIUS_SM))
            .bg(auth_color(auth::CARD))
            .shadow(floating_shadow())
            .children(self.children);
        card.style().refine(&self.style);
        div()
            .relative()
            .flex()
            .flex_1()
            .size_full()
            .items_center()
            .justify_center()
            .bg(artwork)
            .child(div().absolute().size_full().bg(middle))
            .child(wordmark)
            .child(card)
    }
}
