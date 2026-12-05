use gpui::{AnyElement, App, Div, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::{
    chat::{Beside, CardRow, ChatMessage, Placement},
    i18n::tr,
};
use selixyyap_gpui_kit::{Glyph, Icon, Separator, color, metrics, theme};

use super::button::button;
use crate::{
    accessories::{media, rich::markdown::markdown},
    common::*,
};

fn select(text: &str, disabled: bool, cx: &App) -> Div {
    let boxed = panel(cx)
        .flex()
        .items_center()
        .justify_between()
        .p(px(metrics::SPACE_XS))
        .text_color(color(theme(cx).muted))
        .child(text.to_owned())
        .child(Glyph::new(Icon::ChevronDown).size(metrics::ICON_MEDIUM));
    if disabled {
        boxed.opacity(FADED)
    } else {
        boxed
    }
}

pub(super) fn row(
    message: &ChatMessage,
    ctx: &ChatContext,
    place: (usize, usize),
    found: &CardRow,
    cx: &App,
) -> AnyElement {
    let key = format!("card-{}-{}", place.0, place.1);
    match found {
        CardRow::Text { text, beside } => {
            let id = SharedString::from(key.clone());
            let words = markdown(id, text, message, ctx, metrics::TEXT_SIZE, cx);
            let beside = beside.as_ref().and_then(|beside| match beside {
                Beside::Thumbnail(slot) => {
                    media::thumbnail(message, ctx, Placement::Component(*slot), cx)
                }
                Beside::Button(found) => Some(button(ctx, format!("{key}-beside"), found, cx)),
            });
            div()
                .flex()
                .gap(px(metrics::SPACE_XS))
                .child(column().flex_1().child(words))
                .children(beside)
                .into_any_element()
        }
        CardRow::Media(slot) => {
            let at = Placement::Component(*slot);
            column()
                .children(media::gallery(message, ctx, at, cx))
                .children(media::files(message, ctx, at, cx))
                .into_any_element()
        }
        CardRow::Separator { divider, large } => {
            let gap = if *large { metrics::SPACE_XS } else { 0.0 };
            let rule = divider.then(Separator::horizontal);
            div().py(px(gap)).children(rule).into_any_element()
        }
        CardRow::Buttons(buttons) => {
            let buttons = buttons
                .iter()
                .enumerate()
                .map(|(index, found)| button(ctx, format!("{key}-{index}"), found, cx));
            line()
                .flex_wrap()
                .gap(px(metrics::SPACE_XS))
                .children(buttons)
                .into_any_element()
        }
        CardRow::Select { text, disabled, .. } => select(text, *disabled, cx).into_any_element(),
        CardRow::Unknown => panel(cx)
            .p(px(metrics::SPACE_MD))
            .text_color(color(theme(cx).secondary))
            .child(tr("components.selixyyap_can_t_show_this_part_of_the_me"))
            .into_any_element(),
    }
}
