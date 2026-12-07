// Le haut et le pied de la liste des membres : recherche, tri, taille de page et pagination.

use gpui::{
    AnyElement, Div, FontWeight, HighlightStyle, IntoElement, ParentElement, Styled, StyledText,
    div, px,
};
use selixyyap_core::{
    application::{Action, MEMBER_PAGE_SIZES, MEMBER_SORTS, MemberInput, MembersPage},
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{ButtonKind, Icon, metrics};
use selixyyap_server_settings::PAGE_SIZES;

use super::fields::SEARCH;
use crate::common::{Dropdown, MenuHost, Pager, Pick, Ui, button, line, note, pager, select};

const SIZE_WIDTH: f32 = 80.0;
const SEARCH_WIDTH: f32 = 250.0;

fn counted(ui: Ui<'_>, words: String, count: &str) -> Div {
    let bold = words
        .find(count)
        .map(|at| (at..at + count.len(), HighlightStyle::from(FontWeight::BOLD)));
    div()
        .flex_1()
        .text_size(px(metrics::TEXT_SIZE))
        .text_color(ui.ink(|theme| theme.muted))
        .child(StyledText::new(words).with_highlights(bold))
}

fn page_size(ui: Ui<'_>, page: &MembersPage) -> AnyElement {
    let chosen = MEMBER_PAGE_SIZES
        .iter()
        .position(|size| *size == page.page_size);
    let picks = MEMBER_PAGE_SIZES
        .iter()
        .zip(PAGE_SIZES)
        .map(|(size, name)| {
            let size = *size;
            let press = ui
                .handle
                .send(move || Action::Members(MemberInput::PageSize(size)));
            Pick::new(name, press).chosen(page.page_size == size)
        })
        .collect();
    let shown = chosen.map_or("", |index| PAGE_SIZES[index]);
    div()
        .flex_none()
        .w(px(SIZE_WIDTH))
        .child(select(ui, "members-page-size", shown, picks))
        .into_any_element()
}

pub(super) fn members_footer(ui: Ui<'_>, page: &MembersPage) -> AnyElement {
    let total = page.count();
    let count = if page.members.is_empty() && page.fetching() {
        "...".to_owned()
    } else {
        total.to_string()
    };
    let sized = total > MEMBER_PAGE_SIZES[0] as u64;
    let words = if sized {
        fill(tr("server_settings.people.members_of"), &[&count])
    } else {
        fill(
            if total == 1 {
                tr("server_settings.people.showing_member")
            } else {
                tr("server_settings.people.showing_members")
            },
            &[&count],
        )
    };
    let paged = total > page.page_size as u64 || page.fetching();
    line()
        .flex_none()
        .children(sized.then(|| note(ui, tr("server_settings.people.showing")).flex_none()))
        .children(sized.then(|| page_size(ui, page)))
        .child(counted(ui, words, &count))
        .children(paged.then(|| {
            let spec = Pager {
                id: "members",
                words: "common.0_of_1",
                at: page.page,
                pages: page.pages(),
                more: !page.fetching(),
            };
            pager(ui, spec, |to| Action::Members(MemberInput::Page(to)))
        }))
        .into_any_element()
}

fn sort(ui: Ui<'_>, page: &MembersPage) -> AnyElement {
    let chosen = usize::from(page.sort.max(1) - 1);
    let picks: Vec<Pick> = MEMBER_SORTS
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let sort = index as u8 + 1;
            let press = ui
                .handle
                .send(move || Action::Members(MemberInput::Sort(sort)));
            Pick::new(tr(name), press).chosen(index == chosen)
        })
        .collect();
    let open = ui.handle.act(move |screen, event, _| {
        screen.open_menu(Dropdown::new(event.position(), picks.clone()));
    });
    button(
        "members-sort",
        tr("server_settings.people.sort"),
        ButtonKind::Secondary,
        Some(open),
    )
    .icon(Icon::ArrowUpDown)
    .into_any_element()
}

pub(super) fn head(ui: Ui<'_>, page: &MembersPage) -> AnyElement {
    let words = if page.searched() {
        tr("server_settings.people.search_results")
    } else {
        tr("server_settings.people.recent_members")
    };
    let search = ui
        .screen
        .fields
        .input(SEARCH, "")
        .map(|input| div().flex_none().w(px(SEARCH_WIDTH)).child(input));
    line()
        .child(
            div()
                .flex_1()
                .text_size(px(metrics::TEXT_SIZE))
                .font_weight(FontWeight::MEDIUM)
                .child(words),
        )
        .children(search)
        .child(sort(ui, page))
        .into_any_element()
}
