use gpui::{Context, ParentElement};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::ButtonKind;

use super::{note, sending};
use crate::common::{Dialog, Host, Sheet};

pub(crate) fn leaving<D: Dialog>(
    id: &'static str,
    (stay, leave): (fn() -> Action, fn() -> Action),
    cx: &Context<'_, Host<D>>,
) -> Sheet {
    let back = sending("leave-stay", tr("thread.back_to_editing"), stay, cx);
    let exit = sending("leave-exit", tr("thread.exit"), leave, cx);
    Sheet::new(id)
        .title(tr("thread.are_you_sure_you_want_to_go"))
        .child(note(
            tr("thread.any_changes_you_made_will_be_lost_if_you"),
            cx,
        ))
        .footer(back)
        .footer(exit.kind(ButtonKind::Danger))
}
