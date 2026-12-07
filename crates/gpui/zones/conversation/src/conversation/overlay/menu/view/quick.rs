use gpui::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_chat::Surface;
use selixyyap_theme::backdrop::CONTROL_WASH;
use selixyyap_gpui_kit::{Twemoji, color, metrics, theme, wash_color};
use selixyyap_gpui_session::Session;

use crate::conversation::overlay::menu::MessageMenu;

const SHOWN: usize = 4;

fn reaction(key: String, cx: &mut Context<'_, MessageMenu>) -> impl IntoElement + use<> {
    let theme = theme(cx);
    let (ground, hover) = (wash_color(CONTROL_WASH), color(theme.hover));
    let sent = key.clone();
    div()
        .id(SharedString::from(key.clone()))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(metrics::MENU_QUICK_BUTTON))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ground)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .child(Twemoji::new(key, metrics::MENU_QUICK_EMOJI))
        .on_click(cx.listener(move |menu, _, window, cx| menu.react(&sent, window, cx)))
}

pub(super) fn quick(
    session: &Entity<Session>,
    cx: &mut Context<'_, MessageMenu>,
) -> impl IntoElement + use<> {
    let keys: Vec<String> = Session::chat(session, Surface::Timeline, cx)
        .quick
        .iter()
        .take(SHOWN)
        .cloned()
        .collect();
    div()
        .flex()
        .justify_between()
        .px(px(metrics::MENU_QUICK_INSET))
        .py(px(metrics::SPACE_XS))
        .children(keys.into_iter().map(|key| reaction(key, cx)))
}
