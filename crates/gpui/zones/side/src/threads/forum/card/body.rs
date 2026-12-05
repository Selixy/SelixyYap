use gpui::{
    App, Div, Entity, FontWeight, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_chat::Pictures;
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Badge, RichText, color, metrics, rgb_color, theme};
use selixyyap_gpui_session::Session;
use selixyyap_look::one_line;
use selixyyap_side::Card;

use super::{
    foot::foot,
    parts::{tags, thumbnail},
};
use crate::threads::common::{Opens, opening, prefetching, thread_card, thread_slot};

fn title(card: &Card, cx: &App) -> Div {
    let theme = theme(cx);
    let ink = if card.unread || card.new {
        theme.text
    } else {
        theme.secondary
    };
    let new = card.new.then(|| Badge::new(tr("common.new")));
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::BOLD)
                .text_color(color(ink))
                .child(RichText::new(card.name.clone())),
        )
        .children(new)
}

fn said(card: &Card, cx: &App) -> Div {
    let theme = theme(cx);
    let author = card.person.as_ref().map(|(name, ink)| {
        let ink = ink.map_or(color(theme.secondary), rgb_color);
        let name = if card.text.is_empty() {
            name.clone()
        } else {
            format!("{name}: ")
        };
        div()
            .flex_none()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ink)
            .child(name)
    });
    let text = one_line(&card.text);
    div()
        .flex()
        .min_w_0()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(color(theme.muted))
        .children(author)
        .child(div().min_w_0().truncate().child(text))
}

pub fn post_card(card: &Card, session: &Entity<Session>, pictures: &Pictures, cx: &App) -> Div {
    let words = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(metrics::SPACE_XXS))
        .children(tags(card, pictures, cx))
        .child(title(card, cx))
        .child(said(card, cx))
        .child(foot(card, pictures, cx));
    let id = SharedString::from(card.room.clone());
    let face = thread_card(id, cx)
        .on_click(opening(session, card.room.clone(), Opens::Beside, None))
        .on_hover(prefetching(session, card.room.clone()))
        .child(words)
        .children(
            card.picture
                .as_ref()
                .map(|(url, spoiler)| thumbnail(url, *spoiler, pictures, cx)),
        );
    let heading = card.heading.map(SharedString::from);
    thread_slot(heading, face.into_any_element(), cx)
}
