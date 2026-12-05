use gpui::{
    Div, InteractiveElement, MouseButton, SharedString, Stateful, StatefulInteractiveElement,
    Styled,
};
use selixyyap_chat_core::{ChatContext, ChatEvent};

pub(crate) fn opens_person(
    element: Stateful<Div>,
    ctx: ChatContext,
    user: SharedString,
) -> Stateful<Div> {
    let menu = (ctx.clone(), user.clone());
    element
        .cursor_pointer()
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            ctx.emit(&ChatEvent::Person(user.to_string()), window, cx);
        })
        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
            cx.stop_propagation();
            let (ctx, user) = &menu;
            let event = ChatEvent::PersonMenu {
                user: user.to_string(),
                position: event.position,
            };
            ctx.emit(&event, window, cx);
        })
}
