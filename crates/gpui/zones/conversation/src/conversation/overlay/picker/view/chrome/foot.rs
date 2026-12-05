use gpui::{AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::{self, tr};
use selixyyap_gpui_kit::{color, metrics, theme};

use crate::conversation::overlay::picker::Picker;

const HEIGHT: f32 = 48.0;

pub(in crate::conversation::overlay::picker::view) fn foot(
    face: Option<AnyElement>,
    words: String,
    named: bool,
    cx: &Context<'_, Picker>,
) -> AnyElement {
    let theme = theme(cx);
    let (ink, weight) = if named {
        (theme.text, FontWeight::BOLD)
    } else {
        (theme.muted, FontWeight::NORMAL)
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .w_full()
        .h(px(HEIGHT))
        .gap(px(metrics::SPACE_XS))
        .px(px(metrics::SPACE_SM))
        .bg(color(theme.sunken))
        .text_color(color(ink))
        .font_weight(weight)
        .children(face)
        .child(div().min_w_0().truncate().child(words))
        .into_any_element()
}

pub(in crate::conversation::overlay::picker::view) fn sticker_foot(
    face: Option<AnyElement>,
    name: String,
    pack: Option<String>,
    cx: &Context<'_, Picker>,
) -> AnyElement {
    let theme = theme(cx);
    let lines = div()
        .flex()
        .flex_col()
        .min_w_0()
        .child(
            div()
                .truncate()
                .text_color(color(theme.text))
                .font_weight(FontWeight::SEMIBOLD)
                .child(name),
        )
        .children(pack.map(|pack| {
            div()
                .truncate()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .text_color(color(theme.muted))
                .child(i18n::fill(tr("picker.stickers.from"), &[&pack]))
        }));
    div()
        .flex()
        .flex_none()
        .items_center()
        .w_full()
        .h(px(HEIGHT))
        .gap(px(metrics::SPACE_XS))
        .px(px(metrics::SPACE_MD))
        .bg(color(theme.sunken))
        .children(face)
        .child(lines)
        .into_any_element()
}
