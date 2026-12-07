use gpui::AnyElement;
use selixyyap_core::i18n::tr;

use super::{gates::gates, sensitive::sensitive_filters};
use crate::{
    common::{Ui, page_section, related_block},
    pages::Section,
};

pub(in crate::pages::messaging) fn content_section(ui: Ui<'_>) -> AnyElement {
    let adult = ui.handle.session().read(ui.cx).state().account_adult;
    let mut rows = vec![sensitive_filters(ui)];
    if adult {
        rows.extend(gates(ui));
    }
    rows.push(related_block(
        ui,
        "content-related-appearance",
        (
            Section::Appearance.icon(),
            Section::Appearance.title().into(),
            tr("settings.messaging.content_related_appearance").into(),
        ),
        ui.handle
            .act(|screen, _, cx| screen.select(Section::Appearance, cx)),
    ));
    page_section(ui, tr("settings.messaging.content_filters"), rows)
}
