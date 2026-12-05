use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use selixyyap_core::{
    application::{ADD_MEMBERS_LIMIT, RoleInput, RolesPage},
    chat::RoleMember,
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{ButtonKind, Modal, ModalSize, metrics};

use super::row::{HEIGHT, names};
use crate::{
    common::{Ui, answers, avatar, checkbox, line},
    pages::server::people::roles::{CANDIDATES, send_role},
};

const AVATAR: f32 = 28.0;

fn candidate(ui: Ui<'_>, index: usize, member: &RoleMember, chosen: bool) -> AnyElement {
    let hover = ui.ink(|theme| theme.row_hover);
    let inks = (ui.ink(|theme| theme.text), ui.ink(|theme| theme.muted));
    let picture = (member.avatar.as_str(), member.name.as_str());
    line()
        .id(("role-candidate", index))
        .h(px(HEIGHT))
        .px(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_XS))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .on_click(send_role(ui, RoleInput::Pick(member.id.clone())))
        .child(checkbox(ui, chosen, false))
        .child(avatar(
            ui,
            ("role-candidate-avatar", index),
            picture,
            AVATAR,
        ))
        .child(names(member, inks))
        .into_any_element()
}

pub(crate) fn add_dialog(ui: Ui<'_>, page: &RolesPage) -> Option<AnyElement> {
    let adding = page.adding.as_ref()?;
    let role = page.open.as_ref().map_or("", |draft| draft.name.as_str());
    let chosen = |id: &str| adding.chosen.iter().any(|member| member.id == id);
    let extra = adding
        .chosen
        .iter()
        .filter(|member| !adding.found.iter().any(|found| found.id == member.id));
    let picked = adding.chosen.len();
    let mut modal = Modal::new("role-add-members-dialog")
        .title(tr("server_settings.members.add_members_2"))
        .subtitle(fill(
            tr("server_settings.members.select_up_to_30_members_to_add_to_role"),
            &[&role],
        ))
        .size(ModalSize::Small);
    if let Some(input) = ui.screen.fields.input(CANDIDATES, "") {
        modal = modal.child(div().w_full().child(input));
    }
    for (index, member) in adding.found.iter().chain(extra).enumerate() {
        modal = modal.child(candidate(ui, index, member, chosen(&member.id)));
    }
    let add = (
        tr("common.add").into(),
        ButtonKind::Primary,
        (picked > 0 && picked <= ADD_MEMBERS_LIMIT).then(|| send_role(ui, RoleInput::AddPicked)),
    );
    let cancel = Some(send_role(ui, RoleInput::CloseAdding));
    let dismiss = send_role(ui, RoleInput::CloseAdding);
    Some(
        answers(
            modal.on_dismiss(move |window, cx| dismiss(&gpui::ClickEvent::default(), window, cx)),
            cancel,
            add,
        )
        .into_any_element(),
    )
}
