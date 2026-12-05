use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, BanInput, BansPage, SettingsPage},
    i18n::tr,
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Glyph, Icon, ScrolledList, metrics};

use super::{fields::SEARCH, row::ban_row};
use crate::common::{Env, Pager, Ui, entry, intro, line, note, page, pager, stack, title};

fn search(ui: Ui<'_>, page_: &BansPage) -> AnyElement {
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
        .child(Glyph::new(Icon::Search).size(metrics::ICON_SMALL).color(ui.ink(|theme| theme.muted)))
        .child(div().flex_1().min_w_0().child(entry(ui, (SEARCH, ""), "", true)))
        .child(go)
        .into_any_element()
}

fn none(ui: Ui<'_>) -> AnyElement {
    stack()
        .flex_1()
        .min_h_0()
        .items_center()
        .justify_center()
        .text_center()
        .gap(px(metrics::SPACE_MD))
        .rounded(px(metrics::RADIUS_SM))
        .border(px(metrics::BORDER))
        .border_color(ui.ink(|theme| theme.outline))
        .child(Glyph::new(Icon::Gavel).size(metrics::EMPTY_ART).color(ui.ink(|theme| theme.muted)))
        .child(title(ui, tr("server_settings.moderation.no_bans")))
        .child(note(
            ui,
            tr("server_settings.moderation.you_haven_t_banned_anybody_nbut_if_and_w"),
        ))
        .into_any_element()
}

fn rows(ui: Ui<'_>, count: usize) -> AnyElement {
    let env = Env::of(ui);
    ScrolledList::new("bans", count, move |range, _, cx| {
        env.with(cx, |ui| {
            let Some(SettingsPage::Bans(page_)) = ui
                .app
                .state
                .server_settings
                .as_ref()
                .and_then(|core| core.page.as_ref())
            else {
                return Vec::new();
            };
            let shown = page_.on_page();
            range
                .filter_map(|index| shown.get(index).map(|ban| (index, ban)))
                .map(|(index, ban)| ban_row(ui, index, &ban.user))
                .collect()
        })
        .unwrap_or_default()
    })
    .into_any_element()
}

fn list(ui: Ui<'_>, page_: &BansPage) -> AnyElement {
    let count = page_.on_page().len();
    if count == 0 && page_.fetching {
        return note(ui, tr("common.loading")).into_any_element();
    }
    if count == 0 {
        return none(ui);
    }
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .child(rows(ui, count))
        .into_any_element()
}

pub(crate) fn bans_page(ui: Ui<'_>, page_: &BansPage) -> AnyElement {
    let pages = page_.pages();
    page()
        .flex_1()
        .min_h_0()
        .px(px(metrics::BANS_INSET))
        .child(title(ui, tr("server_settings.moderation.server_ban_list")))
        .child(intro(
            ui,
            tr("server_settings.moderation.bans_by_default_are_by_account_and_ip_na"),
        ))
        .child(search(ui, page_))
        .child(list(ui, page_))
        .children((pages > 1).then(|| {
            let spec = Pager {
                id: "bans",
                words: "server_settings.moderation.page_0_of_1",
                at: page_.page,
                pages,
                more: true,
            };
            div()
                .flex()
                .justify_center()
                .child(pager(ui, spec, |to| Action::Bans(BanInput::Page(to))))
        }))
        .into_any_element()
}
