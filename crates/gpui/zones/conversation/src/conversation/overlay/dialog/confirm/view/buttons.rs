use gpui::Context;
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Button, ButtonKind};

use crate::conversation::overlay::dialog::confirm::ConfirmDelete;

pub(super) fn button(delete: bool, cx: &mut Context<'_, ConfirmDelete>) -> Button {
    let (id, key, kind) = if delete {
        ("confirm-delete-yes", "common.delete", ButtonKind::Danger)
    } else {
        ("confirm-delete-no", "common.cancel", ButtonKind::Secondary)
    };
    Button::new(id, tr(key))
        .kind(kind)
        .on_click(cx.listener(move |confirm, _, _, cx| confirm.answer(delete, cx)))
}
