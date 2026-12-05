use gpui::{
    App, Div, Entity, FocusHandle, InteractiveElement, KeyDownEvent, KeyUpEvent,
    ModifiersChangedEvent, Stateful, WeakEntity,
};
use selixyyap_gpui_session::Session;

use super::{
    keys::{modifier, recorded},
    state::{Heard, current, heard, swap_held},
};
use crate::root::Settings;

fn key_heard(
    key: &str,
    pressed: bool,
    session: &Entity<Session>,
    screen: &WeakEntity<Settings>,
    cx: &mut App,
) {
    if !current(cx).is_some_and(|(_, shown)| shown.is_some()) {
        return;
    }
    cx.stop_propagation();
    if let Some(found) = recorded(key) {
        let escape = key == "escape";
        let heard_key = Heard {
            key: found,
            pressed,
            escape,
        };
        heard(heard_key, session, screen, cx);
    }
}

pub(crate) fn listen(
    frame: Stateful<Div>,
    focus: &FocusHandle,
    session: &Entity<Session>,
    screen: &WeakEntity<Settings>,
) -> Stateful<Div> {
    let (down, down_screen) = (session.clone(), screen.clone());
    let (up, up_screen) = (session.clone(), screen.clone());
    let (changed, changed_screen) = (session.clone(), screen.clone());
    frame
        .track_focus(focus)
        .on_key_down(move |event: &KeyDownEvent, _, cx| {
            if !event.is_held {
                key_heard(&event.keystroke.key, true, &down, &down_screen, cx);
            }
        })
        .on_key_up(move |event: &KeyUpEvent, _, cx| {
            key_heard(&event.keystroke.key, false, &up, &up_screen, cx);
        })
        .on_modifiers_changed(move |event: &ModifiersChangedEvent, _, cx| {
            let before = swap_held(event.modifiers, cx);
            let now = event.modifiers;
            let changes = [
                (before.control, now.control, "Control"),
                (before.shift, now.shift, "Shift"),
                (before.alt, now.alt, "Alt"),
                (before.platform, now.platform, "Super"),
            ];
            for (was, is, name) in changes {
                let Some(key) = modifier(name).filter(|_| was != is) else {
                    continue;
                };
                let held = Heard {
                    key,
                    pressed: is,
                    escape: false,
                };
                heard(held, &changed, &changed_screen, cx);
            }
        })
}
