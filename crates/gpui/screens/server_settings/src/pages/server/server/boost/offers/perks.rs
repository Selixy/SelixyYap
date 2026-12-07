use gpui::{
    AnyElement, ClickEvent, Div, FontWeight, IntoElement, ParentElement, Styled, div, px,
};
use selixyyap_core::{application::ServerSettings, chat::ServerPicture, i18n::tr};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Glyph, Icon, Modal, ModalSize, metrics};

use crate::common::{Ui, boosts_page, note, stack};

type Perk = (Icon, f32, &'static str);

const BANNER_PERKS: [Perk; 4] = [
    (
        Icon::RoleShield,
        metrics::ICON_MEDIUM,
        "server_settings.boost.perk_role_icons",
    ),
    (
        Icon::Sticker,
        metrics::BOOST_PERK_ICON_NARROW,
        "server_settings.boost.perk_stickers_and_emoji",
    ),
    (
        Icon::ScreenShare,
        metrics::ICON_MEDIUM,
        "server_settings.boost.perk_screen_share",
    ),
    (
        Icon::Smile,
        metrics::BOOST_PERK_ICON_NARROWEST,
        "server_settings.boost.perk_upgrades",
    ),
];

const SPLASH_PERKS: [Perk; 4] = [
    (
        Icon::Image,
        metrics::BOOST_PERK_ICON_NARROW,
        "server_settings.boost.perk_invite_background",
    ),
    (
        Icon::Sticker,
        metrics::ICON_MEDIUM,
        "server_settings.boost.perk_custom_stickers",
    ),
    (
        Icon::Gif,
        metrics::ICON_MEDIUM,
        "server_settings.boost.perk_animated_icon",
    ),
    (
        Icon::Smile,
        metrics::BOOST_PERK_ICON_NARROWEST,
        "server_settings.boost.perk_upgrades",
    ),
];

fn perk(ui: Ui<'_>, (icon, size, words): Perk) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .min_h(px(metrics::ICON_MEDIUM))
        .child(
            Glyph::new(icon)
                .size(size)
                .color(ui.ink(|theme| theme.secondary)),
        )
        .child(
            note(ui, tr(words))
                .flex_1()
                .min_w_0()
                .font_weight(FontWeight::MEDIUM),
        )
        .into_any_element()
}

fn heading(ui: Ui<'_>) -> Div {
    div()
        .pt(px(metrics::SPACE_XL + metrics::SPACE_MD))
        .text_center()
        .text_size(px(metrics::HEADING_XL_TEXT_SIZE))
        .line_height(px(metrics::HEADING_XL_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ui.ink(|theme| theme.text))
        .child(tr("server_settings.boost.perks_title"))
}

fn boost_button(url: String) -> Button {
    Button::new("boost-perks-go", tr("server_settings.boost.boost_this_server"))
        .kind(ButtonKind::Overlay)
        .size(ButtonSize::Md)
        .icon(Icon::Boost)
        .w_full()
        .on_click(move |_, _, cx| cx.open_url(&url))
}

pub(crate) fn perks_dialog(ui: Ui<'_>, core: &ServerSettings) -> Option<AnyElement> {
    let perks = match ui.screen.local.perks? {
        ServerPicture::Banner => BANNER_PERKS,
        _ => SPLASH_PERKS,
    };
    let close = ui.handle.act(|screen, _, cx| {
        screen.local.perks = None;
        cx.notify();
    });
    let modal = Modal::new("boost-perks")
        .size(ModalSize::Form)
        .on_dismiss(move |window, cx| close(&ClickEvent::default(), window, cx))
        .child(
            stack()
                .px(px(metrics::SPACE_XS))
                .pb(px(metrics::SPACE_XS))
                .gap(px(metrics::SPACE_XL))
                .child(heading(ui))
                .child(
                    stack()
                        .gap(px(metrics::SPACE_SM))
                        .children(perks.map(|shown| perk(ui, shown))),
                )
                .child(
                    div()
                        .pr(px(metrics::SPACE_XS))
                        .child(boost_button(boosts_page(&core.server))),
                ),
        );
    Some(modal.into_any_element())
}
