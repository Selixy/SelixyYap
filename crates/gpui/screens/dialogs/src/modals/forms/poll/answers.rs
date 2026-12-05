use gpui::{
    AnyElement, Context, ElementId, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use selixyyap_core::{
    application::{Action, PollDraft, PollEdit},
    i18n::tr,
};
use selixyyap_gpui_kit::{Icon, IconButton, metrics};

use super::Poll;
use crate::common::{FieldShape, Host, clicked, field};

pub(super) fn follow(poll: &mut Poll, draft: &PollDraft, cx: &mut Context<'_, Host<Poll>>) {
    poll.answers
        .retain(|(id, _)| draft.answers.iter().any(|answer| answer.id == *id));
    for answer in &draft.answers {
        let id = answer.id;
        if poll.answers.iter().any(|(known, _)| *known == id) {
            continue;
        }
        let typed = move |poll: &mut Poll, text| {
            let index = poll.answers.iter().position(|(known, _)| *known == id)?;
            Some(Action::EditPoll(PollEdit::Answer { index, text }))
        };
        let shape = (tr("switcher.type_your_answer"), FieldShape::Line);
        let input = field(shape, &answer.text, typed, cx);
        poll.answers.push((id, input));
    }
}

fn removal(index: usize, cx: &Context<'_, Host<Poll>>) -> IconButton {
    let removed = move |_: &mut Poll| Some(Action::EditPoll(PollEdit::RemoveAnswer(index)));
    IconButton::new(ElementId::from(("poll-remove", index)), Icon::Trash2)
        .tooltip(tr("switcher.remove_answer"))
        .on_click(clicked(removed, cx))
}

pub(super) fn rows(
    poll: &Poll,
    draft: &PollDraft,
    cx: &Context<'_, Host<Poll>>,
) -> Vec<AnyElement> {
    let several = draft.answers.len() > 1;
    draft
        .answers
        .iter()
        .zip(&poll.answers)
        .enumerate()
        .map(|(index, (answer, (_, input)))| {
            let emoji = answer.emoji.clone().map(SharedString::from);
            div()
                .flex()
                .items_center()
                .gap(px(metrics::SPACE_XS))
                .children(emoji)
                .child(div().flex_1().min_w_0().child(input.clone()))
                .children(several.then(|| removal(index, cx)))
                .into_any_element()
        })
        .collect()
}
