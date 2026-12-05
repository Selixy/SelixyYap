use gpui::{App, Div, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

use crate::common::*;

pub(crate) fn forwarded(cx: &App) -> Div {
    line()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(theme(cx).muted))
        .child(Glyph::new(Icon::Forward).size(metrics::ICON_SMALL))
        .child(div().italic().child(tr("message.forwarded")))
}
