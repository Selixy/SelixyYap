use gpui::{
    AnyElement, App, InteractiveElement, IntoElement, ParentElement, SharedString, Styled, px,
};
use selixyyap_chat_core::{ChatEvent, Surface};
use selixyyap_core::{chat::Delivery, i18n::tr};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, metrics};

use super::{frame::starts, message::Message, quick::quick};
use crate::common::*;

const RIGHT: f32 = 14.0;

fn menu_button(id: &'static str, icon: Icon, tip: &'static str, view: &Message) -> IconButton {
    let (ctx, item) = (view.ctx.clone(), view.message.item.clone());
    IconButton::new(id, icon)
        .size(ButtonSize::Sm)
        .w(px(metrics::ACTION_BAR_BUTTON))
        .h(px(metrics::ACTION_BAR_BUTTON))
        .rounded(px(metrics::ACTION_BAR_RADIUS))
        .tooltip(tr(tip))
        .on_click(move |event, window, cx| {
            open_menu(&ctx, &item, event.position(), window, cx);
        })
}

fn reaction_button(tip: &'static str, view: &Message) -> IconButton {
    let (ctx, item) = (view.ctx.clone(), view.message.item.clone());
    IconButton::new("react", Icon::SmilePlus)
        .size(ButtonSize::Sm)
        .w(px(metrics::ACTION_BAR_BUTTON))
        .h(px(metrics::ACTION_BAR_BUTTON))
        .rounded(px(metrics::ACTION_BAR_RADIUS))
        .w(px(metrics::ACTION_BAR_BUTTON))
        .h(px(metrics::ACTION_BAR_BUTTON))
        .rounded(px(metrics::ACTION_BAR_RADIUS))
        .tooltip(tr(tip))
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            let event = ChatEvent::AddReaction {
                item: item.clone(),
                position: event.position(),
            };
            ctx.emit(&event, window, cx);
        })
}

fn sender(id: &'static str, icon: Icon, view: &Message, event: ChatEvent) -> IconButton {
    let ctx = view.ctx.clone();
    IconButton::new(id, icon)
        .size(ButtonSize::Sm)
        .w(px(metrics::ACTION_BAR_BUTTON))
        .h(px(metrics::ACTION_BAR_BUTTON))
        .rounded(px(metrics::ACTION_BAR_RADIUS))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            ctx.emit(&event, window, cx);
        })
}

fn buttons(view: &Message, cx: &App) -> Vec<AnyElement> {
    let message = &view.message;
    match view.ctx.surface {
        Surface::Preview => Vec::new(),
        Surface::Search | Surface::Pins | Surface::Inbox => {
            let event = ChatEvent::Jump(message.item.clone());
            vec![sender("jump", Icon::ArrowRight, view, event).into_any_element()]
        }
        Surface::Timeline | Surface::Thread => {
            let mut buttons = Vec::new();
            if message.can_react {
                buttons.extend(quick(view, cx));
                let tip = "common.add_reaction";
                buttons.push(reaction_button(tip, view).into_any_element());
            }
            if message.can_reply {
                let event = ChatEvent::Reply(message.item.clone());
                let reply = sender("answer", Icon::Reply, view, event);
                buttons.push(reply.tooltip(tr("common.reply")).into_any_element());
            }
            let tip = "common.more";
            buttons.push(menu_button("more", Icon::Ellipsis, tip, view).into_any_element());
            buttons
        }
    }
}

pub(super) fn actions(view: &Message, group: SharedString, cx: &App) -> Option<AnyElement> {
    if view.message.deleted || view.message.delivery != Delivery::Sent {
        return None;
    }
    let buttons = buttons(view, cx);
    if buttons.is_empty() {
        return None;
    }
    let lift = if starts(view) {
        metrics::ACTION_BAR_LIFT_GROUP_START
    } else {
        metrics::ACTION_BAR_LIFT
    };
    let bar = panel(cx)
        .absolute()
        .top(px(-lift))
        .right(px(RIGHT))
        .flex()
        .p(px(ROW_PADDING))
        .invisible()
        .group_hover(group, |style| style.visible())
        .hover(|style| style.visible())
        .children(buttons);
    Some(bar.into_any_element())
}
