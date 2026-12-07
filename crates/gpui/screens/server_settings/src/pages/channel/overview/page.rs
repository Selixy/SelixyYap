use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled};
use selixyyap_core::{
    application::{Action, ChannelInput, ChannelSettingsScreen},
    chat::ChannelKind,
    i18n::tr,
};

use super::{slowmode::slowmode, topic::topic};
use crate::{
    common::{Toggle, Ui, entry, group, page, title},
    pages::channel::frame::NAME,
};

pub(crate) fn overview_page(ui: Ui<'_>, core: &ChannelSettingsScreen) -> AnyElement {
    let Some((_, draft)) = &core.overview else {
        return gpui::div().into_any_element();
    };
    let ready = !core.saving;
    let heading = if core.kind == ChannelKind::Category {
        tr("common.category_name")
    } else {
        tr("common.channel_name")
    };
    let head = title(ui, tr("common.overview")).font_weight(FontWeight::MEDIUM);
    let name = entry(ui, (NAME, ""), &draft.name, ready);
    let mut column = page().child(head).child(group(ui, heading, None, name));
    if core.kind == ChannelKind::Text {
        let topic = topic(ui, &draft.topic, core.topic_left(), ready);
        let nsfw = !draft.nsfw;
        let press = ready.then(|| {
            ui.handle
                .send(move || Action::ChannelSettings(ChannelInput::Nsfw(nsfw)))
        });
        column = column
            .child(group(ui, tr("channel_settings.channel_topic"), None, topic))
            .child(slowmode(ui, draft.slowmode, ready))
            .child(
                Toggle::new(tr("channel_settings.age_restricted_channel"), draft.nsfw)
                    .about(tr(
                        "channel_settings.users_will_need_to_confirm_they_are_of_o",
                    ))
                    .row(ui, "channel-nsfw", press),
            );
    }
    column.into_any_element()
}
