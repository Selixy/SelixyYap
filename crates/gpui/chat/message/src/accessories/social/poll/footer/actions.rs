use gpui::{AnyElement, ClickEvent, IntoElement};
use selixyyap_chat_core::{ChatContext, ChatEvent, PollStage, Surface};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize};

use super::super::view::View;

fn sending(button: Button, ctx: &ChatContext, event: ChatEvent) -> Button {
    if ctx.surface == Surface::Preview {
        return button;
    }
    let ctx = ctx.clone();
    button.on_click(move |_: &ClickEvent, window, cx| {
        cx.stop_propagation();
        ctx.emit(&event, window, cx);
    })
}

pub(super) fn action(view: &View<'_>) -> Option<AnyElement> {
    let item = view.message.item.clone();
    let (id, label, event) = match view.stage {
        PollStage::Closed => return None,
        PollStage::Voted => ("remove-vote", "polls.remove_vote", ChatEvent::Unvote(item)),
        PollStage::Peeking => (
            "back-to-vote",
            "polls.go_back_to_vote",
            ChatEvent::PeekPoll(item),
        ),
        PollStage::Choosing => ("vote", "polls.vote", ChatEvent::Vote(item)),
    };
    let choosing = view.stage == PollStage::Choosing;
    let kind = if choosing {
        ButtonKind::Primary
    } else {
        ButtonKind::Secondary
    };
    let button = Button::new(id, tr(label))
        .kind(kind)
        .size(ButtonSize::Sm)
        .disabled(choosing && view.pick.selected.is_empty());
    Some(sending(button, view.ctx, event).into_any_element())
}
