use std::rc::Rc;

use gpui::{App, Context, Entity};
use selixyyap_chat::{ChatContext, ChatEvent, Surface};
use selixyyap_gpui_session::Session;

pub fn jumping(
    session: &Entity<Session>,
    surface: Surface,
    jump: fn(&mut Session, String, &mut Context<'_, Session>),
    cx: &App,
) -> ChatContext {
    let mut context = Session::chat(session, surface, cx);
    let forward = context.handler.clone();
    let target = session.clone();
    context.handler = Rc::new(move |event, window, cx| match event {
        ChatEvent::Jump(item) | ChatEvent::ReplyJump { item, .. } => {
            target.update(cx, |session, cx| jump(session, item.clone(), cx));
        }
        ChatEvent::Menu { .. } if surface == Surface::Pins => {}
        other => forward(other, window, cx),
    });
    context
}
