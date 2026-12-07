use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::Action, i18n::tr, selixyyap_discord::email_settings::CATEGORIES,
};
use selixyyap_gpui_kit::{ButtonKind, ButtonSize, metrics};

use crate::common::{Toggle, Ui, button, page_section_about, setting_label};

const WORDS: [(&str, &str); 5] = [
    (
        "settings.notifications.email_communication",
        "settings.notifications.email_communication_about",
    ),
    (
        "settings.notifications.email_social",
        "settings.notifications.email_social_about",
    ),
    (
        "settings.notifications.email_updates",
        "settings.notifications.email_updates_about",
    ),
    (
        "settings.notifications.email_tips",
        "settings.notifications.email_tips_about",
    ),
    (
        "settings.notifications.email_recommendations",
        "settings.notifications.email_recommendations_about",
    ),
];

fn category(
    ui: Ui<'_>,
    name: &'static str,
    (label, about): (&'static str, &'static str),
) -> AnyElement {
    let state = ui.handle.session().read(ui.cx).state();
    let on = state
        .account_emails
        .iter()
        .any(|(known, on)| known == name && *on);
    let press = ui
        .handle
        .send(move || Action::SetEmails(vec![(name.to_owned(), !on)]));
    Toggle::new(tr(label), on)
        .about(tr(about))
        .row(ui, name, Some(press))
}

fn unsubscribe(ui: Ui<'_>) -> AnyElement {
    let state = ui.handle.session().read(ui.cx).state();
    let any = state
        .account_emails
        .iter()
        .any(|(name, on)| *on && CATEGORIES.contains(&name.as_str()));
    let press = any.then(|| {
        ui.handle
            .send(|| Action::SetEmails(CATEGORIES.map(|name| (name.to_owned(), false)).to_vec()))
    });
    div()
        .flex()
        .items_center()
        .justify_between()
        .py(px(metrics::SPACE_SM))
        .child(setting_label(
            ui,
            tr("settings.notifications.email_unsubscribe_all"),
        ))
        .child(
            button(
                "email-unsubscribe",
                tr("settings.notifications.email_unsubscribe"),
                ButtonKind::SecondaryDanger,
                press,
            )
            .size(ButtonSize::Md),
        )
        .into_any_element()
}

pub(in crate::pages::general::notifications) fn email_section(ui: Ui<'_>) -> AnyElement {
    let mut rows: Vec<AnyElement> = CATEGORIES
        .into_iter()
        .zip(WORDS)
        .map(|(name, words)| category(ui, name, words))
        .collect();
    rows.push(unsubscribe(ui));
    page_section_about(
        ui,
        tr("settings.notifications.email"),
        tr("settings.notifications.email_about"),
        rows,
    )
}
