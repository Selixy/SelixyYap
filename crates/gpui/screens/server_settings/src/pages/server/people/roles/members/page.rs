use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat::ChatContext;
use selixyyap_core::{
    application::{Application, RoleInput, RolesPage, SettingsPage},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, ScrolledList, color, metrics, plain_theme};

use super::row::member_row;
use crate::{
    common::{Ui, button, line, note, problem},
    pages::server::people::roles::{Edit, MEMBER_SEARCH, send_role},
};

fn page_of(app: &Application) -> Option<&RolesPage> {
    match app.state.server_settings.as_ref()?.page.as_ref()? {
        SettingsPage::Roles(page) => Some(&**page),
        _ => None,
    }
}

fn list(ui: Ui<'_>, count: usize, removable: bool) -> AnyElement {
    let session = ui.handle.session().clone();
    let chat: ChatContext = ui.chat.clone();
    ScrolledList::new("role-members", count, move |range, _, cx| {
        let colours = plain_theme(cx);
        let inks = (color(colours.text), color(colours.secondary));
        let hover = color(colours.row_hover);
        let Some(page) = page_of(session.read(cx).app()) else {
            return Vec::new();
        };
        let shown = page.shown_members();
        range
            .filter_map(|index| {
                let member = shown.get(index)?;
                Some(member_row(
                    (&session, &chat),
                    (index, member),
                    removable,
                    (inks, hover),
                ))
            })
            .collect()
    })
    .into_any_element()
}

fn notes(ui: Ui<'_>, edit: &Edit<'_>, shown: usize) -> Vec<Div> {
    let draft = edit.draft;
    let mut notes = Vec::new();
    let partial = matches!(&draft.members, Some(Ok(members))
        if (members.len() as u64) < edit.role.members);
    if draft.member_search.is_empty() && partial {
        notes.push(note(
            ui,
            tr("server_settings.members.not_all_members_are_shown_use_search_to"),
        ));
    }
    match &draft.members {
        None => notes.push(note(ui, tr("common.loading"))),
        Some(Err(error)) => notes.push(problem(ui, error.clone())),
        Some(Ok(_)) if shown == 0 => notes.push(note(
            ui,
            tr("server_settings.members.no_members_were_found"),
        )),
        Some(Ok(_)) => {}
    }
    notes
}

pub(crate) fn role_members(ui: Ui<'_>, edit: &Edit<'_>) -> AnyElement {
    let may_add = edit.lock.is_none() && !edit.everyone() && edit.role.managed.is_none();
    let ready = !edit.core.saving;
    let search = ui.screen.fields.input(MEMBER_SEARCH, "");
    let add = button(
        "role-add-members",
        tr("server_settings.members.add_members"),
        ButtonKind::Primary,
        (ready && may_add).then(|| send_role(ui, RoleInput::AddMembers)),
    );
    let shown = edit.page.shown_members().len();
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap(px(metrics::SPACE_LG))
        .child(
            line()
                .gap(px(metrics::SPACE_MD))
                .child(div().flex_1().children(search))
                .child(add),
        )
        .children(notes(ui, edit, shown))
        .child(list(ui, shown, ready && may_add))
        .into_any_element()
}
