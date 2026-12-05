mod lists;
mod stuff;

use gpui::{AnyElement, App, Div, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat::ChatContext;
use selixyyap_core::{application::ProfileView, i18n::tr};
use selixyyap_gpui_kit::{Tab, metrics};

use super::face::Press;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pane {
    #[default]
    Activity,
    Wishlist,
    Friends,
    Servers,
}

pub fn tabs(
    view: &ProfileView,
    chat: &ChatContext,
    shown: Pane,
    pick: impl Fn(Pane) -> Press,
    cx: &App,
) -> Div {
    let profile = &view.profile;
    let labels = [
        (Pane::Activity, tr("common.activity").to_owned()),
        (Pane::Wishlist, tr("common.wishlist").to_owned()),
        (
            Pane::Friends,
            tr("profile.face.mutual_friends").replace("{}", &profile.friends.len().to_string()),
        ),
        (
            Pane::Servers,
            tr("profile.face.mutual_servers").replace("{}", &profile.servers.len().to_string()),
        ),
    ];
    let bar = div()
        .flex()
        .gap(px(metrics::SPACE_XS))
        .children(labels.into_iter().map(|(pane, label)| {
            let press = pick(pane);
            Tab::new(("person-tab", pane as usize), label)
                .selected(pane == shown)
                .on_click(move |event, window, cx| press(event, window, cx))
        }));
    let content: AnyElement = match shown {
        Pane::Activity => stuff::activity(view, chat, cx).into_any_element(),
        Pane::Wishlist => stuff::wishlist(view, chat, cx).into_any_element(),
        Pane::Friends => lists::friends(profile, chat, cx).into_any_element(),
        Pane::Servers => lists::servers(profile, chat, cx).into_any_element(),
    };
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(metrics::SPACE_MD))
        .child(bar)
        .child(content)
}
