use gpui::{AnyElement, Div, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, Theme, color, keycap, metrics, plain_theme};

use crate::common::Ui;

#[derive(Clone, Copy)]
pub(crate) enum Cap {
    Key(&'static str),
    Word(&'static str),
    Arrow(Icon),
}

pub(crate) struct Entry {
    pub(crate) action: &'static str,
    pub(crate) combos: &'static [&'static [Cap]],
}

pub(super) fn entry_row(ui: Ui<'_>, entry: &Entry) -> AnyElement {
    let theme = plain_theme(ui.cx);
    let label = div()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::SHORTCUT_LINE_HEIGHT))
        .text_color(color(theme.text))
        .child(SharedString::from(tr(entry.action)));
    let combos = div()
        .flex()
        .flex_col()
        .items_end()
        .gap(px(metrics::KEYCAP_GAP))
        .children(entry.combos.iter().map(|combo| combo_view(&theme, combo)));
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(metrics::SPACE_MD))
        .px(px(metrics::SPACE_MD))
        .child(label)
        .child(combos)
        .into_any_element()
}

fn combo_view(theme: &Theme, combo: &[Cap]) -> Div {
    div()
        .flex()
        .gap(px(metrics::KEYCAP_GAP))
        .children(combo.iter().map(|cap| cap_view(theme, *cap)))
}

fn cap_view(theme: &Theme, cap: Cap) -> AnyElement {
    match cap {
        Cap::Key(text) => keycap(theme, SharedString::from(text.to_uppercase())).into_any_element(),
        Cap::Word(key) => {
            keycap(theme, SharedString::from(tr(key).to_uppercase())).into_any_element()
        }
        Cap::Arrow(icon) => keycap(
            theme,
            Glyph::new(icon)
                .size(metrics::KEYCAP_ICON)
                .color(color(theme.text)),
        )
        .into_any_element(),
    }
}
