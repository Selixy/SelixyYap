use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, list, px};
use selixyyap_core::{
    application::{Action, AuditInput, AuditLogPage, SettingsPage},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, Scrollbar, ScrollbarOverlay, metrics};

use super::{
    entry::audit_row,
    filters::{by_action, by_user},
};
use crate::common::{Env, Ui, button, empty, line, note, page, rule, title};

fn more(ui: Ui<'_>, page: &AuditLogPage) -> AnyElement {
    let fetching = page.fetching();
    let press = (!fetching).then(|| ui.handle.send(|| Action::AuditLog(AuditInput::More)));
    let label = if fetching {
        tr("common.loading")
    } else {
        tr("server_settings.moderation.load_more")
    };
    div()
        .flex()
        .justify_center()
        .py(px(metrics::SPACE_XS))
        .child(button("audit-more", label, ButtonKind::Secondary, press))
        .into_any_element()
}

fn rows(ui: Ui<'_>, page_: &AuditLogPage) -> AnyElement {
    let count = page_.rows.len() + usize::from(page_.older);
    let env = Env::of(ui);
    ui.screen.local.audit.sync(&env, page_, count);
    let state = ui.screen.local.audit.state.clone();
    let rows = list(state.clone(), move |index, _, cx| {
        env.with(cx, |ui| {
            let Some(SettingsPage::AuditLog(page_)) = ui
                .app
                .state
                .server_settings
                .as_ref()
                .and_then(|core| core.page.as_ref())
            else {
                return div().into_any_element();
            };
            if index < page_.rows.len() {
                audit_row(ui, page_, index)
            } else {
                more(ui, page_)
            }
        })
        .unwrap_or_else(|| div().into_any_element())
    })
    .size_full();
    ScrollbarOverlay::new("audit-bar", state)
        .kind(Scrollbar::Auto)
        .on(rows)
        .into_any_element()
}

fn body(ui: Ui<'_>, page_: &AuditLogPage) -> AnyElement {
    if page_.rows.is_empty() && page_.fetching() {
        return note(ui, tr("common.loading")).into_any_element();
    }
    if page_.rows.is_empty() && page_.failed {
        return empty(
            ui,
            tr("server_settings.moderation.this_is_awkward"),
            tr("server_settings.moderation.we_broke_something_come_back_later"),
        );
    }
    if page_.rows.is_empty() {
        return empty(
            ui,
            tr("server_settings.moderation.no_logs_yet"),
            tr("server_settings.moderation.once_moderators_begin_moderating_you_can"),
        );
    }
    div()
        .flex_1()
        .min_h_0()
        .pt(px(metrics::AUDIT_LIST_TOP))
        .child(rows(ui, page_))
        .into_any_element()
}

pub(crate) fn audit_page(ui: Ui<'_>, page_: &AuditLogPage) -> AnyElement {
    let head = line()
        .items_end()
        .gap(px(metrics::SPACE_MD))
        .child(div().flex_1().child(title(ui, tr("common.audit_log"))))
        .child(by_user(ui, page_))
        .child(by_action(ui, page_));
    page()
        .flex_1()
        .min_h_0()
        .child(head)
        .child(rule())
        .child(body(ui, page_))
        .into_any_element()
}
