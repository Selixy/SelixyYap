use gpui::{
    AnyElement, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{BOOST_INK, Button, ButtonKind, ButtonSize, Icon, metrics, rgb_color};

use crate::common::{Ui, picture};

fn guild(ui: Ui<'_>, server: &str) -> Div {
    let known = ui.app.state.servers.iter().find(|one| one.id == server);
    let side = metrics::BOOST_BAR_ICON;
    let icon = picture(
        ui,
        known.and_then(|one| one.icon.as_deref()),
        (side, side, metrics::RADIUS_MD),
        None,
    );
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .child(icon)
        .child(known.map(|one| one.name.clone()).unwrap_or_default())
}

pub(crate) fn floating(ui: Ui<'_>, server: &str, url: String) -> Option<AnyElement> {
    let scrolled = -ui.screen.local.learn_scroll.offset().y;
    if scrolled < px(metrics::BOOST_BAR_AFTER) {
        return None;
    }
    let boost = Button::new(
        "boost-learn-bar",
        tr("server_settings.boost.boost_this_server"),
    )
    .kind(ButtonKind::Overlay)
    .size(ButtonSize::Md)
    .icon(Icon::Boost)
    .on_click(move |_, _, cx| cx.open_url(&url));
    let bar = div()
        .flex()
        .items_center()
        .occlude()
        .gap(px(metrics::BOOST_BAR_GAP))
        .p(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_LG))
        .border(px(metrics::BORDER))
        .border_color(rgb_color(BOOST_INK).opacity(metrics::BOOST_BAR_EDGE))
        .bg(rgb_color(BOOST_INK).opacity(metrics::BOOST_BAR_WASH))
        .text_color(rgb_color(BOOST_INK))
        .child(guild(ui, server))
        .child(boost);
    Some(
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(metrics::BOOST_BAR_BOTTOM))
            .flex()
            .justify_center()
            .child(bar)
            .into_any_element(),
    )
}
