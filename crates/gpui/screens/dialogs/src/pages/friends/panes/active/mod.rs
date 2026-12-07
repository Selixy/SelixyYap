// La colonne « En ligne » : une carte par ami connecté qui a une activité en cours.

use gpui::{Div, FontWeight, IntoElement, ParentElement, Styled, div, px, relative};
use selixyyap_chat::{Surface, people::current_activity};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Scroller, border_subtle, card_rest, color, metrics, strong_text, theme};
use selixyyap_gpui_session::Session;

use crate::pages::friends::Friends;

mod card;
mod time;

fn title(cx: &gpui::App) -> Div {
    div()
        .flex_none()
        .px(px(metrics::SPACE_MD))
        .pt(px(metrics::ACTIVE_TITLE_TOP))
        .pb(px(metrics::ACTIVE_TITLE_GAP))
        .text_size(px(metrics::TITLE_TEXT_SIZE))
        .line_height(px(metrics::TITLE_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color(strong_text(cx)))
        .child(tr("common.online"))
}

fn quiet(cx: &gpui::App) -> Div {
    let colors = theme(cx);
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .p(px(metrics::SPACE_MD))
        .rounded(px(metrics::RADIUS_SM))
        .bg(color(card_rest(cx)))
        .text_center()
        .child(
            div()
                .line_height(px(metrics::ICON_MEDIUM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color(colors.text))
                .child(tr("active_now.it_s_quiet_for_now")),
        )
        .child(
            div()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .text_color(color(colors.secondary))
                .child(tr("active_now.when_a_friend_starts_an_activity_u_2014")),
        )
}

pub(in crate::pages::friends) fn active_now(
    friends: &Friends,
    cx: &gpui::App,
) -> impl IntoElement + use<> {
    let state = friends.session.read(cx).state();
    let chat = Session::chat(&friends.session, Surface::Preview, cx);
    let cards: Vec<_> = state
        .friends
        .iter()
        .filter_map(|friend| {
            let activity = current_activity(friend)?;
            Some(card::card((friend, activity), (state, &chat), cx))
        })
        .collect();
    let body = if cards.is_empty() {
        quiet(cx).into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(metrics::SPACE_SM))
            .pt(px(metrics::ACTIVE_CARDS_TOP))
            .children(cards)
            .into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .flex_shrink()
        .w(relative(metrics::ACTIVE_COLUMN_SHARE))
        .min_w(px(metrics::ACTIVE_COLUMN_MIN_WIDTH))
        .max_w(px(metrics::ACTIVE_COLUMN_MAX_WIDTH))
        .border_l_1()
        .border_color(color(border_subtle(cx)))
        .child(title(cx))
        .child(
            Scroller::new("friends-active")
                .flex_1()
                .px(px(metrics::SPACE_MD))
                .child(body),
        )
}
