use gpui::{AnyElement, ClickEvent, Context, IntoElement, ParentElement, Pixels, Point};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Icon, IconButton, Menu, MenuItem, Popout, metrics};

use crate::screen::SignIn;

pub(crate) struct Opened {
    id: String,
    at: Point<Pixels>,
}

pub(super) fn more(at: usize, id: &str, cx: &Context<'_, SignIn>) -> IconButton {
    let id = id.to_owned();
    IconButton::new(("choose-account-more", at), Icon::Ellipsis)
        .plain()
        .glyph_size(metrics::ICON_MEDIUM)
        .on_click(cx.listener(move |signin, event: &ClickEvent, _, cx| {
            signin.menu = Some(Opened {
                id: id.clone(),
                at: event.position(),
            });
            cx.notify();
        }))
}

pub(super) fn account_menu(opened: &Opened, cx: &Context<'_, SignIn>) -> AnyElement {
    let forget = opened.id.clone();
    let this = cx.entity();
    let close = move |_: &mut gpui::Window, cx: &mut gpui::App| {
        this.update(cx, |signin, cx| {
            signin.menu = None;
            cx.notify();
        });
    };
    let log_out = MenuItem::new("choose-account-log-out", tr("account.log_out"))
        .danger()
        .on_click(cx.listener(move |signin, _, _, cx| {
            signin.menu = None;
            signin.send(Action::ForgetDiscordAccount(forget.clone()), cx);
        }));
    Popout::new("choose-account-popout", opened.at)
        .bare()
        .child(
            Menu::new("manage-multi-account")
                .on_dismiss(close)
                .item(log_out),
        )
        .into_any_element()
}
