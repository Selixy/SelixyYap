use gpui::{
    AnyElement, App, ClickEvent, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use selixyyap_gpui_kit::metrics;

use super::{
    page::page,
    parts::{column, escape, side},
};
use crate::ui::Ui;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Layout {
    Scroll,
    Fill,
    Bare,
}

pub struct Sheet {
    pub page: SharedString,
    pub nav: Vec<AnyElement>,
    pub content: Vec<AnyElement>,
    pub width: f32,
}

impl Sheet {
    pub fn view<S>(
        self,
        ui: Ui<'_, S>,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> AnyElement {
        self.view_with_bar(ui, close, None)
    }

    pub fn view_with_bar<S>(
        self,
        ui: Ui<'_, S>,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        bar: Option<AnyElement>,
    ) -> AnyElement {
        self.render(ui, close, bar, Layout::Scroll)
    }

    pub fn view_filled<S>(
        self,
        ui: Ui<'_, S>,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        bar: Option<AnyElement>,
    ) -> AnyElement {
        self.render(ui, close, bar, Layout::Fill)
    }

    pub fn view_bare<S>(
        self,
        ui: Ui<'_, S>,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        bar: Option<AnyElement>,
    ) -> AnyElement {
        self.render(ui, close, bar, Layout::Bare)
    }

    fn render<S>(
        self,
        ui: Ui<'_, S>,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        bar: Option<AnyElement>,
        layout: Layout,
    ) -> AnyElement {
        let width = px(self.width + metrics::LAYER_CONTENT_INSET);
        let column = column(layout, self.content);
        let page = page(self.page, column, (layout, width), bar);
        let main = div()
            .relative()
            .flex()
            .flex_grow()
            .flex_basis(px(metrics::LAYER_MAIN_WIDTH))
            .min_w_0()
            .h_full()
            .bg(ui.ink(|theme| theme.panel))
            .child(page)
            .child(escape(width, close));
        div()
            .flex()
            .size_full()
            .bg(ui.ink(|theme| theme.panel))
            .text_color(ui.ink(|theme| theme.text))
            .child(side(ui, self.nav))
            .child(main)
            .into_any_element()
    }
}
