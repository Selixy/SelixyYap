use std::sync::Arc;

use gpui::{App, Corners, Div, FontWeight, ParentElement, SharedString, Styled, div, px};
use selixyyap_chat::{ChatContext, Message};
use selixyyap_core::chat::ChatMessage;
use selixyyap_gpui_kit::{Glyph, Icon, Level, color, metrics, rounded_ground, theme};

pub struct Entry {
    pub message: Arc<ChatMessage>,
    pub heading: Option<Heading>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Heading {
    pub room: SharedString,
    pub server: Option<SharedString>,
}

fn server_name(name: SharedString, cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .flex_none()
        .max_w_1_2()
        .min_w_0()
        .truncate()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color(theme.secondary))
        .child(name)
}

fn heading(name: &Heading, cx: &App) -> Div {
    let theme = theme(cx);
    let hash = Glyph::new(Icon::Hash)
        .size(metrics::ICON_MEDIUM)
        .color(color(theme.text));
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .pb(px(metrics::SPACE_XS))
        .line_height(px(metrics::TITLE_TEXT_SIZE))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color(theme.text))
        .child(hash)
        .child(div().min_w_0().truncate().child(name.room.clone()))
        .child(div().flex_1())
        .children(name.server.clone().map(|server| server_name(server, cx)))
}

pub fn entry_card(entry: &Entry, chat: ChatContext, cx: &App) -> Div {
    let theme = theme(cx);
    let inner = px(metrics::RADIUS_SM - metrics::BORDER);
    let card = rounded_ground(cx, Level::Chat, theme.chat, Corners::all(inner))
        .w_full()
        .py(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(color(theme.line))
        .overflow_hidden()
        .child(Message::new(entry.message.clone(), chat));
    div()
        .flex()
        .flex_col()
        .w_full()
        .pb(px(metrics::SPACE_XS))
        .children(entry.heading.as_ref().map(|name| heading(name, cx)))
        .child(card)
}
