use gpui::{Context, Corner, Entity, Window, point, px};
use selixyyap_chat::ChatEvent;
use selixyyap_gpui_session::Session;

use super::Conversation;
use crate::{
    composer::{Composer, Pick},
    conversation::overlay::{AddReaction, Insert, MessageMenu, Picker, PickerTab, Request, Target},
};

const PICKER_LIFT: f32 = 10.0;
const PICKER_SHIFT: f32 = 23.0;

pub(super) fn wire(
    composer: &Entity<Composer>,
    menu: &Entity<MessageMenu>,
    picker: &Entity<Picker>,
    window: &Window,
    cx: &mut Context<'_, Conversation>,
) {
    let opened = picker.clone();
    cx.subscribe_in(composer, window, move |_, _, pick: &Pick, window, cx| {
        let lift = px(PICKER_LIFT);
        let shift = px(PICKER_SHIFT);
        let request = Request {
            target: Target::Composer,
            tab: pick.tab,
            position: point(pick.corner.x - shift, pick.corner.y - lift),
            anchor: Corner::BottomRight,
        };
        opened.update(cx, |picker, cx| {
            picker.toggle(request, pick.click, window, cx);
        });
    })
    .detach();
    let opened = picker.clone();
    cx.subscribe_in(
        menu,
        window,
        move |_, _, event: &AddReaction, window, cx| {
            let request = Request {
                target: Target::React(event.item.clone()),
                tab: PickerTab::Emoji,
                position: event.position,
                anchor: Corner::TopLeft,
            };
            opened.update(cx, |picker, cx| picker.show(request, window, cx));
        },
    )
    .detach();
    let written = composer.clone();
    cx.subscribe_in(picker, window, move |_, _, insert: &Insert, window, cx| {
        written.update(cx, |composer, cx| composer.insert(&insert.0, window, cx));
    })
    .detach();
}

pub(super) fn react_from_messages(
    session: &Entity<Session>,
    picker: &Entity<Picker>,
    window: &Window,
    cx: &mut Context<'_, Conversation>,
) {
    let opened = picker.clone();
    cx.subscribe_in(
        session,
        window,
        move |_, _, event: &ChatEvent, window, cx| {
            let ChatEvent::AddReaction {
                item,
                position,
                anchor,
            } = event
            else {
                return;
            };
            let request = Request {
                target: Target::React(item.clone()),
                tab: PickerTab::Emoji,
                position: *position,
                anchor: *anchor,
            };
            opened.update(cx, |picker, cx| picker.show(request, window, cx));
        },
    )
    .detach();
}
