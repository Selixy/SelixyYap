use gpui::{
    AnyElement, App, Div, Entity, FontWeight, IntoElement, ParentElement, Pixels, Styled, canvas,
    div, point, px,
};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Glyph, Icon, Menu, MenuItem, Popout, color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::status::{StatusMenu, Submenu};

fn dispatch(
    session: &Entity<Session>,
    action: impl Fn() -> Action + 'static,
) -> impl Fn(&mut App) + 'static {
    let session = session.clone();
    move |cx| {
        let action = action();
        session.update(cx, |session, cx| {
            session.dispatch(Action::CloseProfile, cx);
            session.dispatch(action, cx);
        });
    }
}

fn active_check(cx: &App) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(metrics::ACCOUNT_SWITCH_CHECK))
        .rounded_full()
        .bg(color(theme(cx).accent))
        .child(
            Glyph::new(Icon::Check)
                .size(metrics::ACCOUNT_SWITCH_CHECK_MARK)
                .color(color(theme(cx).on_accent)),
        )
}

pub fn switch_menu(
    session: &Entity<Session>,
    state: &StatusMenu,
    (card_right, chat): (Pixels, &ChatContext),
    cx: &App,
) -> Option<AnyElement> {
    let row = state
        .switch_row
        .get()
        .filter(|_| state.open == Some(Submenu::Accounts))?;
    let x = card_right - px(metrics::ACCOUNT_STATUS_MENU_OVERLAP);
    let top = row.top() - px(metrics::SPACE_XS);
    let app = session.read(cx).state();
    let active = app.discord_active.clone();
    let accounts = app.discord_accounts.iter().enumerate().map(|(at, account)| {
        let name = match account.name.is_empty() {
            true => account.id.clone(),
            false => account.name.clone(),
        };
        let face = Avatar::new(("switch-face", at), name.clone(), chat.clone())
            .size(metrics::ACCOUNT_SWITCH_AVATAR)
            .picture(account.avatar.as_deref());
        let current = active.as_ref() == Some(&account.id);
        let row = div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .child(face)
            .child(div().font_weight(FontWeight::NORMAL).child(name))
            .children(current.then(|| active_check(cx)));
        let id = account.id.clone();
        let pick = dispatch(session, move || Action::SwitchDiscordAccount(id.clone()));
        MenuItem::new(("switch-account", at), "")
            .leading(row)
            .on_click(move |_, _, cx| pick(cx))
    });
    let manage = dispatch(session, || Action::ManageDiscordAccounts(true));
    let menu = accounts
        .fold(Menu::new("account-switch-menu"), Menu::item)
        .separator()
        .item(
            MenuItem::new("account-manage", tr("account.manage_accounts"))
                .on_click(move |_, _, cx| manage(cx)),
        );
    let cell = state.menu.clone();
    let traced = div()
        .child(menu.w(px(metrics::ACCOUNT_SWITCH_MENU_WIDTH)))
        .child(
            canvas(move |bounds, _, _| cell.set(Some(bounds)), |_, _, _, _| {})
                .absolute()
                .size_full(),
        );
    Some(
        Popout::new("account-switch", point(x, top))
            .bare()
            .child(traced)
            .into_any_element(),
    )
}
