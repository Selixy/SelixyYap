use gpui::{
    AnyElement, Div, InteractiveElement, IntoElement, ParentElement, Styled, div,
    linear_color_stop, linear_gradient, px,
};
use selixyyap_core::{application::ServerSettings, i18n::tr};
use selixyyap_gpui_kit::{
    BOOST_PAGE_INKS, ButtonSize, Icon, IconButton, Scrollbar, Scroller, metrics, rgb_color,
};

use super::{
    more::{community, comparison, faq},
    tiers::tiers,
    top::{floating, hero, video},
};
use crate::common::{Ui, boosts_page};

fn close(ui: Ui<'_>) -> AnyElement {
    let press = ui.handle.act(|screen, _, cx| {
        screen.local.learn = false;
        cx.notify();
    });
    div()
        .absolute()
        .top(px(metrics::SPACE_LG))
        .right(px(metrics::SPACE_LG))
        .child(
            IconButton::new("boost-learn-close", Icon::X)
                .size(ButtonSize::Md)
                .tooltip(tr("common.close"))
                .on_click(press),
        )
        .into_any_element()
}

fn glow() -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(metrics::BOOST_PAGE_FADE))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(rgb_color(BOOST_PAGE_INKS[0]), 0.0),
            linear_color_stop(rgb_color(BOOST_PAGE_INKS[1]), 1.0),
        ))
}

fn column(ui: Ui<'_>, server: &str) -> Div {
    div()
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .w_full()
        .pr(px(metrics::BOOST_PAGE_GUTTER))
        .pt(px(metrics::BOOST_PAGE_TOP))
        .pb(px(metrics::BOOST_PAGE_END))
        .child(glow())
        .child(hero(ui, server, boosts_page(server)))
        .child(video(ui))
        .child(tiers(ui))
        .child(comparison())
        .child(community(ui))
        .child(faq(ui))
}

pub(crate) fn learn_page(ui: Ui<'_>, core: &ServerSettings) -> Option<AnyElement> {
    if !ui.screen.local.learn {
        return None;
    }
    let content = Scroller::new("boost-learn")
        .bar(Scrollbar::Auto)
        .track(&ui.screen.local.learn_scroll)
        .child(column(ui, &core.server));
    Some(
        div()
            .id("boost-learn-page")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .flex()
            .flex_col()
            .bg(rgb_color(BOOST_PAGE_INKS[1]))
            .child(content)
            .children(floating(ui, &core.server, boosts_page(&core.server)))
            .child(close(ui))
            .into_any_element(),
    )
}
