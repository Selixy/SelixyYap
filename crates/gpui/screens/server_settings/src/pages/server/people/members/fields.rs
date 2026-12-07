// La recherche des membres : la frappe attend la fin de la saisie, Entrée cherche tout de suite.

use gpui::Context;
use selixyyap_core::{
    application::{Action, MemberInput},
    i18n::tr,
};
use selixyyap_server_settings::SETTLE;

use crate::{common::Want, root::ServerSettings};

pub(super) const SEARCH: &str = "members-search";

fn typed(
    screen: &mut ServerSettings,
    _item: &str,
    text: String,
    cx: &mut Context<'_, ServerSettings>,
) {
    let timer = cx.background_executor().timer(SETTLE);
    screen.local.settle = Some(cx.spawn(async move |screen, cx| {
        timer.await;
        screen
            .update(cx, |screen, cx| {
                screen.dispatch(Action::Members(MemberInput::Search(text)), cx);
            })
            .ok();
    }));
}

fn submitted(screen: &mut ServerSettings, item: &str, cx: &mut Context<'_, ServerSettings>) {
    let Some(input) = screen.fields.input(SEARCH, item) else {
        return;
    };
    let text = input.read(cx).text().to_owned();
    screen.local.settle = None;
    screen.dispatch(Action::Members(MemberInput::Search(text)), cx);
}

pub(crate) fn members_fields() -> Vec<Want> {
    vec![
        Want::new(SEARCH, "", typed)
            .hint(tr("server_settings.people.search_by_username_or_id"))
            .search(true)
            .submit(submitted),
    ]
}
