mod board;
mod lists;
mod panes;
mod stuff;

use gpui::{AnyElement, App, Div, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat::ChatContext;
use selixyyap_core::{application::ProfileView, i18n::tr};
use selixyyap_gpui_kit::{Scroller, Tab, color, metrics, theme};

pub use board::widget_title;
pub use lists::Known;
pub use panes::Pane;

use super::face::Press;

pub fn tabs(
    view: &ProfileView,
    known: Known<'_>,
    (shown, own): (Option<Pane>, bool),
    (pick, unfolded, unfold): (
        impl Fn(Pane) -> Press,
        &[usize],
        impl Fn(usize) -> Press,
    ),
    cx: &App,
) -> Div {
    let profile = &view.profile;
    let chat = known.0;
    let boarded = profile.widgets.iter().any(|widget| !widget.games.is_empty());
    let offered = panes::offered(own, boarded, &profile.wishlist);
    let shown = shown
        .filter(|pane| offered.contains(pane))
        .unwrap_or(offered[0]);
    let labels = offered.into_iter().map(|pane| {
        let label = match pane {
            Pane::Board => tr("common.board").to_owned(),
            Pane::Activity => tr("common.activity").to_owned(),
            Pane::Wishlist => tr("common.wishlist").to_owned(),
            Pane::Friends => tr("profile.face.mutual_friends")
                .replace("{}", &profile.friends.len().to_string()),
            Pane::Servers => tr("profile.face.mutual_servers")
                .replace("{}", &profile.servers.len().to_string()),
        };
        (pane, label)
    });
    let bar = div()
        .flex()
        .flex_none()
        .gap(px(metrics::RULED_TAB_GAP))
        .overflow_hidden()
        .border_b_1()
        .border_color(color(theme(cx).border_normal))
        .children(labels.map(|(pane, label)| {
            let press = pick(pane);
            Tab::new(("person-tab", pane as usize), label)
                .ruled()
                .selected(pane == shown)
                .on_click(move |event, window, cx| press(event, window, cx))
        }));
    let content: AnyElement = match shown {
        Pane::Board => Scroller::new("person-board")
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(metrics::SPACE_SM))
                    .children(board::board(&profile.widgets, chat, (unfolded, unfold), cx)),
            )
            .into_any_element(),
        Pane::Activity => stuff::activity(view, chat, cx).into_any_element(),
        Pane::Wishlist => stuff::wishlist(view, chat, cx).into_any_element(),
        Pane::Friends => Scroller::new("person-friends")
            .child(lists::friends(profile, known, cx))
            .into_any_element(),
        Pane::Servers => Scroller::new("person-servers")
            .child(lists::servers(profile, chat, cx))
            .into_any_element(),
    };
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .gap(px(metrics::SPACE_XS))
        .child(bar)
        .child(content)
}
