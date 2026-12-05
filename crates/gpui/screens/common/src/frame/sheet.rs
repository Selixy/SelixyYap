use gpui::{
    AnyElement, App, ClickEvent, IntoElement, ParentElement, SharedString, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{EscapeButton, Scrollbar, Scroller, metrics};

use crate::ui::Ui;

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
        self.render(ui, close, bar, false)
    }

    pub fn view_filled<S>(
        self,
        ui: Ui<'_, S>,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        bar: Option<AnyElement>,
    ) -> AnyElement {
        self.render(ui, close, bar, true)
    }

    fn render<S>(
        self,
        ui: Ui<'_, S>,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        bar: Option<AnyElement>,
        fill: bool,
    ) -> AnyElement {
        let nav = div()
            .flex()
            .flex_col()
            .gap(px(metrics::LAYER_NAV_GAP))
            .children(self.nav);
        let side = div()
            .flex()
            .flex_1()
            .justify_end()
            .min_w(px(metrics::LAYER_SIDE_WIDTH))
            .pr(px(metrics::SPACE_XS))
            .h_full()
            .bg(ui.ink(|theme| theme.sidebar))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(px(metrics::LAYER_NAV_WIDTH))
                    .h_full()
                    .child(
                        Scroller::new("settings-nav")
                            .bar(Scrollbar::ThinFade)
                            .pt(px(metrics::LAYER_NAV_TOP))
                            .pl(px(metrics::LAYER_NAV_INSET))
                            .pr(px(metrics::SPACE_XS))
                            .pb(px(metrics::SPACE_LG))
                            .child(nav),
                    ),
            );
        let column = div()
            .flex()
            .flex_col()
            .gap(px(metrics::SPACE_MD))
            .w_full()
            .pt(px(metrics::LAYER_TOP))
            .pb(px(metrics::LAYER_TOP))
            .when(fill, |column| column.flex_1().min_h_0().w_full())
            .children(self.content);
        let bar = bar.map(|bar| div().flex_none().pb(px(metrics::SPACE_MD)).child(bar));
        let page = div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(self.width + metrics::LAYER_CONTENT_INSET))
            .h_full()
            .pl(px(metrics::LAYER_CONTENT_INSET))
            .child(if fill {
                column.into_any_element()
            } else {
                Scroller::new(self.page)
                    .bar(Scrollbar::Auto)
                    .child(column).into_any_element()
            })
            .children(bar);
        let escape = div()
            .flex_none()
            .pl(px(metrics::LAYER_CONTENT_INSET))
            .pt(px(metrics::LAYER_TOP))
            .child(EscapeButton::new("settings-close", tr("common.esc")).on_click(close));
        let main = div()
            .flex()
            .flex_grow()
            .flex_basis(px(metrics::LAYER_MAIN_WIDTH))
            .min_w_0()
            .h_full()
            .bg(ui.ink(|theme| theme.chat))
            .child(page)
            .child(escape);
        div()
            .flex()
            .size_full()
            .bg(ui.ink(|theme| theme.chat))
            .text_color(ui.ink(|theme| theme.text))
            .child(side)
            .child(main)
            .into_any_element()
    }
}
