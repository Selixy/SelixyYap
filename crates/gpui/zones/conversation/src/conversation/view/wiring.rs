use gpui::{Context, Corner, Entity, Window, point, px};
use selixyyap_chat::ChatEvent;
use selixyyap_gpui_session::Session;

use super::Conversation;
use crate::{
    composer::{Composer, Pick},
    conversation::overlay::{AddReaction, Insert, MessageMenu, Picker, PickerTab, Request, Target},
};

const PICKER_LIFT: f32 = 9.0;
const PICKER_SHIFT: f32 = 24.0;

fn picks(
    composer: &Entity<Composer>,
    picker: &Entity<Picker>,
    window: &Window,
    cx: &mut Context<'_, Conversation>,
) {
    let opened = picker.clone();
    cx.subscribe_in(composer, window, move |_, _, pick: &Pick, window, cx| {
        let lift = px(PICKER_LIFT);
        let shift = px(PICKER_SHIFT);
        let request = Request {
            target: if pick.inline {
                Target::Editor
            } else {
                Target::Composer
            },
            tab: pick.tab,
            position: point(pick.corner.x - shift, pick.corner.y - lift),
            anchor: Corner::BottomRight,
        };
        opened.update(cx, |picker, cx| {
            picker.toggle(request, pick.click, window, cx);
        });
    })
    .detach();
}

pub(super) fn wire(
    (composer, editor): (&Entity<Composer>, &Entity<Composer>),
    menu: &Entity<MessageMenu>,
    picker: &Entity<Picker>,
    window: &Window,
    cx: &mut Context<'_, Conversation>,
) {
    picks(composer, picker, window, cx);
    picks(editor, picker, window, cx);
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
    let (written, edited) = (composer.clone(), editor.clone());
    cx.subscribe_in(picker, window, move |_, _, insert: &Insert, window, cx| {
        let into = if insert.editor { &edited } else { &written };
        into.update(cx, |composer, cx| composer.insert(&insert.text, window, cx));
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
