use gpui::{
    AnyElement, ElementId, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::{
    application::{Action, ChannelInput, ChannelSettingsScreen},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, Modal, ModalSize, metrics};
use selixyyap_server_settings::role_colour;

use crate::{
    common::{Ui, avatar, button, heading, label, line, note},
    pages::channel::frame::SEARCH,
};

const DOT: f32 = 10.0;
const FACE: f32 = 26.0;

fn row(
    ui: Ui<'_>,
    id: impl Into<ElementId>,
    face: AnyElement,
    make: impl Fn() -> Action + 'static,
) -> AnyElement {
    let hover = ui.ink(|theme| theme.row_hover);
    let press = ui.handle.send(make);
    line()
        .id(id)
        .px(px(metrics::SPACE_XS))
        .py(px(metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_XS))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .on_click(press)
        .child(face)
        .into_any_element()
}

pub(crate) fn add_dialog(ui: Ui<'_>, core: &ChannelSettingsScreen) -> Option<AnyElement> {
    let adding = core.permissions.adding.as_ref()?;
    let listed = ui.app.listed_overwrites();
    let free = |id: &str| !listed.iter().any(|known| known.id == id);
    let query = adding.query.trim().to_lowercase();
    let roles = ui
        .app
        .server_roles(&core.room)
        .into_iter()
        .filter(|role| free(&role.id))
        .filter(|role| query.is_empty() || role.name.to_lowercase().contains(&query))
        .collect::<Vec<_>>();
    let members = adding.found.iter().filter(|member| free(&member.id));
    let mut modal = Modal::new("channel-add")
        .title(tr("channel_settings.add"))
        .size(ModalSize::Small);
    if let Some(input) = ui.screen.fields.input(SEARCH, "") {
        modal = modal.child(div().w_full().child(input));
    }
    if !roles.is_empty() {
        modal = modal.child(heading(ui, tr("common.roles")));
    }
    for (index, role) in roles.into_iter().enumerate() {
        let dot = div()
            .flex_none()
            .size(px(DOT))
            .rounded(px(DOT))
            .bg(gpui::rgb(role_colour(role.color.unwrap_or(0))));
        let face = line()
            .child(dot)
            .child(label(ui, role.name))
            .into_any_element();
        let id = role.id;
        let make = move || Action::ChannelSettings(ChannelInput::Add(id.clone(), None));
        modal = modal.child(row(ui, ("add-role", index), face, make));
    }
    let members: Vec<_> = members.collect();
    if !members.is_empty() {
        modal = modal.child(heading(ui, tr("common.members")));
    }
    for (index, member) in members.into_iter().enumerate() {
        let picture = (member.avatar.as_str(), member.name.as_str());
        let names = line()
            .child(label(ui, member.name.clone()))
            .children(member.username.clone().map(|username| note(ui, username)));
        let face = line()
            .child(avatar(ui, ("add-avatar", index), picture, FACE))
            .child(names)
            .into_any_element();
        let found = member.clone();
        let make = move || {
            let input = ChannelInput::Add(found.id.clone(), Some(found.clone()));
            Action::ChannelSettings(input)
        };
        modal = modal.child(row(ui, ("add-member", index), face, make));
    }
    let close = || Action::ChannelSettings(ChannelInput::Adding(false));
    let cancel = button(
        "add-cancel",
        tr("common.cancel"),
        ButtonKind::Secondary,
        Some(ui.handle.send(close)),
    );
    let dismiss = ui.handle.send(close);
    Some(
        modal
            .on_dismiss(move |window, cx| dismiss(&gpui::ClickEvent::default(), window, cx))
            .footer(cancel)
            .into_any_element(),
    )
}
