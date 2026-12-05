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
use selixyyap_gpui_kit::{ScrolledList, metrics};
use selixyyap_server_settings::{JOIN_COLUMN, MEMBER_COLUMNS};

use super::{
    bars::{head, members_footer},
    check::all_check,
    row::member_row,
};
use crate::{
    common::{Env, Ui, note, stack, title},
    pages::server::people::table::headings_with,
};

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
    ScrolledList::new(id, page.on_page().len(), move |range, _, cx| {
        rows(&env, range, cx)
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
        .flex_1()
        .min_h_0()
        .gap(px(0.0))
        .overflow_hidden()
        .rounded(px(metrics::TABLE_RADIUS))
        .bg(ui.ink(|theme| theme.raised))
        .child(div().px(px(metrics::SPACE_SM)).py(px(metrics::SPACE_XS)).child(head(ui, page)))
        .child(headings_with(ui, Some(all_check(ui, users)), titles));
    if page.indexing {
        table = table.child(note(
            ui,
            tr("server_settings.people.before_searching_we_need_to_index_this_s"),
        ));
    }
    let middle = if page.on_page().is_empty() && page.fetching() {
        let loading = (!page.indexing).then(|| note(ui, tr("common.loading")));
        div().flex_1().children(loading).into_any_element()
    } else if page.on_page().is_empty() {
        div()
            .flex()
            .flex_1()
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
        .px(px(metrics::SPACE_SM))
        .py(px(metrics::SPACE_XS))
        .child(members_footer(ui, page));
    let head_line = title(ui, tr("server_settings.people.server_members"));
    stack()
        .flex_1()
        .min_h_0()
        .gap(px(metrics::SPACE_SM))
        .child(head_line)
        .child(table.child(middle).child(footer))
        .into_any_element()
}
