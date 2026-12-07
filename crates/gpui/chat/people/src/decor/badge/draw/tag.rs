use gpui::{Div, FontWeight, ParentElement, Styled, div, img, px, relative};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::ServerTag;
use selixyyap_gpui_kit::{Glyph, Icon, Theme, color, metrics, pressed_wash};

const GAP: f32 = 2.0;
const SERVER_BADGE: f32 = 14.0;

fn chip() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(GAP))
        .h(px(metrics::BADGE))
        .px(px(metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_XS))
        .line_height(relative(1.0))
        .whitespace_nowrap()
}

pub(super) fn server_tag(tag: &ServerTag, ctx: &ChatContext, colors: Theme) -> Div {
    let badge = tag.badge.as_ref().map(|url| {
        div().size(px(SERVER_BADGE)).children(
            ctx.pictures
                .get(url)
                .map(|picture| img(picture).size(px(SERVER_BADGE))),
        )
    });
    chip()
        .bg(pressed_wash())
        .text_color(color(colors.text))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .children(badge)
        .child(tag.text.to_string())
}

pub(super) fn label_tag(label: &'static str, icon: Option<Icon>, colors: Theme) -> Div {
    let ink = color(colors.on_accent);
    let check = icon.map(|icon| {
        div()
            .ml(px(-metrics::APP_TAG_CHECK_PULL))
            .child(Glyph::new(icon).size(metrics::APP_TAG_CHECK).color(ink))
    });
    chip()
        .gap_0()
        .h(px(metrics::APP_TAG_HEIGHT))
        .px(px(metrics::APP_TAG_PADDING))
        .bg(color(colors.accent))
        .text_color(ink)
        .text_size(px(metrics::APP_TAG_TEXT_SIZE))
        .font_weight(FontWeight::SEMIBOLD)
        .children(check)
        .child(label)
}
