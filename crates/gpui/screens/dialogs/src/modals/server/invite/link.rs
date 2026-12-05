use gpui::{ClipboardItem, Context, Div, ParentElement, SharedString, Styled, div, px};
use selixyyap_core::{application::InviteDialog, i18n::tr};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, color, metrics, theme};

use super::Invite;
use crate::common::Host;

pub(super) fn link_box(
    shown: &Invite,
    invite: &InviteDialog,
    cx: &Context<'_, Host<Invite>>,
) -> Div {
    let link = invite.link.clone().unwrap_or_default();
    let copied = !link.is_empty() && shown.copied.as_ref() == Some(&link);
    let words = if invite.making {
        SharedString::from(tr("server_dialogs.making_a_link"))
    } else {
        SharedString::from(link.clone())
    };
    let (label, kind) = if copied {
        (tr("common.copied"), ButtonKind::Secondary)
    } else {
        (tr("common.copy"), ButtonKind::Primary)
    };
    let copy = Button::new("invite-copy", label)
        .kind(kind)
        .size(ButtonSize::Sm)
        .disabled(link.is_empty())
        .on_click(cx.listener(move |host, _, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(link.clone()));
            if let Some(shown) = host.shown() {
                shown.copied = Some(link.clone());
            }
            cx.notify();
        }));
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .p(px(metrics::SPACE_XXS))
        .pl(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_SM))
        .bg(color(theme(cx).sunken))
        .child(div().flex_1().min_w_0().truncate().child(words))
        .child(copy)
}
