// Les colonnes proportionnelles des listes de personnes : en-têtes, cellules de texte et ligne.

use gpui::{AnyElement, Div, FontWeight, Hsla, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::metrics;

use crate::common::Ui;

pub(crate) const ROW: f32 = 56.0;
pub(crate) const END: f32 = metrics::BUTTON_SM;

pub(crate) fn column(share: u16) -> Div {
    let mut cell = div()
        .flex()
        .items_center()
        .flex_basis(px(0.0))
        .min_w_0()
        .overflow_hidden();
    cell.style().flex_grow = Some(f32::from(share));
    cell.style().flex_shrink = Some(1.0);
    cell
}

pub(crate) fn columns(cells: Vec<AnyElement>, end: Option<AnyElement>) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .w_full()
        .gap(px(metrics::SPACE_XS))
        .px(px(metrics::SPACE_XS))
        .children(cells)
        .child(div().flex_none().w(px(END)).children(end))
}

pub(crate) fn headings(
    ui: Ui<'_>,
    titles: impl Iterator<Item = (&'static str, u16)>,
) -> AnyElement {
    headings_with(ui, None, titles)
}

pub(crate) fn headings_with(
    ui: Ui<'_>,
    lead: Option<AnyElement>,
    titles: impl Iterator<Item = (&'static str, u16)>,
) -> AnyElement {
    let ink = ui.ink(|theme| theme.secondary);
    let cells = lead
        .into_iter()
        .chain(titles.map(|(words, share)| {
            column(share)
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ink)
                .child(div().truncate().child(tr(words)))
                .into_any_element()
        }))
        .collect();
    columns(cells, None).into_any_element()
}

pub(crate) fn text_cell(
    words: impl IntoElement,
    (size, ink): (f32, Hsla),
    share: u16,
) -> AnyElement {
    column(share)
        .text_size(px(size))
        .text_color(ink)
        .child(div().min_w_0().truncate().child(words))
        .into_any_element()
}
