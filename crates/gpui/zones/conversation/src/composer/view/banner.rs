use gpui::{App, Entity, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::Action,
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Icon, IconButton, color, metrics, theme};
use selixyyap_gpui_session::Session;

use crate::{composer::Banner, conversation::common::sends};

fn cancel(session: &Entity<Session>, editing: bool) -> IconButton {
    let tip = if editing {
        tr("common.cancel")
    } else {
        tr("composer.cancel_reply")
    };
    IconButton::new("composer-cancel", Icon::X)
        .size(ButtonSize::Xs)
        .tooltip(tip)
        .on_click(sends(session, move || {
            if editing {
                Action::CancelEdit
            } else {
                Action::CancelCompose
            }
        }))
}

fn toggle(session: &Entity<Session>, banner: &Banner) -> Button {
    let (label, kind, action): (_, _, fn() -> Action) = match banner {
        Banner::Edit => (tr("common.save"), ButtonKind::Primary, || Action::SaveEdit),
        Banner::Reply { ping, .. } => {
            let label = if *ping {
                tr("composer.on")
            } else {
                tr("composer.off")
            };
            let kind = if *ping {
                ButtonKind::Primary
            } else {
                ButtonKind::Secondary
            };
            (label, kind, || Action::ToggleReplyPing { aside: false })
        }
    };
    Button::new("composer-toggle", label)
        .kind(kind)
        .size(ButtonSize::Xs)
        .on_click(sends(session, action))
}

pub(super) fn banner(
    session: &Entity<Session>,
    banner: &Banner,
    cx: &App,
) -> impl IntoElement + use<> {
    let theme = theme(cx);
    let words = match banner {
        Banner::Edit => tr("menus.edit_message").to_owned(),
        Banner::Reply { author, line, .. } => {
            i18n::fill(tr("composer.replying_to_0_1"), &[author, line])
        }
    };
    div()
        .flex()
        .items_center()
        .w_full()
        .gap(px(metrics::SPACE_XS))
        .pl(px(metrics::SPACE_MD))
        .pr(px(metrics::SPACE_XS))
        .py(px(metrics::SPACE_XXS))
        .bg(color(theme.raised))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color(theme.secondary))
        .child(div().flex_1().min_w_0().truncate().child(words))
        .child(toggle(session, banner))
        .child(cancel(session, *banner == Banner::Edit))
}
