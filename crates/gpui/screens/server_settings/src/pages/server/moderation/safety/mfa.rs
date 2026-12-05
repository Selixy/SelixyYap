use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, SafetyChoice, SafetyPage, ServerSettings, SettingsChoice},
    i18n::tr,
};
use selixyyap_gpui_kit::metrics;
use selixyyap_server_settings::mfa_words;

use crate::common::{Toggle, Ui, note, stack};

pub(super) fn mfa(ui: Ui<'_>, core: &ServerSettings, page: &SafetyPage) -> AnyElement {
    let rule = ui.app.mfa_rule(&core.server);
    let (words, extra) = mfa_words(page.community(), rule);
    let lock = page.mfa_lock(rule);
    let on = page.requires_mfa();
    let mut switch = Toggle::new(
        tr("server_settings.moderation.require_2fa_for_moderator_actions"),
        on,
    )
    .about(words);
    if let Some(lock) = lock {
        switch = switch.locked(lock);
    }
    let press = (!core.saving && lock.is_none()).then(|| {
        ui.handle.send(move || {
            Action::ChooseServerSetting(SettingsChoice::Safety(SafetyChoice::RequireMfa(!on)))
        })
    });
    let extra = (!extra.is_empty()).then(|| {
        div()
            .w_full()
            .px(px(metrics::SPACE_SM))
            .py(px(metrics::SPACE_XS))
            .rounded(px(metrics::RADIUS_SM))
            .bg(ui.ink(|theme| theme.sunken))
            .child(note(ui, extra))
    });
    stack()
        .child(switch.row(ui, "safety-mfa", press))
        .children(extra)
        .into_any_element()
}
