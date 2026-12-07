use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use selixyyap_core::{i18n::tr, links::AGE_GROUPS_BLOG};
use selixyyap_gpui_kit::{Glyph, Icon, info_banner_colors, info_icon_color, metrics};

use crate::common::{BANNER_CLOSE_LIFT, Ui, web_links};

fn close(ui: Ui<'_>) -> AnyElement {
    div()
        .id("age-banner-close")
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(metrics::BUTTON_SM))
        .my(px(-BANNER_CLOSE_LIFT))
        .cursor_pointer()
        .on_click(
            ui.handle
                .act(|screen, _, _| screen.age_notice_closed = true),
        )
        .child(
            Glyph::new(Icon::X)
                .size(metrics::ICON_SMALL)
                .color(ui.ink(|theme| theme.muted)),
        )
        .into_any_element()
}

fn copy(ui: Ui<'_>) -> AnyElement {
    let ink = ui.ink(|theme| theme.text);
    let link = (
        tr("settings.account.learn_more_on_our_blog"),
        AGE_GROUPS_BLOG,
    );
    let words = web_links(
        ui,
        "age-groups-blog",
        tr("settings.account.age_groups_about").into(),
        (true, &[link]),
    )
    .flex_1()
    .min_w_0()
    .text_color(ink);
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_start()
        .gap(px(metrics::SPACE_XS))
        .child(
            Glyph::new(Icon::CircleInfoFilled)
                .size(metrics::ICON_SMALL)
                .color(info_icon_color()),
        )
        .child(words)
        .into_any_element()
}

pub(super) fn age_banner(ui: Ui<'_>) -> AnyElement {
    let (ground, edge) = info_banner_colors();
    let framed = div()
        .flex()
        .items_start()
        .w_full()
        .p(px(metrics::SPACE_SM))
        .gap(px(metrics::SPACE_MD))
        .rounded(px(metrics::RADIUS_SM))
        .border(px(metrics::BORDER))
        .border_color(edge)
        .bg(ground)
        .child(copy(ui))
        .child(close(ui));
    div()
        .w_full()
        .pb(px(metrics::SPACE_XS))
        .child(framed)
        .into_any_element()
}
