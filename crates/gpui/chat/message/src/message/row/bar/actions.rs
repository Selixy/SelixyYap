use gpui::{
    AnyElement, App, Corner, Entity, InteractiveElement, IntoElement, ParentElement, Styled, div,
    px,
};
use selixyyap_chat_core::{ChatEvent, Surface};
use selixyyap_core::{chat::Delivery, i18n::tr};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, metrics};

use super::{
    pointer::{Part, Pointer, watch},
    quick::quick,
};
use crate::common::*;
use crate::message::row::{frame::starts, message::Message};

const RIGHT: f32 = 14.0;

fn menu_button(tip: &'static str, view: &Message) -> impl IntoElement {
    let (ctx, item) = (view.ctx.clone(), view.message.item.clone());
    let (measured, probe) = measure();
    let button = IconButton::new("more", Icon::Ellipsis)
        .size(ButtonSize::Sm)
        .w(px(metrics::ACTION_BAR_BUTTON))
        .h(px(metrics::ACTION_BAR_BUTTON))
        .rounded(px(metrics::ACTION_BAR_RADIUS))
        .tooltip(tr(tip))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            let anchor = Corner::TopRight;
            let event = ChatEvent::Menu {
                item: item.clone(),
                position: picker_corner(measured.get(), anchor),
                anchor,
            };
            ctx.emit(&event, window, cx);
        });
    div().relative().child(button).child(probe)
}

fn reaction_button(tip: &'static str, view: &Message) -> impl IntoElement {
    let (ctx, item) = (view.ctx.clone(), view.message.item.clone());
    let (measured, probe) = measure();
    let button = IconButton::new("react", Icon::SmilePlus)
        .size(ButtonSize::Sm)
        .w(px(metrics::ACTION_BAR_BUTTON))
        .h(px(metrics::ACTION_BAR_BUTTON))
        .rounded(px(metrics::ACTION_BAR_RADIUS))
        .tooltip(tr(tip))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            let anchor = Corner::TopRight;
            let event = ChatEvent::AddReaction {
                item: item.clone(),
                position: picker_corner(measured.get(), anchor),
                anchor,
            };
            ctx.emit(&event, window, cx);
        });
    div().relative().child(button).child(probe)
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
            if message.own && message.can_edit {
                let event = ChatEvent::Edit(message.item.clone());
                let edit = sender("edit", Icon::Pencil, view, event);
                buttons.push(edit.tooltip(tr("common.edit")).into_any_element());
            } else if message.can_reply {
                let event = ChatEvent::Reply(message.item.clone());
                let reply = sender("answer", Icon::Reply, view, event);
                buttons.push(reply.tooltip(tr("common.reply")).into_any_element());
            }
            if message.can_forward {
                let event = ChatEvent::Forward(message.item.clone());
                let forward = sender("forward", Icon::Forward, view, event);
                buttons.push(forward.tooltip(tr("common.forward")).into_any_element());
            }
            let tip = "common.more";
            buttons.push(menu_button(tip, view).into_any_element());
            buttons
        }
    }
}

pub(in crate::message::row) fn actions(
    view: &Message,
    pointer: Option<Entity<Pointer>>,
    cx: &App,
) -> Option<AnyElement> {
    let pointer = pointer?;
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
        .block_mouse_except_scroll()
        .child(watch(pointer, Part::Bar))
        .children(buttons);
    Some(bar.into_any_element())
}
