use gpui::{AnyElement, IntoElement, ParentElement, Styled, div};
use selixyyap_core::{
    application::{ProfilePage, ServerSettings},
    i18n::tr,
};
use selixyyap_gpui_kit::metrics;

use super::{NAME, card::card, icon::icon_row};
use crate::common::{Ui, entry, group, layer};

pub(crate) fn profile_page(
    ui: Ui<'_>,
    core: &ServerSettings,
    page_core: &ProfilePage,
) -> AnyElement {
    let ready = !core.saving;
    let name = entry(ui, (NAME, ""), &page_core.name, ready);
    let column = layer()
        .head(ui, tr("common.server_profile"))
        .about(
            ui,
            tr("server_settings.profile.customize_how_your_server_appears_in_inv"),
        )
        .child(group(ui, tr("common.name"), None, name))
        .child(group(
            ui,
            tr("server_settings.profile.icon"),
            Some(tr("server_settings.profile.we_recommend_an_image_of_at_least_512x51").into()),
            icon_row(ui, core, page_core),
        ));
    div()
        .flex()
        .items_start()
        .gap(gpui::px(metrics::PAGE_SECTION_GAP))
        .w_full()
        .child(div().flex_1().min_w_0().child(column))
        .child(card(ui, &core.server, page_core))
        .into_any_element()
}
