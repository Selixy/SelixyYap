use gpui::{AnyElement, ClickEvent, Context, IntoElement, ParentElement, Pixels, Point};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Icon, IconButton, Menu, MenuItem, Popout, metrics};

use super::Accounts;
use crate::common::{Dialog, Host, change, clicked};

const MENU_ID: &str = "account-menu";

pub(super) struct Opened {
    id: String,
    at: Point<Pixels>,
}

pub(super) fn more(at: usize, id: &str, cx: &Context<'_, Host<Accounts>>) -> IconButton {
    let id = id.to_owned();
    IconButton::new(("account-more", at), Icon::Ellipsis)
        .plain()
        .glyph_size(metrics::ICON_MEDIUM)
        .on_click(cx.listener(move |host, event: &ClickEvent, _, cx| {
            let opened = Opened {
                id: id.clone(),
                at: event.position(),
            };
            change(
                host,
                |accounts: &mut Accounts| {
                    accounts.menu = Some(opened);
                    None
                },
                cx,
            );
        }))
}

pub(super) fn account_menu(opened: &Opened, cx: &Context<'_, Host<Accounts>>) -> AnyElement {
    let forget = opened.id.clone();
    let host = cx.entity();
    let close = move |_: &mut gpui::Window, cx: &mut gpui::App| {
        host.update(cx, |host, cx| {
            change(
                host,
                |accounts: &mut Accounts| {
                    accounts.menu = None;
                    None
                },
                cx,
            );
        });
    };
    let log_out = MenuItem::new("account-menu-log-out", tr("account.log_out"))
        .danger()
        .on_click(clicked(
            move |accounts: &mut Accounts| {
                accounts.menu = None;
                Some(Action::ForgetDiscordAccount(forget.clone()))
            },
            cx,
        ));
    Popout::new("account-menu-popout", opened.at)
        .bare()
        .priority(<Accounts as Dialog>::LAYER + 1)
        .child(Menu::new(MENU_ID).on_dismiss(close).item(log_out))
        .into_any_element()
}
