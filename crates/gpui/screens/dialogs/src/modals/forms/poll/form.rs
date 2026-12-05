use gpui::{Context, ParentElement};
use selixyyap_core::{
    application::{Action, POLL_HOURS, PollDraft, PollEdit, QUESTION_LIMIT},
    i18n::tr,
};
use selixyyap_dialogs::POLL_DURATION_LABELS;
use selixyyap_gpui_kit::{Button, ButtonKind, Icon};

use super::{Poll, answers::rows};
use crate::common::{
    Check, Host, Sheet, choices, clicked, closing, confirming, labeled, problem, stack,
};

pub(super) fn form(poll: &Poll, draft: &PollDraft, cx: &Context<'_, Host<Poll>>) -> Sheet {
    let counted = format!(
        "{} · {} / {QUESTION_LIMIT}",
        tr("switcher.question"),
        draft.question.chars().count()
    );
    let add = draft.can_add().then(|| {
        Button::new("poll-add", tr("switcher.add_another_answer"))
            .kind(ButtonKind::Secondary)
            .icon(Icon::Plus)
            .on_click(clicked(
                |_: &mut Poll| Some(Action::EditPoll(PollEdit::AddAnswer)),
                cx,
            ))
    });
    let duration = choices(
        "poll-duration",
        POLL_DURATION_LABELS.map(tr),
        draft.duration.min(POLL_HOURS.len() - 1),
        |_: &mut Poll, index| Some(Action::EditPoll(PollEdit::Duration(index))),
        cx,
    );
    let several = !draft.multiselect;
    let multiple = Check::new(
        "poll-multiple",
        tr("switcher.allow_multiple_answers"),
        draft.multiselect,
    )
    .on_click(clicked(
        move |_: &mut Poll| Some(Action::EditPoll(PollEdit::Multiselect(several))),
        cx,
    ));
    let error = draft
        .error
        .clone()
        .or_else(|| draft.problem().map(str::to_owned));
    let post = if draft.posting {
        tr("common.posting")
    } else {
        tr("common.post")
    };
    Sheet::new("poll")
        .title(tr("switcher.create_a_poll"))
        .child(labeled(counted, poll.question.clone()))
        .child(labeled(
            tr("switcher.answers"),
            stack().children(rows(poll, draft, cx)),
        ))
        .children(add)
        .child(labeled(tr("common.duration"), duration))
        .child(multiple)
        .children(error.map(|error| problem(error, cx)))
        .footer(closing(tr("common.cancel"), cx))
        .footer(confirming(post, ButtonKind::Primary, draft.can_post(), cx))
}
