use gpui::{Div, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, BoostPage},
    chat::ServerPicture,
    i18n::tr,
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Icon, metrics};

use crate::common::{Ui, button};

fn upload(ui: Ui<'_>, kind: ServerPicture, unlocked: bool, ready: bool) -> Button {
    let id = ("boost-upload", kind as usize);
    if unlocked {
        return button(
            id,
            tr("server_settings.profile.upload_background"),
            ButtonKind::Primary,
            ready.then(|| ui.handle.act(move |screen, _, cx| screen.pick(kind, cx))),
        );
    }
    let open = ui.handle.act(move |screen, _, cx| {
        screen.local.perks = Some(kind);
        cx.notify();
    });
    button(
        id,
        tr("server_settings.boost.unlock_with_boost"),
        ButtonKind::Overlay,
        Some(open),
    )
    .size(ButtonSize::Md)
    .icon(Icon::Boost)
}

fn remove(ui: Ui<'_>, kind: ServerPicture, ready: bool) -> Button {
    button(
        ("boost-remove", kind as usize),
        tr("server_settings.profile.remove_background"),
        ButtonKind::SecondaryDanger,
        ready.then(|| ui.handle.send(move || Action::RemoveServerPicture(kind))),
    )
}

pub(super) fn actions(ui: Ui<'_>, page: &BoostPage, kind: ServerPicture, ready: bool) -> Div {
    let (url, new) = page.picture(kind);
    let filled = url.is_some() || new.is_some();
    div()
        .flex()
        .gap(px(metrics::SPACE_XS))
        .pt(px(metrics::SPACE_XS))
        .child(upload(ui, kind, page.unlocked(kind), ready))
        .children(filled.then(|| remove(ui, kind, ready)))
}
