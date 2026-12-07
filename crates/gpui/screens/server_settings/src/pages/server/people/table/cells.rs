// Les colonnes proportionnelles des listes de personnes : en-têtes, cellules de texte et ligne.

use gpui::{AnyElement, Div, FontWeight, Hsla, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{border_subtle, color, metrics};

use crate::common::Ui;

const HEADINGS_HEIGHT: f32 = 78.0;
pub(crate) const END: f32 = 89.0;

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

pub(crate) fn fixed_column(width: u16) -> Div {
    column(width).flex_basis(px(f32::from(width)))
}

pub(crate) fn columns(cells: Vec<AnyElement>, end: Option<AnyElement>) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .w_full()
        .px(px(metrics::SPACE_XS))
        .children(cells)
        .child(div().flex_none().w(px(END)).children(end))
}

pub(crate) fn headings_with(
    ui: Ui<'_>,
    lead: Option<AnyElement>,
    titles: impl Iterator<Item = (&'static str, u16)>,
) -> AnyElement {
    let ink = ui.ink(|theme| theme.text);
    let cells = lead
        .into_iter()
        .chain(titles.map(|(words, share)| {
            fixed_column(share)
                .px(px(metrics::SPACE_XS))
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::TINY_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ink)
                .child(div().flex_1().min_w_0().child(tr(words)))
                .into_any_element()
        }))
        .collect();
    columns(cells, None)
        .h(px(HEADINGS_HEIGHT))
        .pb(px(metrics::SPACE_XS))
        .border_t_1()
        .border_color(color(border_subtle(ui.cx)))
        .into_any_element()
}

pub(crate) fn text_cell(
    words: impl IntoElement,
    (size, ink): (f32, Hsla),
    share: u16,
) -> AnyElement {
    fixed_column(share)
        .pl(px(metrics::SPACE_XXS))
        .pr(px(metrics::SPACE_XS))
        .text_size(px(size))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .text_color(ink)
        .child(div().min_w_0().child(words))
        .into_any_element()
}
