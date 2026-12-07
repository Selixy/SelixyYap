use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    i18n::tr,
    selixyyap_discord::content_filter::{Filters, Media, Redaction},
};
use selixyyap_gpui_kit::{border_wash_color, metrics};

use super::picker::picker;
use crate::common::{BORDER_SUBTLE_WASH, Ui, note, setting_label, stack};

type Slot = fn(&mut Filters) -> &mut Redaction;

const SLOTS: [(&str, Slot); 3] = [
    ("settings.messaging.filter_friend_dms", |filters| {
        &mut filters.friend_dms
    }),
    ("settings.messaging.filter_other_dms", |filters| {
        &mut filters.other_dms
    }),
    ("settings.messaging.filter_server_channels", |filters| {
        &mut filters.guilds
    }),
];

fn row(
    ui: Ui<'_>,
    media: Media,
    filters: Filters,
    (key, slot): (&'static str, Slot),
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .py(px(metrics::SPACE_XXS))
        .border_b(px(metrics::BORDER))
        .border_color(border_wash_color(BORDER_SUBTLE_WASH, ui.cx))
        .child(setting_label(ui, tr(key)))
        .child(picker(ui, key, media, filters, slot))
        .into_any_element()
}

pub(super) fn panel(ui: Ui<'_>) -> AnyElement {
    let (media, about) = if ui.screen.graphic_filters {
        (Media::Graphic, "settings.messaging.graphic_media_about")
    } else {
        (Media::Mature, "settings.messaging.mature_media_about")
    };
    let state = ui.handle.session().read(ui.cx).state();
    let filters = state
        .discord_privacy
        .content_filters(media, state.account_adult);
    let rows = SLOTS.map(|slot| row(ui, media, filters, slot));
    stack()
        .flex_1()
        .min_w_0()
        .gap(px(metrics::SPACE_MD))
        .child(div().flex().flex_col().children(rows))
        .child(note(ui, tr(about)))
        .into_any_element()
}
