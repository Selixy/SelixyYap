use gpui::{AnyElement, IntoElement, ParentElement};
use selixyyap_core::{
    application::{SafetyChoice, SafetyPage, ServerSettings},
    i18n::tr,
};
use selixyyap_server_settings::{FILTERS, LEVELS};

use super::{
    mfa::mfa,
    scale::{SafetyScale, scale},
};
use crate::common::{Ui, group, page, title};

pub(crate) fn safety_page(ui: Ui<'_>, core: &ServerSettings, page_: &SafetyPage) -> AnyElement {
    let ready = !core.saving;
    let about = if page_.community() {
        tr("server_settings.moderation.members_of_the_server_must_meet_the_foll_2")
    } else {
        tr("server_settings.moderation.members_of_the_server_must_meet_the_foll")
    };
    let levels = scale(
        ui,
        SafetyScale::Verification,
        &LEVELS,
        page_.verification(),
        |value| page_.offers_verification(value),
        ready,
        SafetyChoice::Verification,
    );
    let filters = scale(
        ui,
        SafetyScale::Filters,
        &FILTERS,
        page_.content_filter(),
        |value| page_.offers_filter(value),
        ready,
        SafetyChoice::ContentFilter,
    );
    page()
        .child(title(ui, tr("common.safety_setup")))
        .child(group(
            ui,
            tr("server_settings.moderation.verification_level"),
            Some(about.into()),
            levels,
        ))
        .child(mfa(ui, core, page_))
        .child(group(
            ui,
            tr("server_settings.moderation.sensitive_content_filters"),
            Some(tr("server_settings.moderation.choose_if_server_members_can_share_image").into()),
            filters,
        ))
        .into_any_element()
}
