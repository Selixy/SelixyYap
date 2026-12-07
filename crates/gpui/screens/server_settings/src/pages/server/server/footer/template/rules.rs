use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, white};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use crate::common::Ui;

fn mark(ui: Ui<'_>, copied: bool) -> AnyElement {
    let (icon, ink) = match copied {
        true => (Icon::CircleCheckFilled, ui.ink(|theme| theme.live)),
        false => (Icon::CircleX, ui.ink(|theme| theme.danger)),
    };
    let inset = (metrics::TEMPLATE_ROW_ICON - metrics::TEMPLATE_ROW_ICON_CORE) / 2.0;
    div()
        .relative()
        .flex_none()
        .size(px(metrics::TEMPLATE_ROW_ICON))
        .child(
            div()
                .absolute()
                .top(px(inset))
                .left(px(inset))
                .size(px(metrics::TEMPLATE_ROW_ICON_CORE))
                .rounded_full()
                .bg(white()),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .child(Glyph::new(icon).size(metrics::TEMPLATE_ROW_ICON).color(ink)),
        )
        .into_any_element()
}

fn column(ui: Ui<'_>, copied: bool, title: &'static str, rows: [&'static str; 3]) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_MD))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(ui.ink(|theme| theme.text))
        .child(div().font_weight(FontWeight::MEDIUM).child(title))
        .children(rows.map(|words| {
            div()
                .flex()
                .gap(px(metrics::SPACE_MD))
                .child(mark(ui, copied))
                .child(div().flex_1().min_w_0().child(words))
        }))
        .into_any_element()
}

pub(super) fn rules(ui: Ui<'_>) -> AnyElement {
    let copies = [
        tr("server_settings.template.channels"),
        tr("server_settings.template.roles"),
        tr("server_settings.template.defaults"),
    ];
    let skips = [
        tr("server_settings.template.messages"),
        tr("server_settings.template.members"),
        tr("server_settings.template.perks"),
    ];
    div()
        .flex()
        .w_full()
        .p(px(metrics::SPACE_MD))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ui.ink(|theme| theme.sunken))
        .child(column(
            ui,
            true,
            tr("server_settings.template.will_copy"),
            copies,
        ))
        .child(column(
            ui,
            false,
            tr("server_settings.template.will_not_copy"),
            skips,
        ))
        .into_any_element()
}
