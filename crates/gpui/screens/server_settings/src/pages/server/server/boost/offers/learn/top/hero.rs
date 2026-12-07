use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{
    BOOST_INK, Button, ButtonKind, ButtonSize, Glyph, Icon, metrics, rgb_color,
};

use crate::common::{Ui, picture, stack};

fn identity(ui: Ui<'_>, server: &str) -> Div {
    let known = ui.app.state.servers.iter().find(|one| one.id == server);
    let side = metrics::BOOST_PAGE_ICON;
    let icon = picture(
        ui,
        known.and_then(|one| one.icon.as_deref()),
        (side, side, metrics::BOOST_PAGE_ICON_RADIUS),
        None,
    );
    let name = div()
        .pt(px(metrics::SPACE_SM))
        .text_size(px(metrics::HEADING_LG_TEXT_SIZE))
        .line_height(px(metrics::HEADING_LG_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .child(known.map(|one| one.name.clone()).unwrap_or_default());
    let count = div()
        .flex()
        .items_center()
        .pt(px(metrics::SPACE_XXS))
        .gap(px(metrics::SPACE_XXS))
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .child(
            Glyph::new(Icon::Boost)
                .size(metrics::ICON_SMALL)
                .color(rgb_color(BOOST_INK)),
        )
        .child(tr("server_settings.boost.learn_no_boosts"));
    stack()
        .gap_0()
        .items_center()
        .child(icon)
        .child(name)
        .child(count)
}

pub(crate) fn hero(ui: Ui<'_>, server: &str, url: String) -> AnyElement {
    let title = div()
        .pt(px(metrics::SPACE_LG))
        .w(px(metrics::BOOST_PAGE_COLUMN))
        .text_center()
        .text_size(px(metrics::BOOST_PAGE_TITLE))
        .line_height(px(metrics::BOOST_PAGE_TITLE_LINE))
        .font_weight(FontWeight::EXTRA_BOLD)
        .child(tr("server_settings.boost.learn_title").to_uppercase());
    let boost = Button::new(
        "boost-learn-go",
        tr("server_settings.boost.boost_this_server"),
    )
    .kind(ButtonKind::Overlay)
    .size(ButtonSize::Md)
    .icon(Icon::Boost)
    .on_click(move |_, _, cx| cx.open_url(&url));
    stack()
        .gap_0()
        .items_center()
        .text_color(rgb_color(BOOST_INK))
        .child(identity(ui, server))
        .child(title)
        .child(div().pt(px(metrics::BOOST_PAGE_ACTION_TOP)).child(boost))
        .into_any_element()
}
