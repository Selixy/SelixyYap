use std::sync::Arc;

use gpui::{App, Corners, Div, FontWeight, ParentElement, SharedString, Styled, div, px};
use selixyyap_chat::{ChatContext, Message, Surface};
use selixyyap_core::chat::ChatMessage;
use selixyyap_gpui_kit::{
    Glyph, Icon, Level, border_subtle, color, metrics, plain_theme, rounded_ground, theme,
};

pub struct Entry {
    pub message: Arc<ChatMessage>,
    pub heading: Option<Heading>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Heading {
    pub room: SharedString,
    pub category: Option<SharedString>,
}

fn category_name(name: SharedString, cx: &App) -> Div {
    let ink = color(theme(cx).text);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .max_w_1_2()
        .min_w_0()
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ink)
        .child(Glyph::new(Icon::Folder).size(metrics::SEARCH_CATEGORY_ICON).color(ink))
        .child(div().min_w_0().truncate().child(name))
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
        .children(name.category.clone().map(|category| category_name(category, cx)))
}

pub fn entry_card(entry: &Entry, chat: ChatContext, cx: &App) -> Div {
    let theme = theme(cx);
    let card = if chat.surface == Surface::Search {
        div()
            .py(px(metrics::SEARCH_RESULT_PADDING))
            .bg(color(plain_theme(cx).chat))
            .border_color(color(border_subtle(cx)))
    } else {
        let inner = px(metrics::RADIUS_SM - metrics::BORDER);
        rounded_ground(cx, Level::Chat, theme.chat, Corners::all(inner))
            .py(px(metrics::SPACE_XS))
            .border_color(color(theme.line))
    };
    let card = card
        .w_full()
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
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
