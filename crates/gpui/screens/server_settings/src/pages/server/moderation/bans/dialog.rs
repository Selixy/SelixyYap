use gpui::{AnyElement, IntoElement, ParentElement};
use selixyyap_core::{
    application::{Action, BanInput, BansPage, ServerSettings},
    chat::Permission,
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, Modal, ModalSize};

use crate::common::{Ui, button, heading, note, problem};

pub(crate) fn ban_dialog(ui: Ui<'_>, core: &ServerSettings, page: &BansPage) -> Option<AnyElement> {
    let ban = page.open_ban()?;
    let user = &ban.user;
    let name = user.username.as_deref().unwrap_or(&user.name);
    let close = ui.handle.send(|| Action::Bans(BanInput::Close));
    let dismiss = ui.handle.send(|| Action::Bans(BanInput::Close));
    let reason = ban
        .reason
        .as_deref()
        .unwrap_or(tr("server_settings.moderation.no_reason_provided"));
    let mut modal = Modal::new("ban-dialog")
        .title(name.to_owned())
        .size(ModalSize::Small)
        .on_dismiss(move |window, cx| dismiss(&gpui::ClickEvent::default(), window, cx))
        .child(heading(ui, tr("server_settings.moderation.ban_reason")))
        .child(note(ui, reason.to_owned()));
    if let Some(error) = &page.open_error {
        modal = modal.child(problem(ui, error.clone()));
    }
    if ui.app.may(&core.server, Permission::Ban) {
        let label = if page.unbanning {
            tr("server_settings.moderation.revoking")
        } else {
            tr("server_settings.moderation.revoke_ban")
        };
        let unban = (!page.unbanning).then(|| ui.handle.send(|| Action::Bans(BanInput::Unban)));
        modal = modal
            .footer(button("ban-revoke", label, ButtonKind::Danger, unban))
            .footer(button(
                "ban-done",
                tr("common.done"),
                ButtonKind::Primary,
                Some(close),
            ));
    }
    Some(modal.into_any_element())
}
