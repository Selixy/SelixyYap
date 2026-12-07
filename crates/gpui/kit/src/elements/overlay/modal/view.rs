use gpui::{
    AnyElement, App, Div, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels,
    RenderOnce, Styled, Window, anchored, black, div, point, prelude::FluentBuilder, px,
};

use super::{
    Decor, Modal, ModalSize,
    parts::{close_button, corner, footer, header},
};
use crate::{Scroller, floating_surface, metrics};

const DIM_OPACITY: f32 = 0.7;

fn placed(card: Div, decor: Option<Decor>, width: Pixels) -> AnyElement {
    match decor {
        Some(decor) => div()
            .relative()
            .w(width)
            .children(decor.back)
            .child(card)
            .children(decor.front)
            .into_any_element(),
        None => card.into_any_element(),
    }
}

impl Modal {
    pub fn on_dismiss(mut self, dismiss: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.dismiss = Some(std::rc::Rc::new(dismiss));
        self
    }

    pub fn footer(mut self, action: impl IntoElement) -> Self {
        self.footer.push(action.into_any_element());
        self
    }
}

impl ParentElement for Modal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for Modal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let viewport = window.viewport_size();
        let width = px(self.size.width()).min(viewport.width * metrics::MODAL_WIDTH_SHARE);
        let top = if self.title.is_some() || self.subtitle.is_some() {
            metrics::SPACE_LG
        } else {
            0.0
        };
        let inset = if self.palette {
            metrics::SPACE_LG - metrics::SPACE_XXS
        } else {
            metrics::SPACE_LG
        };
        let bar = self.action_bar && !self.footer.is_empty();
        let empty = self.content.is_empty();
        let narrow_title = self.action_bar || self.size == ModalSize::Alert;
        let small_close = narrow_title || self.size == ModalSize::Gift;
        let body = match self.flush {
            Some(height) => div()
                .flex()
                .flex_col()
                .h(px(height))
                .children(self.content)
                .into_any_element(),
            None => Scroller::new("modal-body")
                .px(px(inset))
                .pt(px(if self.palette { inset } else { top }))
                .pb(px(if bar { metrics::SPACE_XS } else { inset }))
                .children(self.content)
                .into_any_element(),
        };
        let card = floating_surface(cx)
            .occlude()
            .flex()
            .flex_col()
            .w(width)
            .max_h(viewport.height * metrics::MODAL_HEIGHT_SHARE)
            .relative()
            .rounded(px(metrics::RADIUS_MD))
            .overflow_hidden()
            .children(header(
                self.title,
                self.subtitle,
                (self.centered, narrow_title && !self.centered),
                cx,
            ))
            .when(!empty, |card| card.child(body))
            .children(footer(self.footer, bar))
            .children(
                self.dismiss
                    .clone()
                    .filter(|_| !self.palette)
                    .map(|dismiss| corner(close_button(dismiss, (small_close, self.flush.is_some())))),
            );
        let backdrop = div()
            .id(self.id)
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .when(self.palette, |backdrop| {
                backdrop
                    .items_start()
                    .pt(viewport.height * metrics::MODAL_SEARCH_TOP)
            })
            .w(viewport.width)
            .h(viewport.height)
            .bg(black().opacity(DIM_OPACITY))
            .when_some(self.dismiss, |backdrop, dismiss| {
                backdrop.on_mouse_down(MouseButton::Left, move |_, window, cx| dismiss(window, cx))
            })
            .child(placed(
                card.on_any_mouse_down(|_, _, cx| cx.stop_propagation()),
                self.decorate
                    .map(|decorate| decorate(width, viewport.height * metrics::MODAL_HEIGHT_SHARE)),
                width,
            ));
        anchored().position(point(px(0.), px(0.))).child(backdrop)
    }
}
