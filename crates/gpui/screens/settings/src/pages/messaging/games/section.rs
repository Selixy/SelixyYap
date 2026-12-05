use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Icon, metrics};

use crate::common::{
    Ui, link, note, open_account, open_support, page_section_about, related_heading, related_row,
    setting_label, stack,
};

fn empty(ui: Ui<'_>) -> AnyElement {
    let ask = div()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(metrics::SPACE_XXS))
        .child(note(ui, tr("settings.messaging.connect_a_game")))
        .child(link(
            ui,
            "games-learn-more",
            tr("settings.messaging.learn_more"),
            open_support,
        ));
    stack()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .py(px(metrics::EMPTY_STATE_PADDING))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ui.ink(|theme| theme.raised))
        .child(setting_label(
            ui,
            tr("settings.messaging.no_connected_game"),
        ))
        .child(ask)
        .into_any_element()
}

pub(crate) fn games_section(ui: Ui<'_>) -> AnyElement {
    let rows = vec![
        empty(ui),
        related_heading(ui, tr("settings.related_settings")),
        related_row(
            ui,
            "games-authorised-apps",
            (
                Icon::Link,
                tr("settings.messaging.authorised_apps").into(),
                tr("settings.messaging.manage_your_games_in_authorised_apps").into(),
            ),
            open_account,
        ),
    ];
    page_section_about(
        ui,
        tr("settings.messaging.messaging_in_connected_games"),
        tr("settings.messaging.connected_games_settings"),
        rows,
    )
}
