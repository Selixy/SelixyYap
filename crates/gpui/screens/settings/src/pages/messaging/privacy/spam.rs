use gpui::{AnyElement, IntoElement, ParentElement, Styled};
use selixyyap_core::{application::Action, i18n::tr, selixyyap_discord::privacy::Change};
use selixyyap_gpui_kit::metrics;
use selixyyap_settings::{FILTERS, filter_title};

use crate::common::{Choice, Ui, note, page_section, radio, setting_label, stack};

pub(crate) fn spam_section(ui: Ui<'_>) -> AnyElement {
    let current = ui
        .handle
        .session()
        .read(ui.cx)
        .state()
        .discord_privacy
        .spam_filter();
    let options = FILTERS.iter().enumerate().map(|(index, &filter)| {
        radio(
            ui,
            ("spam-filter", index),
            Choice {
                title: filter_title(filter).into(),
                about: None,
                colour: None,
                chosen: filter == current,
            },
            Some(
                ui.handle
                    .send(move || Action::ChangePrivacy(Change::SpamFilter(filter))),
            ),
        )
    });
    let head = stack()
        .gap(gpui::px(metrics::SPACE_XXS))
        .child(setting_label(
            ui,
            tr("settings.messaging.automatically_filter_suspected_spam_mess"),
        ))
        .child(note(
            ui,
            tr("settings.messaging.discord_can_filter_out_some_messages_tha"),
        ));
    let group = stack()
        .gap(gpui::px(metrics::SPACE_SM))
        .child(head)
        .children(options)
        .into_any_element();
    page_section(ui, tr("settings.messaging.spam_filters"), vec![group])
}
