use gpui::{
    AnyElement, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{border_wash_color, brand_text_color, metrics};

use crate::common::{
    BORDER_SUBTLE_WASH, FILTER_TAB_GAP, FILTER_TAB_HEIGHT, FILTER_TAB_MARK, FILTER_TABS_TOP,
    FILTER_TABS_WIDTH, Ui,
};

fn tab(ui: Ui<'_>, graphic: bool, key: &'static str) -> AnyElement {
    let chosen = ui.screen.graphic_filters == graphic;
    let press = ui
        .handle
        .act(move |screen, _, _| screen.graphic_filters = graphic);
    let (mark, line, ink) = if chosen {
        let brand = brand_text_color(ui.cx);
        (FILTER_TAB_MARK, brand, brand)
    } else {
        (
            metrics::BORDER,
            border_wash_color(BORDER_SUBTLE_WASH, ui.cx),
            ui.ink(|theme| theme.secondary),
        )
    };
    div()
        .id(key)
        .flex()
        .items_center()
        .h(px(FILTER_TAB_HEIGHT))
        .pl(px(metrics::SPACE_XS))
        .border_l(px(mark))
        .border_color(line)
        .cursor_pointer()
        .text_size(px(metrics::TEXT_SIZE))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ink)
        .child(tr(key))
        .on_click(press)
        .into_any_element()
}

pub(super) fn tabs(ui: Ui<'_>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(FILTER_TABS_WIDTH))
        .pt(px(FILTER_TABS_TOP))
        .gap(px(FILTER_TAB_GAP))
        .child(tab(ui, false, "settings.messaging.mature_media"))
        .child(tab(ui, true, "settings.messaging.graphic_media"))
        .into_any_element()
}
