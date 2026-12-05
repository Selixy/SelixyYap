use gpui::{
    AnyElement, Context, Div, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::application::{Action, ReactionsWindow};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, color, metrics, theme};

use super::dialog::Reactions;
use crate::common::{Host, clicked, problem};

fn row(
    index: usize,
    person: &selixyyap_core::chat::Reactor,
    removable: bool,
    chat: &ChatContext,
    cx: &Context<'_, Host<Reactions>>,
) -> impl IntoElement {
    let theme = theme(cx);
    let picture = Some(person.avatar.as_str()).filter(|picture| !picture.is_empty());
    let face = Avatar::new(
        ElementId::from(("reactor-face", index)),
        person.name.clone(),
        chat.clone(),
    )
    .size(metrics::REACTIONS_FACE)
    .picture(picture);
    let words = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .truncate()
                .text_color(color(theme.text))
                .font_weight(FontWeight::MEDIUM)
                .child(person.name.clone()),
        )
        .child(
            div()
                .truncate()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .line_height(px(metrics::TINY_LINE_HEIGHT))
                .text_color(color(theme.muted))
                .child(person.username.clone()),
        );
    let id = person.id.clone();
    let remove = IconButton::new(ElementId::from(("reactor-remove", index)), Icon::X)
        .size(ButtonSize::Sm)
        .tooltip(tr("reactions.remove_reaction"))
        .on_click(clicked(
            move |_: &mut Reactions| Some(Action::RemoveReactor(id.clone())),
            cx,
        ));
    div()
        .id(ElementId::from(("reactor", index)))
        .group("reactor")
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_SM))
        .py(px(metrics::SPACE_XXS))
        .child(face)
        .child(words)
        .when(removable, |row| {
            row.child(
                div()
                    .invisible()
                    .group_hover("reactor", |s| s.visible())
                    .child(remove),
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
        .map(|(index, person)| {
            let removable = !window.poll && (person.me || window.can_remove);
            row(index, person, removable, chat, cx).into_any_element()
        })
        .collect();
    let failed = window.error.clone().map(|error| problem(error, cx));
    div().flex().flex_col().children(rows).children(failed)
}
