use gpui::{
    App, Div, ImageSource, InteractiveElement, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, StyledImage, div, img, px,
};
use selixyyap_chat::ChatContext;
use selixyyap_core::{chat::ProfileGame, i18n::tr};
use selixyyap_gpui_kit::{color, metrics, theme};

use super::tag::tags;
use crate::overlay::card::face::Press;

const FOLDED: usize = 8;

fn cover(game: &ProfileGame, chat: &ChatContext, cx: &App) -> Div {
    let url = game.cover.as_deref().or(game.icon.as_deref());
    let art = url.and_then(|url| chat.pictures.get(url)).map(|picture| {
        img(ImageSource::Render(picture))
            .size_full()
            .rounded(px(metrics::RADIUS_SM))
            .object_fit(ObjectFit::Fill)
    });
    div()
        .flex_none()
        .w(px(metrics::BOARD_COVER_WIDTH))
        .h(px(metrics::BOARD_COVER_HEIGHT))
        .rounded(px(metrics::RADIUS_SM))
        .overflow_hidden()
        .bg(color(theme(cx).raised))
        .children(art)
}

pub(super) fn featured(game: &ProfileGame, chat: &ChatContext, cx: &App) -> Div {
    let name = div()
        .truncate()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(game.name.clone());
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_MD))
        .child(cover(game, chat, cx))
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap(px(metrics::SPACE_XS))
                .child(name)
                .child(tags(&game.tags, cx)),
        )
}

pub(super) fn grid(
    games: &[ProfileGame],
    (index, open, unfold): (usize, bool, Press),
    chat: &ChatContext,
    cx: &App,
) -> Div {
    let shown = if open { games.len() } else { FOLDED };
    let more = (games.len() > shown).then(|| {
        div()
            .id(("board-more", index))
            .cursor_pointer()
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .font_weight(gpui::FontWeight::MEDIUM)
            .child(tr("common.show_more"))
            .on_click(move |event, window, cx| unfold(event, window, cx))
    });
    let covers = games.iter().take(shown).map(|game| cover(game, chat, cx));
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XS))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(metrics::BOARD_COVER_GAP))
                .children(covers),
        )
        .children(more)
}
