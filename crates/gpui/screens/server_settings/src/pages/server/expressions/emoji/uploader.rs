use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Separator, metrics};

use crate::common::{Ui, stack};

pub(super) fn uploader(ui: Ui<'_>, button: Div) -> AnyElement {
    let hint = div()
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .text_color(ui.ink(|theme| theme.text))
        .child(tr("server_settings.expressions.drop_hint"));
    stack()
        .gap(px(metrics::SPACE_LG))
        .pb(px(metrics::EMOJI_UPLOADER_FOOT))
        .child(button)
        .child(hint)
        .child(Separator::horizontal().subtle())
        .into_any_element()
}
