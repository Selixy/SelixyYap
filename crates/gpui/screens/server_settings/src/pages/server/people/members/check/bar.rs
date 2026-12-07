use gpui::{
    AnyElement, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::i18n::{fill, tr};
use selixyyap_gpui_kit::{
    Glyph, Icon, SELECTION_ICON, border_subtle, brand_text_color, color, metrics, rgb_color,
};

use crate::common::Ui;

fn clear(ui: Ui<'_>) -> AnyElement {
    let press = ui.handle.act(|screen, _, cx| {
        screen.local.checked.clear();
        cx.notify();
    });
    div()
        .id("members-clear-selection")
        .cursor_pointer()
        .text_color(brand_text_color(ui.cx))
        .font_weight(FontWeight::MEDIUM)
        .on_click(press)
        .child(tr("server_settings.people.clear_selection"))
        .into_any_element()
}

pub(crate) fn selection_bar(ui: Ui<'_>) -> Option<AnyElement> {
    let count = ui.screen.local.checked.len();
    let words = match count {
        0 => return None,
        1 => tr("server_settings.people.member_selected"),
        _ => tr("server_settings.people.members_selected"),
    };
    let bar = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .h(px(metrics::SELECTION_BAR_HEIGHT))
        .ml(px(metrics::SPACE_MD))
        .px(px(metrics::SPACE_MD))
        .rounded(px(metrics::RADIUS_SM))
        .border(px(metrics::BORDER))
        .border_color(color(border_subtle(ui.cx)))
        .bg(ui.ink(|theme| theme.raised))
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .text_color(ui.ink(|theme| theme.text))
        .child(
            Glyph::new(Icon::ServerProfile)
                .size(metrics::ICON)
                .color(rgb_color(SELECTION_ICON)),
        )
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(fill(words, &[&count])),
        )
        .child(clear(ui));
    Some(
        div()
            .flex()
            .mt(px(-metrics::SELECTION_BAR_OVERLAP))
            .child(bar)
            .into_any_element(),
    )
}
