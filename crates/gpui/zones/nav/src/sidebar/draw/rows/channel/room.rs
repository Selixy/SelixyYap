use gpui::{
    AnyElement, App, Div, IntoElement, ParentElement, SharedString, Styled, div,
    prelude::FluentBuilder, px,
};
use selixyyap_core::application::Action;
use selixyyap_gpui_kit::{Badge, Glyph, ListItem, RichText, color, metrics, theme};

use selixyyap_look::count_badge;

use super::tools::channel_tools;
use crate::{
    common::{ROW_GAP, dispatch},
    sidebar::{draw::rows::Hands, model::Channel},
};

const THREAD_INDENT: f32 = 36.0;
const SPINE_LEFT: f32 = 24.0;
const SPINE_REACH: f32 = 10.0;
const SPINE_WIDTH: f32 = 2.0;

fn spine(continues: bool, cx: &App) -> Div {
    let ink = color(theme(cx).reply_spine);
    let bend = div()
        .absolute()
        .left(px(SPINE_LEFT))
        .top(px(-ROW_GAP))
        .w(px(SPINE_REACH))
        .h(px(metrics::LIST_ITEM_HEIGHT / 2.0 + ROW_GAP + 1.0))
        .border_l_2()
        .border_b_2()
        .rounded_bl(px(metrics::RADIUS_SM))
        .border_color(ink);
    let through = continues.then(|| {
        div()
            .absolute()
            .left(px(SPINE_LEFT))
            .top_0()
            .bottom(px(-ROW_GAP))
            .w(px(SPINE_WIDTH))
            .bg(ink)
    });
    div().absolute().inset_0().child(bend).children(through)
}

pub(crate) fn channel_row(channel: &Channel, hands: &Hands, cx: &App) -> AnyElement {
    let glyph = (!channel.thread).then(|| {
        Glyph::new(channel.icon)
            .size(metrics::ICON_MEDIUM)
            .color(color(theme(cx).muted))
    });
    let (session, view) = (hands.session.clone(), hands.view.clone());
    let (room, menu, near) = (channel.id.clone(), channel.id.clone(), channel.id.clone());
    let watcher = hands.session.clone();
    let item = ListItem::new(SharedString::from(format!("channel-{}", channel.id)))
        .label(RichText::new(channel.name.clone()))
        .trailing(Badge::new(count_badge(channel.mentions)))
        .selected(channel.selected)
        .when_some(channel_tools(&channel.id, hands, cx), |item, tools| {
            item.hover_trailing(tools)
        })
        .unread(channel.unread && !channel.muted)
        .muted(channel.muted)
        .on_dwell(move |cx| dispatch(&watcher, Action::PrefetchHistory(near.clone()), cx))
        .on_click(move |_, _, cx| dispatch(&session, Action::SelectRoom(room.clone()), cx))
        .on_context_menu(move |event, _, cx| {
            view.update(cx, |sidebar, cx| {
                sidebar.open_menu(&menu, event.position, cx);
            });
        });
    match glyph {
        Some(glyph) => item.leading(glyph).into_any_element(),
        None => div()
            .relative()
            .flex()
            .flex_col()
            .child(spine(channel.continues, cx))
            .child(item.ml(px(THREAD_INDENT)))
            .into_any_element(),
    }
}
