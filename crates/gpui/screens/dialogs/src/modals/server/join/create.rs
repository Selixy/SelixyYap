use gpui::{Context, ElementId, Entity, IntoElement, ParentElement, SharedString, Styled};
use selixyyap_core::{
    application::{Action, JoinDialog, NewServer, ServerPurpose, ServerStep, TEMPLATES},
    i18n::tr,
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, ModalSize};
use selixyyap_gpui_session::Session;

use super::Join;
use crate::common::{
    Host, Sheet, clicked, closing, confirming, note, pick_files, problem, required, sending, stack,
};

fn option(
    id: ElementId,
    label: impl Into<SharedString>,
    action: impl Fn() -> Action + 'static,
    cx: &Context<'_, Host<Join>>,
) -> Button {
    Button::new(id, label)
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Lg)
        .flex_1()
        .on_click(clicked(move |_| Some(action()), cx))
}

fn template_step(cx: &Context<'_, Host<Join>>) -> Vec<gpui::AnyElement> {
    let mine = option(
        ElementId::from("create-template-mine"),
        tr("server_dialogs.create_my_own"),
        || Action::ChooseServerTemplate(None),
        cx,
    );
    let templates = TEMPLATES.iter().enumerate().map(|(index, (code, name))| {
        option(
            ElementId::from(("create-template", index)),
            *name,
            move || Action::ChooseServerTemplate(Some((*code).to_owned())),
            cx,
        )
    });
    std::iter::once(mine)
        .chain(templates)
        .map(|button| button.into_any_element())
        .collect()
}

fn purpose_step(cx: &Context<'_, Host<Join>>) -> Vec<gpui::AnyElement> {
    vec![
        option(
            ElementId::from("create-purpose-friends"),
            tr("server_dialogs.for_me_and_my_friends"),
            || Action::ChooseServerPurpose(ServerPurpose::Friends),
            cx,
        )
        .into_any_element(),
        option(
            ElementId::from("create-purpose-club"),
            tr("server_dialogs.for_a_club"),
            || Action::ChooseServerPurpose(ServerPurpose::Club),
            cx,
        )
        .into_any_element(),
    ]
}

fn details_step(
    shown: &Join,
    new: &NewServer,
    cx: &Context<'_, Host<Join>>,
) -> Vec<gpui::AnyElement> {
    let icon = new
        .icon
        .as_ref()
        .and_then(|path| path.file_name())
        .map(|name| note(name.to_string_lossy().into_owned(), cx).into_any_element());
    let choose = Button::new("create-icon", tr("common.change_server_icon"))
        .kind(ButtonKind::Secondary)
        .on_click(cx.listener(move |_, _, _, cx| {
            pick_files(tr("common.change_server_icon"), Action::PickServerIcon, cx);
        }))
        .into_any_element();
    let mut parts = vec![
        required(
            tr("server_dialogs.server_name_label"),
            shown.name.clone(),
            cx,
        )
        .into_any_element(),
        choose,
    ];
    parts.extend(icon);
    parts
}

pub(super) fn body(
    shown: &Join,
    _: &JoinDialog,
    new: &NewServer,
    _: &Entity<Session>,
    cx: &Context<'_, Host<Join>>,
) -> Sheet {
    let title = tr("rail.add_a_server");
    let (subtitle, parts) = match new.step {
        ServerStep::Template => (tr("server_dialogs.templates_title"), template_step(cx)),
        ServerStep::Purpose => (tr("server_dialogs.purpose_title"), purpose_step(cx)),
        ServerStep::Details => (
            tr("server_dialogs.details_title"),
            details_step(shown, new, cx),
        ),
    };
    let sheet = Sheet::new("join-create")
        .size(ModalSize::Small)
        .centered()
        .title(title)
        .subtitle(subtitle)
        .child(stack().children(parts))
        .children(new.error.clone().map(|error| problem(error, cx)))
        .footer(
            sending(
                "create-join",
                tr("server_dialogs.join_a_server"),
                || Action::CloseCreateServer,
                cx,
            )
            .flex_none(),
        );
    let sheet = match new.step {
        ServerStep::Template => sheet,
        ServerStep::Purpose | ServerStep::Details => sheet.footer(
            sending(
                "create-back",
                tr("common.back"),
                || Action::BackServerStep,
                cx,
            )
            .flex_none(),
        ),
    };
    let sheet = sheet.footer(closing(tr("common.cancel"), cx).flex_none());
    match new.step {
        ServerStep::Details => sheet.footer(
            confirming(
                tr("header_popovers.create"),
                ButtonKind::Primary,
                !new.saving,
                cx,
            )
            .flex_none(),
        ),
        ServerStep::Template | ServerStep::Purpose => sheet,
    }
}
