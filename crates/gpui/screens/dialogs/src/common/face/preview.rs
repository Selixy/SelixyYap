use gpui::{App, Div, Entity, ParentElement, Styled, div, px};
use selixyyap_chat::{Message, Surface};
use selixyyap_gpui_kit::{color, metrics, theme};
use selixyyap_gpui_session::Session;

const MOST: f32 = 160.0;

pub(crate) fn preview(session: &Entity<Session>, item: &str, cx: &App) -> Option<Div> {
    let state = session.read(cx).state();
    let aside = state.aside.iter().flat_map(|aside| aside.messages.iter());
    let message = state
        .messages
        .iter()
        .chain(aside)
        .find(|message| message.item == item)?
        .clone();
    let chat = Session::chat(session, Surface::Preview, cx);
    let shown = div()
        .w_full()
        .max_h(px(MOST))
        .overflow_hidden()
        .py(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_XS))
        .border_1()
        .border_color(color(theme(cx).line))
        .child(Message::new(message, chat));
    Some(shown)
}
