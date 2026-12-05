use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, ProfilePage, ServerSettings},
    chat::ServerPicture,
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, metrics};

use crate::common::{Ui, button};

pub(super) fn icon_row(ui: Ui<'_>, core: &ServerSettings, page: &ProfilePage) -> AnyElement {
    let ready = !core.saving;
    let reading = core.reading.is_some();
    let kind = ServerPicture::Icon;
    let change = button(
        "server-icon-change",
        tr("common.change_server_icon"),
        ButtonKind::Primary,
        (ready && !reading).then(|| ui.handle.act(move |screen, _, cx| screen.pick(kind, cx))),
    );
    let (url, new) = page.icon();
    let remove = (url.is_some() || new.is_some()).then(|| {
        button(
            "server-icon-remove",
            tr("common.remove_icon"),
            ButtonKind::SecondaryDanger,
            ready.then(|| ui.handle.send(move || Action::RemoveServerPicture(kind))),
        )
    });
    div()
        .flex()
        .gap(px(metrics::SPACE_XS))
        .child(change)
        .children(remove)
        .into_any_element()
}
