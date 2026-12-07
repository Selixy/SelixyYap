use gpui::{
    AnyElement, Context, Div, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::application::{Action, ReactionsWindow};
use selixyyap_core::chat::Reactor;
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, color, metrics, theme};

use super::dialog::Reactions;
use crate::common::{Host, clicked, problem};

fn words(person: &Reactor, poll: bool, cx: &Context<'_, Host<Reactions>>) -> Div {
    let theme = theme(cx);
    let weight = match poll {
        true => FontWeight::NORMAL,
        false => FontWeight::MEDIUM,
    };
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .truncate()
                .text_color(color(theme.text))
                .font_weight(weight)
                .when(poll, |name| name.line_height(px(metrics::NAV_LINE_HEIGHT)))
                .child(person.name.clone()),
        )
        .child(
            div()
                .truncate()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .line_height(px(match poll {
                    true => metrics::POLL_VOTERS_HANDLE_LINE,
                    false => metrics::TINY_LINE_HEIGHT,
                }))
                .text_color(color(theme.muted))
                .child(person.username.clone()),
        )
}

fn remove(index: usize, person: &Reactor, cx: &Context<'_, Host<Reactions>>) -> IconButton {
    let id = person.id.clone();
    IconButton::new(ElementId::from(("reactor-remove", index)), Icon::X)
        .size(ButtonSize::Sm)
        .tooltip(tr("reactions.remove_reaction"))
        .on_click(clicked(
            move |_: &mut Reactions| Some(Action::RemoveReactor(id.clone())),
            cx,
        ))
}

fn row(
    index: usize,
    person: &Reactor,
    window: &ReactionsWindow,
    chat: &ChatContext,
    cx: &Context<'_, Host<Reactions>>,
) -> impl IntoElement {
    let removable = !window.poll && (person.me || window.can_remove);
    let size = match window.poll {
        true => metrics::POLL_VOTERS_FACE,
        false => metrics::REACTIONS_FACE,
    };
    let picture = Some(person.avatar.as_str()).filter(|picture| !picture.is_empty());
    let face = Avatar::new(
        ElementId::from(("reactor-face", index)),
        person.name.clone(),
        chat.clone(),
    )
    .size(size)
    .picture(picture);
    div()
        .id(ElementId::from(("reactor", index)))
        .group("reactor")
        .flex()
        .items_center()
        .map(|row| match window.poll {
            true => row
                .gap(px(metrics::SPACE_XS))
                .h(px(metrics::POLL_VOTERS_ROW)),
            false => row.gap(px(metrics::SPACE_SM)).py(px(metrics::SPACE_XXS)),
        })
        .child(face)
        .child(words(person, window.poll, cx))
        .when(removable, |row| {
            row.child(
                div()
                    .invisible()
                    .group_hover("reactor", |s| s.visible())
                    .child(remove(index, person, cx)),
            )
        })
}

pub(super) fn people(
    window: &ReactionsWindow,
    chat: &ChatContext,
    cx: &Context<'_, Host<Reactions>>,
) -> Div {
    let rows: Vec<AnyElement> = window
        .people
        .iter()
        .enumerate()
        .map(|(index, person)| row(index, person, window, chat, cx).into_any_element())
        .collect();
    let failed = window.error.clone().map(|error| problem(error, cx));
    div().flex().flex_col().children(rows).children(failed)
}
