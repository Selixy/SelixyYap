use gpui::{App, Div, FontWeight, ParentElement, SharedString, Styled, div, px};
use selixyyap_chat::ChatContext;
use selixyyap_dialogs::Face;
use selixyyap_gpui_kit::{Icon, color, metrics, theme};

use super::face;
use crate::common::note;

const CARD_FACE: f32 = 48.0;

pub(crate) fn card(
    shown: Option<&Face<Icon>>,
    name: &str,
    details: impl IntoIterator<Item = String>,
    chat: &ChatContext,
    cx: &App,
) -> Div {
    let picture = shown.map(|shown| face(shown, "card-face", name, CARD_FACE, chat, cx));
    let words = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .truncate()
                .child(SharedString::from(name.to_owned())),
        )
        .children(
            details
                .into_iter()
                .filter(|detail| !detail.is_empty())
                .map(|detail| note(detail, cx)),
        );
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_SM))
        .p(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_SM))
        .bg(color(theme(cx).sunken))
        .children(picture)
        .child(words)
}
