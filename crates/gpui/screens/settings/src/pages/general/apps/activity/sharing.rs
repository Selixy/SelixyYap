use gpui::{AnyElement, IntoElement, ParentElement, Styled, px};
use selixyyap_core::{
    i18n::tr,
    selixyyap_discord::privacy::{Change, Sharing},
};
use selixyyap_gpui_kit::metrics;

use super::page::change;
use crate::common::{Choice, RADIO_GROUP_GAP, ROW_PAD, Ui, note, radio, setting_label, stack};

const SHARING: [Sharing; 3] = [
    Sharing::AllServers,
    Sharing::SmallServers,
    Sharing::NoServers,
];

fn sharing_title(sharing: Sharing) -> &'static str {
    match sharing {
        Sharing::AllServers => tr("settings.activity.share_in_all_servers"),
        Sharing::SmallServers => tr("settings.activity.share_in_servers_with_200_or_fewer_membe"),
        Sharing::NoServers => tr("settings.activity.do_not_share_in_any_servers"),
    }
}

pub(super) fn choices(ui: Ui<'_>, current: Sharing) -> AnyElement {
    let options = SHARING.iter().enumerate().map(|(index, &sharing)| {
        radio(
            ui,
            ("sharing", index),
            Choice {
                title: sharing_title(sharing).into(),
                about: None,
                colour: None,
                chosen: sharing == current,
            },
            Some(change(ui, Change::ActivityDefault(sharing))),
        )
    });
    stack()
        .pt(px(ROW_PAD))
        .gap(px(metrics::SPACE_SM))
        .child(
            stack()
                .gap(px(metrics::SPACE_XXS))
                .child(setting_label(
                    ui,
                    tr("settings.activity.automatically_share_my_activity_when_joi"),
                ))
                .child(note(
                    ui,
                    tr("settings.activity.your_activity_is_always_shared_with_your"),
                )),
        )
        .child(stack().gap(px(RADIO_GROUP_GAP)).children(options))
        .into_any_element()
}
