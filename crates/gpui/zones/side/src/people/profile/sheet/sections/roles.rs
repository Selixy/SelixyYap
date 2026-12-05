use gpui::{App, Div, ParentElement, Styled, div, px};
use selixyyap_core::{
    chat::{Profile, ProfileRole},
    i18n::tr,
};
use selixyyap_gpui_kit::{RichText, color, metrics, rgb_color, theme};

use super::titled;

const CHIP: f32 = 24.;
const DOT: f32 = 12.;

pub(crate) fn chip(role: &ProfileRole, cx: &App) -> Div {
    let theme = theme(cx);
    let ink = role.color.map_or_else(|| color(theme.muted), rgb_color);
    div()
        .flex()
        .items_center()
        .max_w_full()
        .h(px(CHIP))
        .px(px(metrics::SPACE_XS))
        .gap(px(metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(color(theme.edge))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .child(div().flex_none().size(px(DOT)).rounded_full().bg(ink))
        .child(
            div()
                .min_w_0()
                .truncate()
                .child(RichText::new(role.name.clone())),
        )
}

pub fn role_chips(profile: &Profile, cx: &App) -> Option<Div> {
    if profile.roles.is_empty() {
        return None;
    }
    Some(
        div()
            .flex()
            .flex_wrap()
            .gap(px(metrics::SPACE_XXS))
            .children(profile.roles.iter().map(|role| chip(role, cx))),
    )
}

pub fn roles(profile: &Profile, cx: &App) -> Option<Div> {
    role_chips(profile, cx).map(|chips| titled(tr("common.roles_2"), cx).child(chips))
}
