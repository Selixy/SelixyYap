// Le dessin de l'onglet : texte discret, fond au survol, fond marqué quand il est choisi ;
// souligné, il prend toute sa part de la barre et marque le choix d'un trait.

use gpui::{
    App, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce, Stateful,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

use super::Tab;
use crate::{brand_text_color, color, metrics, pressed_wash, theme};

fn underlined(tab: Tab, cx: &App) -> Stateful<Div> {
    let theme = theme(cx);
    let (ink, rule) = if tab.selected {
        (brand_text_color(cx), brand_text_color(cx))
    } else {
        (color(theme.secondary), gpui::transparent_black())
    };
    let lit = color(theme.text);
    div()
        .id(tab.id)
        .relative()
        .flex()
        .flex_1()
        .justify_center()
        .min_w_0()
        .h(px(metrics::UNDERLINE_TAB_HEIGHT))
        .px(px(metrics::SPACE_XS))
        .text_color(ink)
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::UNDERLINE_TAB_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(move |style| style.text_color(lit))
        .child(div().truncate().child(tab.label))
        .child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .h(px(metrics::UNDERLINE_TAB_RULE))
                .rounded_t(px(metrics::UNDERLINE_TAB_RULE))
                .bg(rule),
        )
        .when_some(tab.click, |tab, click| {
            tab.on_click(move |event, window, cx| click(event, window, cx))
        })
}

fn ruled(tab: Tab, cx: &App) -> Stateful<Div> {
    let theme = theme(cx);
    let lit = color(theme.text);
    let (ink, rule) = if tab.selected {
        (lit, lit)
    } else {
        (color(theme.secondary), gpui::transparent_black())
    };
    div()
        .id(tab.id)
        .relative()
        .flex_none()
        .h(px(metrics::RULED_TAB_HEIGHT))
        .text_color(ink)
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::RULED_TAB_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(move |style| style.text_color(lit))
        .child(tab.label)
        .child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .h(px(metrics::UNDERLINE_TAB_RULE))
                .bg(rule),
        )
        .when_some(tab.click, |tab, click| {
            tab.on_click(move |event, window, cx| click(event, window, cx))
        })
}

impl RenderOnce for Tab {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.underline {
            return underlined(self, cx);
        }
        if self.ruled {
            return ruled(self, cx);
        }
        let theme = theme(cx);
        let (rest, ink) = match (self.call, self.selected) {
            (true, true) => (color(theme.accent_soft), color(theme.link)),
            (true, false) => (color(theme.accent), color(theme.on_accent)),
            (false, true) => (pressed_wash(), color(theme.text)),
            (false, false) => (gpui::transparent_black(), color(theme.secondary)),
        };
        let weight = if self.call {
            FontWeight::MEDIUM
        } else {
            FontWeight::NORMAL
        };
        let hover = if self.call {
            color(theme.accent_hover)
        } else {
            color(theme.row_hover)
        };
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .h(px(metrics::BUTTON_SM))
            .px(px(metrics::SPACE_SM))
            .rounded(px(metrics::RADIUS_SM))
            .bg(rest)
            .text_color(ink)
            .text_size(px(metrics::TEXT_SIZE))
            .line_height(px(metrics::ICON_MEDIUM))
            .font_weight(weight)
            .cursor_pointer()
            .when(!self.selected, |tab| {
                tab.hover(move |style| style.bg(hover))
            })
            .child(self.label)
            .when_some(self.click, |tab, click| {
                tab.on_click(move |event, window, cx| click(event, window, cx))
            })
    }
}
