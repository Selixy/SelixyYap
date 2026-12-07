// La page Membres : titre, recherche et tri, titres de colonnes, liste virtuelle et pied de page.

use std::ops::Range;

use gpui::{
    AnyElement, App, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use selixyyap_core::{
    application::{Application, MembersPage, ServerSettings, SettingsPage},
    chat::Permission,
    clock,
    i18n::tr,
};
use selixyyap_gpui_kit::{HuggingList, border_subtle, color, metrics};
use selixyyap_server_settings::{JOIN_COLUMN, MEMBER_COLUMNS};

use super::{
    bars::{head, members_footer},
    check::{all_check, selection_bar},
    row::member_row,
};
use crate::{
    common::{Env, Ui, note, stack, title},
    pages::server::people::table::headings_with,
};

const HEAD_HEIGHT: f32 = 48.0;
const FOOT_HEIGHT: f32 = 45.0;
const HEAD_TITLE: f32 = 40.0;

fn open(app: &Application) -> Option<(&ServerSettings, &MembersPage)> {
    let core = app.state.server_settings.as_ref()?;
    match core.page.as_ref()? {
        SettingsPage::Members(page) => Some((core, &**page)),
        _ => None,
    }
}

fn rows(env: &Env, range: Range<usize>, cx: &App) -> Vec<AnyElement> {
    env.with(cx, |ui| {
        let Some((core, page)) = open(ui.app) else {
            return Vec::new();
        };
        let join = ui.app.may(&core.server, Permission::ManageServer);
        let roles = ui.app.server_roles(&core.server);
        let now = clock::now_ms();
        let shown = page.on_page();
        range
            .filter_map(|index| {
                let listed = shown.get(index)?;
                Some(member_row(ui, index, listed, (&roles, join, now)))
            })
            .collect()
    })
    .unwrap_or_default()
}

fn list(ui: Ui<'_>, page: &MembersPage) -> AnyElement {
    let env = Env::of(ui);
    let id = SharedString::from(format!(
        "members-rows {} {} {} {}",
        page.page, page.page_size, page.sort, page.text
    ));
    HuggingList::new(id, page.on_page().len(), move |index, _, cx| {
        rows(&env, index..index + 1, cx)
            .pop()
            .unwrap_or_else(|| div().into_any_element())
    })
    .into_any_element()
}

pub(crate) fn members_page(ui: Ui<'_>, core: &ServerSettings, page: &MembersPage) -> AnyElement {
    let join = ui.app.may(&core.server, Permission::ManageServer);
    let titles = MEMBER_COLUMNS
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != JOIN_COLUMN || join)
        .map(|(_, column)| *column);
    let users = page
        .on_page()
        .iter()
        .map(|listed| listed.person.id.clone())
        .collect();
    let mut table = stack()
        .min_h_0()
        .gap(px(0.0))
        .overflow_hidden()
        .rounded(px(metrics::TABLE_RADIUS))
        .bg(ui.ink(|theme| theme.chat))
        .child(
            div()
                .h(px(HEAD_HEIGHT))
                .px(px(metrics::SPACE_SM))
                .flex()
                .items_center()
                .child(head(ui, page)),
        )
        .child(headings_with(ui, Some(all_check(ui, users)), titles));
    if page.indexing {
        table = table.child(note(
            ui,
            tr("server_settings.people.before_searching_we_need_to_index_this_s"),
        ));
    }
    let middle = if page.on_page().is_empty() && page.fetching() {
        let loading = (!page.indexing).then(|| note(ui, tr("common.loading")));
        div().children(loading).into_any_element()
    } else if page.on_page().is_empty() {
        div()
            .flex()
            .items_center()
            .justify_center()
            .child(note(
                ui,
                tr("server_settings.people.no_members_match_these_search_results"),
            ))
            .into_any_element()
    } else {
        list(ui, page)
    };
    let footer = div()
        .h(px(FOOT_HEIGHT))
        .border_t_1()
        .border_color(color(border_subtle(ui.cx)))
        .px(px(metrics::SPACE_MD))
        .flex()
        .items_center()
        .child(members_footer(ui, page));
    let head_line = div()
        .h(px(HEAD_TITLE))
        .flex()
        .items_center()
        .child(title(ui, tr("server_settings.people.server_members")));
    stack()
        .flex_none()
        .w(px(metrics::LAYER_TABLE_PAGE))
        .h_full()
        .min_h_0()
        .pl(px(metrics::SPACE_XS))
        .gap(px(metrics::SPACE_SM))
        .child(head_line)
        .child(table.child(middle).child(footer))
        .children(selection_bar(ui))
        .into_any_element()
}
