use gpui::{
    Context, Div, ElementId, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Stateful, StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_chat::{ChatContext, emoji};
use selixyyap_core::application::{Action, AppState, ReactionsWindow};
use selixyyap_core::{
    chat::{ChatMessage, PollAnswer},
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{ModalSize, border_wash_color, color, metrics, plain_theme, theme};
use selixyyap_gpui_session::Session;
use selixyyap_theme::backdrop::BORDER_WASH;

use crate::common::{Host, Sheet, clicked};
use crate::modals::reactions::dialog::Reactions;

fn tab(
    answer: &PollAnswer,
    chosen: bool,
    message: &ChatMessage,
    chat: &ChatContext,
    cx: &Context<'_, Host<Reactions>>,
) -> impl IntoElement {
    let theme = theme(cx);
    let lit = color(theme.hover);
    let key = answer.id.to_string();
    let face = answer
        .emoji
        .as_ref()
        .map(|key| emoji(chat, message, key, metrics::ICON));
    let tab = div()
        .id(("voters-tab", answer.id as usize))
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .min_h(px(metrics::POLL_VOTERS_TAB_HEIGHT))
        .px(px(metrics::SPACE_SM))
        .py(px(metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_XS))
        .cursor_pointer()
        .text_size(px(metrics::TEXT_SIZE))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color(theme.text))
        .children(face)
        .child(
            div()
                .flex()
                .min_w_0()
                .gap(px(metrics::POLL_EMOJI_GAP))
                .child(div().min_w_0().truncate().child(answer.text.clone()))
                .child(div().flex_none().child(format!("({})", answer.votes))),
        )
        .on_click(clicked(
            move |_: &mut Reactions| Some(Action::ShowReactors(key.clone())),
            cx,
        ));
    if chosen {
        tab.bg(color(plain_theme(cx).rail))
    } else {
        tab.hover(move |style| style.bg(lit.opacity(metrics::REACTIONS_TAB_HOVER)))
    }
}

pub(in crate::modals::reactions) fn answers(
    window: &ReactionsWindow,
    session: &Entity<Session>,
    chat: &ChatContext,
    cx: &Context<'_, Host<Reactions>>,
) -> Stateful<Div> {
    let state = session.read(cx).state();
    let tabs = state.message(&window.item).map(|message| {
        state.window_answers().iter().map(move |answer| {
            let chosen = answer.id.to_string() == window.key;
            tab(answer, chosen, message, chat, cx).into_any_element()
        })
    });
    div()
        .id(ElementId::from("voters-tabs"))
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(metrics::SPACE_XXS))
        .w(px(metrics::POLL_VOTERS_TABS_WIDTH))
        .h(px(metrics::POLL_VOTERS_TABS_HEIGHT))
        .overflow_y_scroll()
        .pr(px(metrics::POLL_VOTERS_TABS_INSET))
        .border_r_1()
        .border_color(border_wash_color(BORDER_WASH, cx))
        .children(tabs.into_iter().flatten())
}

pub(in crate::modals::reactions) fn head(state: &AppState, window: &ReactionsWindow) -> Sheet {
    let sheet = Sheet::new("reactions");
    let poll = state
        .message(&window.item)
        .and_then(|message| message.poll.as_ref())
        .filter(|_| window.poll);
    let Some(poll) = poll else {
        return sheet.title(tr("reactions.reactions"));
    };
    let total = poll.answers.iter().map(|answer| answer.votes).sum();
    sheet
        .size(ModalSize::Voters)
        .title(poll.question.clone())
        .subtitle(i18n::trn("{n} vote", "{n} votes", total))
}
