use gpui::{
    AnyElement, ClickEvent, ClipboardItem, IntoElement, ParentElement, SharedString, Styled, div,
    px,
};
use selixyyap_core::{
    application::{Action, ServerSettings, SettingsPage, TemplateInput},
    clock,
    i18n::{fill, tr},
    links::SERVER_TEMPLATE_HOST,
    template::ServerTemplate,
};
use selixyyap_gpui_kit::{Button, ButtonKind, Modal, ModalSize, metrics};

use crate::common::{Ui, answers, boxed, line, note, problem, stack};

fn link_row(ui: Ui<'_>, url: String) -> AnyElement {
    let copied = url.clone();
    let copy = Button::new("template-copy", SharedString::from(tr("common.copy")))
        .on_click(move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(copied.clone())));
    stack()
        .child(note(ui, tr("server_settings.template.link")))
        .child(line().child(boxed(ui, url).flex_1()).child(copy))
        .into_any_element()
}

fn named(id: &'static str, key: &'static str, kind: ButtonKind, busy: bool) -> Button {
    Button::new(id, SharedString::from(tr(key)))
        .kind(kind)
        .disabled(busy)
}

fn buttons(ui: Ui<'_>, known: &ServerTemplate, busy: bool) -> AnyElement {
    let send = |input: TemplateInput| ui.handle.send(move || Action::ServerTemplate(input));
    let url = format!("{SERVER_TEMPLATE_HOST}{}", known.code);
    let sync = known.dirty.then(|| {
        named(
            "template-sync",
            "server_settings.template.sync",
            ButtonKind::Primary,
            busy,
        )
        .on_click(send(TemplateInput::Sync))
    });
    let delete = named(
        "template-delete",
        "server_settings.template.delete",
        ButtonKind::SecondaryDanger,
        busy,
    )
    .on_click(send(TemplateInput::AskDelete));
    let preview = named(
        "template-preview",
        "server_settings.template.preview",
        ButtonKind::Secondary,
        busy,
    )
    .on_click(move |_, _, cx| cx.open_url(&url));
    div()
        .flex()
        .w_full()
        .justify_between()
        .child(div().children(sync))
        .child(
            div()
                .flex()
                .gap(px(metrics::SPACE_MD))
                .child(delete)
                .child(preview),
        )
        .into_any_element()
}

pub(super) fn existing(ui: Ui<'_>, known: &ServerTemplate, busy: bool) -> AnyElement {
    let url = format!("{SERVER_TEMPLATE_HOST}{}", known.code);
    let unsynced = known
        .dirty
        .then(|| problem(ui, tr("server_settings.template.unsynced")));
    let last = known.dirty.then(|| {
        let day = clock::day(known.updated);
        note(ui, fill(tr("server_settings.template.last_sync"), &[&day]))
    });
    stack()
        .gap(px(metrics::TEMPLATE_SECTION_GAP))
        .child(link_row(ui, url))
        .children(unsynced)
        .child(buttons(ui, known, busy))
        .children(last)
        .into_any_element()
}

pub(crate) fn template_dialog(ui: Ui<'_>, core: &ServerSettings) -> Option<AnyElement> {
    let Some(SettingsPage::Template(page)) = &core.page else {
        return None;
    };
    if !page.deleting {
        return None;
    }
    let cancel = || Action::ServerTemplate(TemplateInput::CancelDelete);
    let confirm = || Action::ServerTemplate(TemplateInput::Delete);
    let dismiss = ui.handle.send(cancel);
    let modal = Modal::new("template-delete-ask")
        .title(SharedString::from(tr("server_settings.template.delete")))
        .size(ModalSize::Small)
        .on_dismiss(move |window, cx| dismiss(&ClickEvent::default(), window, cx))
        .child(note(ui, tr("server_settings.template.delete_ask")));
    let done = (
        tr("server_settings.template.delete").into(),
        ButtonKind::Danger,
        Some(ui.handle.send(confirm)),
    );
    Some(answers(modal, Some(ui.handle.send(cancel)), done).into_any_element())
}
