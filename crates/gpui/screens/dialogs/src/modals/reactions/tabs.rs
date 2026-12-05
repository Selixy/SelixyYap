use gpui::{
    AnyElement, Context, Div, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_chat::{ChatContext, emoji};
use selixyyap_core::application::{Action, ReactionsWindow};
use selixyyap_gpui_kit::{color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::dialog::Reactions;
use crate::common::{Host, clicked};

fn tab(
    index: usize,
    (key, count): (String, usize),
    chosen: bool,
    face: Option<AnyElement>,
    cx: &Context<'_, Host<Reactions>>,
) -> impl IntoElement {
    let theme = theme(cx);
    let (lit, ink) = (color(theme.hover), color(theme.text));
    let tab = div()
        .id(ElementId::from(("reactions-tab", index)))
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .h(px(metrics::REACTIONS_TAB_HEIGHT))
        .px(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_SM))
        .cursor_pointer()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink)
        .children(face)
        .child(count.to_string())
        .on_click(clicked(
            move |_: &mut Reactions| Some(Action::ShowReactors(key.clone())),
            cx,
        ));
    if chosen {
        tab.bg(lit)
    } else {
        tab.hover(move |style| style.bg(lit.opacity(metrics::REACTIONS_TAB_HOVER)))
    }
}

pub(super) fn tabs(
    window: &ReactionsWindow,
    session: &gpui::Entity<Session>,
    chat: &ChatContext,
    cx: &Context<'_, Host<Reactions>>,
) -> Div {
    let state = session.read(cx).state();
    let message = state.message(&window.item);
    let found: Vec<(String, usize, Option<AnyElement>)> = if window.poll {
        state
            .window_answers()
            .iter()
            .map(|answer| {
                let words = div()
                    .truncate()
                    .child(answer.text.clone())
                    .into_any_element();
                (answer.id.to_string(), answer.votes, Some(words))
            })
            .collect()
    } else {
        state
            .window_reactions()
            .into_iter()
            .map(|reaction| {
                let face = message
                    .map(|message| emoji(chat, message, &reaction.key, metrics::REACTIONS_EMOJI));
                (reaction.key.clone(), reaction.count, face)
            })
            .collect()
    };
    let tabs = found
        .into_iter()
        .enumerate()
        .map(|(index, (key, count, face))| {
            let chosen = key == window.key;
            tab(index, (key, count), chosen, face, cx)
        });
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(metrics::SPACE_XXS))
        .w(px(metrics::REACTIONS_TABS_WIDTH))
        .pr(px(metrics::REACTIONS_TABS_INSET))
        .border_r_1()
        .border_color(color(theme(cx).edge))
        .children(tabs)
}
