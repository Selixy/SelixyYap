use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, BanInput, BansPage},
    i18n::tr,
};

use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, metrics};

use crate::{
    common::{Ui, Want, entry, line},
    root::ServerSettings,
};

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
            .search(false)
            .submit(submitted),
    ]
}

pub(super) fn search(ui: Ui<'_>, page_: &BansPage) -> AnyElement {
    let press = (!page_.fetching).then(|| ui.handle.send(|| Action::Bans(BanInput::Search)));
    let go = Button::new("bans-search-go", tr("server_settings.moderation.search"))
        .kind(ButtonKind::Primary)
        .size(ButtonSize::Md);
    let go = match press {
        Some(press) => go.on_click(press),
        None => go.disabled(true),
    };
    line()
        .gap(px(metrics::SPACE_XS))
        .child(div().flex_1().min_w_0().child(entry(ui, (SEARCH, ""), "", true)))
        .child(go)
        .into_any_element()
}
