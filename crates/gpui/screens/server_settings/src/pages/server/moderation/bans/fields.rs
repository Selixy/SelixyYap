use gpui::Context;
use selixyyap_core::{
    application::{Action, BanInput, BansPage},
    i18n::tr,
};

use crate::{common::Want, root::ServerSettings};

pub(super) const SEARCH: &str = "bans-search";

fn typed(screen: &mut ServerSettings, _: &str, text: String, cx: &mut Context<'_, ServerSettings>) {
    screen.dispatch(Action::Bans(BanInput::Query(text)), cx);
}

fn submitted(screen: &mut ServerSettings, _: &str, cx: &mut Context<'_, ServerSettings>) {
    screen.dispatch(Action::Bans(BanInput::Search), cx);
}

pub(crate) fn ban_fields(page: &BansPage) -> Vec<Want> {
    vec![
        Want::new(SEARCH, page.query.clone(), typed)
            .hint(tr(
                "server_settings.moderation.search_bans_by_user_id_or_username",
            ))
            .submit(submitted),
    ]
}
