use gpui::{App, Div, FontWeight, Hsla, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat_core::{ChatEvent, Surface};
use selixyyap_core::{
    chat::{NoticeKind, PollCard},
    i18n::tr,
};
use selixyyap_gpui_kit::{
    Button, ButtonKind, ButtonSize, Glyph, Icon, color, metrics, poll_answer_color,
    poll_check_colors, theme,
};

use crate::{common::*, message::row::Message};

fn check(cx: &App) -> Div {
    let (ring, tick) = poll_check_colors(true, true, cx);
    let inset = (metrics::POLL_OUTCOME_CHECK - metrics::POLL_OUTCOME_CHECK_DOT) / 2.0;
    div()
        .relative()
        .flex_none()
        .size(px(metrics::POLL_OUTCOME_CHECK))
        .child(
            div()
                .absolute()
                .top(px(inset))
                .left(px(inset))
                .size(px(metrics::POLL_OUTCOME_CHECK_DOT))
                .rounded_full()
                .bg(tick),
        )
        .child(
            Glyph::new(Icon::CircleCheckFilled)
                .size(metrics::POLL_OUTCOME_CHECK)
                .color(ring),
        )
}

fn open(view: &Message, item: Option<&String>) -> Option<impl IntoElement> {
    let event = ChatEvent::Jump(item?.clone());
    let button = Button::new("view-poll", tr("polls.view_poll"))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Sm);
    if view.ctx.surface == Surface::Preview {
        return Some(button);
    }
    let ctx = view.ctx.clone();
    Some(button.on_click(move |_, window, cx| {
        cx.stop_propagation();
        ctx.emit(&event, window, cx);
    }))
}

fn picture(view: &Message, card: &PollCard, tint: Hsla) -> Option<Div> {
    let inside = match card {
        PollCard::NoVotes => Glyph::new(Icon::PollNoVotes)
            .size(metrics::ICON)
            .color(tint)
            .into_any_element(),
        PollCard::Victor { emoji: key, .. } => {
            emoji(&view.ctx, &view.message, key.as_ref()?, metrics::ICON)
        }
        PollCard::Tie(_) => return None,
    };
    Some(
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(metrics::POLL_OUTCOME_IMAGE))
            .rounded(px(metrics::RADIUS_SM))
            .bg(poll_answer_color())
            .child(inside),
    )
}

fn words(card: &PollCard, cx: &App) -> Div {
    let theme = theme(cx);
    let (title, share) = match card {
        PollCard::Victor { text, percent, .. } => {
            let share = tr("polls.winning_answer").replace("{}", &percent.to_string());
            (text.clone(), Some(share))
        }
        PollCard::Tie(percent) => (tr("polls.tied").to_owned(), Some(format!("{percent}%"))),
        PollCard::NoVotes => (tr("polls.no_winner").to_owned(), None),
    };
    let won = matches!(card, PollCard::Victor { .. });
    let first = line()
        .gap(px(metrics::SPACE_XXS))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color(theme.text))
        .child(div().min_w_0().truncate().child(title))
        .children(won.then(|| check(cx)));
    let second = share.map(|share| {
        div()
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::TINY_LINE_HEIGHT))
            .font_weight(FontWeight::MEDIUM)
            .text_color(color(theme.muted))
            .child(share)
    });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(metrics::POLL_EMOJI_GAP))
        .child(first)
        .children(second)
}

pub(super) fn outcome(view: &Message, cx: &App) -> Option<Div> {
    let NoticeKind::PollResult(found) = &view.message.notice.as_ref()?.kind else {
        return None;
    };
    let card = found.card.as_ref()?;
    let picture = picture(view, card, color(theme(cx).secondary));
    let trim = picture
        .as_ref()
        .map_or(0.0, |_| metrics::SPACE_MD - metrics::SPACE_XS);
    Some(
        panel(cx)
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .mt(px(metrics::POLL_OUTCOME_TOP))
            .w_full()
            .max_w(px(metrics::POLL_OUTCOME_WIDTH - trim))
            .pl(px(metrics::SPACE_MD - trim))
            .pr(px(metrics::SPACE_MD))
            .py(px(metrics::SPACE_XS))
            .children(picture)
            .child(words(card, cx))
            .children(open(view, found.item.as_ref())),
    )
}
