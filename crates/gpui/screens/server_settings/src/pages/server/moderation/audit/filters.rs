use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{AUDIT_ACTIONS, Action, AuditInput, AuditLogPage},
    i18n::tr,
};
use selixyyap_gpui_kit::metrics;

use crate::common::{Pick, Ui, select, stack};

fn filter(
    ui: Ui<'_>,
    (id, words): (&'static str, &'static str),
    shown: String,
    picks: Vec<Pick>,
) -> AnyElement {
    stack()
        .w(px(metrics::AUDIT_FILTER_WIDTH))
        .flex_none()
        .gap(px(metrics::SPACE_XS))
        .child(
            div()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::AUDIT_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ui.ink(|theme| theme.text))
                .child(tr(words)),
        )
        .child(select(ui, id, shown, picks))
        .into_any_element()
}

fn pick(ui: Ui<'_>, label: &str, chosen: bool, input: AuditInput) -> Pick {
    let press = ui.handle.send(move || Action::AuditLog(input.clone()));
    Pick::new(label.to_owned(), press).chosen(chosen)
}

pub(super) fn by_user(ui: Ui<'_>, page: &AuditLogPage) -> AnyElement {
    let all = tr("server_settings.moderation.all_users");
    let mut shown = all.to_owned();
    let mut picks = Vec::new();
    if !page.fetching() {
        picks.push(pick(ui, all, page.user.is_none(), AuditInput::User(None)));
        for (id, user) in &page.actors {
            let chosen = page.user.as_ref() == Some(id);
            picks.push(pick(
                ui,
                &user.name,
                chosen,
                AuditInput::User(Some(id.clone())),
            ));
        }
    }
    if let Some((_, user)) = page
        .actors
        .iter()
        .find(|(id, _)| page.user.as_ref() == Some(id))
    {
        shown = user.name.clone();
    }
    filter(
        ui,
        ("audit-user", "server_settings.moderation.filter_by_user"),
        shown,
        picks,
    )
}

pub(super) fn by_action(ui: Ui<'_>, page: &AuditLogPage) -> AnyElement {
    let all = tr("server_settings.moderation.all_actions");
    let mut shown = all;
    let mut picks = Vec::new();
    if !page.fetching() {
        picks.push(pick(
            ui,
            all,
            page.action.is_none(),
            AuditInput::Action(None),
        ));
        for (number, name) in AUDIT_ACTIONS.iter() {
            let chosen = page.action == Some(*number);
            picks.push(pick(ui, name, chosen, AuditInput::Action(Some(*number))));
        }
    }
    if let Some((_, name)) = AUDIT_ACTIONS
        .iter()
        .find(|(number, _)| page.action == Some(*number))
    {
        shown = name;
    }
    filter(
        ui,
        (
            "audit-action",
            "server_settings.moderation.filter_by_action",
        ),
        shown.to_owned(),
        picks,
    )
}
