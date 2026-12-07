use gpui::{Div, FontWeight, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{BOOST_PAGE_RECOMMENDED, metrics, rgb_color};

fn column() -> Div {
    div()
        .absolute()
        .left(px(metrics::BOOST_TABLE_COLUMN * 3.0 - metrics::SPACE_XXS))
        .w(px(metrics::BOOST_TABLE_COLUMN + metrics::SPACE_XXS))
}

pub(super) fn frame() -> Div {
    column()
        .top(px(-metrics::BOOST_TABLE_FRAME))
        .bottom(px(-metrics::BOOST_TABLE_FRAME))
        .rounded(px(metrics::RADIUS_LG))
        .border(px(metrics::BOOST_TABLE_FRAME_EDGE))
        .border_color(rgb_color(BOOST_PAGE_RECOMMENDED))
}

pub(super) fn recommended() -> Div {
    let top = metrics::BOOST_TABLE_FRAME_EDGE - metrics::BOOST_TABLE_FRAME - metrics::SPACE_SM;
    column().top(px(top)).flex().justify_center().child(
        div()
            .flex()
            .items_center()
            .h(px(metrics::BOOST_TABLE_PILL))
            .px(px(metrics::SPACE_XS))
            .rounded(px(metrics::RADIUS_SM))
            .bg(rgb_color(BOOST_PAGE_RECOMMENDED))
            .text_size(px(metrics::KEYCAP_TEXT_SIZE))
            .line_height(px(metrics::KEYCAP_LINE_HEIGHT))
            .font_weight(FontWeight::SEMIBOLD)
            .child(tr("server_settings.boost.learn_recommended").to_uppercase()),
    )
}
