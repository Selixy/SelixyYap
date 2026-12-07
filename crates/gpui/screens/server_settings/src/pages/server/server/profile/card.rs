use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::ProfilePage,
    clock,
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::metrics;
use selixyyap_server_settings::DISCORD_EPOCH;

use crate::common::{Ui, picked, picture};

pub(super) fn card(ui: Ui<'_>, server: &str, page: &ProfilePage) -> AnyElement {
    let side = metrics::PROFILE_CARD_AVATAR;
    let (url, new) = page.icon();
    let icon = match new {
        Some(new) => picked(ui, new, (side, side, metrics::RADIUS_LG)),
        None => picture(ui, url, (side, side, metrics::RADIUS_LG), None),
    };
    let banner = div()
        .h(px(metrics::PROFILE_CARD_BANNER))
        .w_full()
        .bg(ui.ink(|theme| theme.accent_soft));
    let lower = div()
        .flex()
        .flex_col()
        .px(px(metrics::SPACE_MD))
        .pb(px(metrics::SPACE_MD))
        .child(
            div()
                .mt(px(-(metrics::PROFILE_CARD_AVATAR / 2.0)))
                .mb(px(metrics::SPACE_XS))
                .child(icon),
        )
        .child(
            div()
                .truncate()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::NAV_LINE_HEIGHT))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ui.ink(|theme| theme.text))
                .child(page.name.clone()),
        )
        .children(established(ui, server));
    div()
        .flex_none()
        .w(px(metrics::PROFILE_CARD_WIDTH))
        .overflow_hidden()
        .rounded(px(metrics::RADIUS_MD))
        .border(px(metrics::BORDER))
        .border_color(ui.ink(|theme| theme.outline_chat))
        .bg(ui.ink(|theme| theme.raised))
        .child(banner)
        .child(lower)
        .into_any_element()
}

fn established(ui: Ui<'_>, server: &str) -> Option<Div> {
    let id = server.rsplit(':').next()?.parse::<u64>().ok()?;
    let month = clock::month(((id >> 22) + DISCORD_EPOCH) / 1000);
    Some(
        div()
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::TINY_LINE_HEIGHT))
            .text_color(ui.ink(|theme| theme.muted))
            .child(fill(tr("server_settings.profile.established"), &[&month])),
    )
}
