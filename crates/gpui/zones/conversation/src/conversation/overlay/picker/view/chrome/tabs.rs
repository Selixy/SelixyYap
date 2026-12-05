use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{color, metrics, theme};

use crate::conversation::overlay::picker::{Picker, PickerTab};

const HEIGHT: f32 = 30.0;

fn tab(shown: PickerTab, chosen: PickerTab, cx: &Context<'_, Picker>) -> impl IntoElement + use<> {
    let (id, key) = match shown {
        PickerTab::Gifs => ("picker-gifs", "picker.kit.gifs"),
        PickerTab::Emoji => ("picker-emojis", "picker.kit.emoji"),
        PickerTab::Stickers => ("picker-stickers", "picker.kit.stickers"),
    };
    let theme = theme(cx);
    let (active, hover, text) = (color(theme.active), color(theme.hover), color(theme.text));
    let tab = div()
        .id(id)
        .flex()
        .items_center()
        .h(px(HEIGHT))
        .px(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_SM))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .child(tr(key))
        .on_click(cx.listener(move |picker, _, window, cx| picker.switch(shown, window, cx)));
    if shown == chosen {
        tab.bg(active).text_color(text)
    } else {
        tab.text_color(text)
            .hover(move |style| style.bg(hover))
    }
}

pub(in crate::conversation::overlay::picker::view) fn tabs(
    chosen: PickerTab,
    cx: &Context<'_, Picker>,
) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_none()
        .gap(px(metrics::SPACE_XS))
        .px(px(metrics::SPACE_MD))
        .pt(px(metrics::SPACE_MD))
        .children(
            [PickerTab::Gifs, PickerTab::Stickers, PickerTab::Emoji]
                .map(|shown| tab(shown, chosen, cx)),
        )
}
