// Carte compacte du panneau Activité avec avatar, jeu ou média, horodatage et vignette.

use gpui::{
    App, Div, FontWeight, InteractiveElement, ObjectFit, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, StyledImage, div, img, prelude::FluentBuilder, px,
};
use selixyyap_chat::{
    ChatEvent,
    people::{Avatar, Name},
};
use selixyyap_core::chat::FeedKind;
use selixyyap_gpui_kit::{Glyph, Icon, border_subtle, color, metrics, speaker_color, theme};

use super::ActivityCard;
use crate::people::members::rows::RowLook;

fn kind_icon(kind: FeedKind) -> Icon {
    match kind {
        FeedKind::Game | FeedKind::Launched => Icon::Gamepad,
        FeedKind::Listened => Icon::Music,
        FeedKind::Watched => Icon::Tv,
        FeedKind::TopGame | FeedKind::TopArtist => Icon::Trophy,
    }
}

fn card_thumb(url: Option<&str>, look: &RowLook, cx: &App) -> Option<Div> {
    let url = url?;
    let picture = look.chat.pictures.get(url);
    Some(
        div()
            .flex_none()
            .size(px(metrics::ACTIVITY_CARD_PICTURE))
            .rounded(px(metrics::RADIUS_XS))
            .overflow_hidden()
            .bg(color(theme(cx).sunken))
            .when_some(picture, |thumb, picture| {
                thumb.child(img(picture).size_full().object_fit(ObjectFit::Cover))
            }),
    )
}

fn badge_line(card: &ActivityCard, cx: &App) -> Div {
    let ink = if card.live {
        speaker_color(cx)
    } else {
        color(theme(cx).secondary)
    };
    let icon = Glyph::new(kind_icon(card.kind))
        .size(metrics::ACTIVITY_HEADER_ICON)
        .color(ink);
    div()
        .flex()
        .items_center()
        .h(px(metrics::TINY_LINE_HEIGHT))
        .gap(px(metrics::SPACE_XXS))
        .child(icon)
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .line_height(px(metrics::TINY_LINE_HEIGHT))
                .text_color(ink)
                .child(card.subtitle.clone()),
        )
}

pub fn activity_card(card: &ActivityCard, index: usize, look: &RowLook, cx: &App) -> Div {
    let colors = theme(cx);
    let user = card.user.clone();
    let chat = look.chat.clone();
    let avatar_id = SharedString::from(format!("activity-avatar-{index}-{}", card.user));
    let avatar = Avatar::new(avatar_id, card.name.clone(), look.chat.clone())
        .size(metrics::ACTIVITY_CARD_AVATAR)
        .picture(card.avatar.as_deref());
    let name_id = SharedString::from(format!("activity-name-{index}-{}", card.user));
    let name = Name::new(name_id, card.name.clone(), look.chat.clone())
        .size(metrics::SMALL_TEXT_SIZE)
        .color(card.color)
        .base(colors.text.rgb_part());
    let head = div()
        .flex()
        .items_center()
        .gap(px(metrics::ACTIVITY_CARD_AVATAR_GAP))
        .child(avatar)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .child(name),
        );
    let info = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .h_full()
        .justify_between()
        .child(head)
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color(colors.text))
                .child(card.title.clone()),
        )
        .child(badge_line(card, cx));
    let card_view = div()
        .id(("activity-card", index))
        .flex()
        .items_center()
        .w_full()
        .h(px(metrics::ACTIVITY_CARD_HEIGHT))
        .p(px(metrics::ACTIVITY_CARD_PADDING))
        .gap(px(metrics::ACTIVITY_CARD_GAP))
        .rounded(px(metrics::RADIUS_MD))
        .border_1()
        .border_color(color(border_subtle(cx)))
        .cursor_pointer()
        .hover(|style| style.bg(color(colors.row_hover)))
        .on_click(move |_, window, cx| {
            chat.emit(&ChatEvent::Person(user.clone()), window, cx);
        })
        .child(info)
        .children(card_thumb(card.picture.as_deref(), look, cx));
    div()
        .w_full()
        .pt(px(metrics::ACTIVITY_CARD_GAP))
        .px(px(metrics::SPACE_XS))
        .child(card_view)
}
