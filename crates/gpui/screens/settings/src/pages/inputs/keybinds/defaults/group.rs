use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::metrics;

use super::entry::{Entry, entry_row};
use crate::common::{Ui, note, rule};

pub(crate) struct Group {
    pub(crate) name: Option<&'static str>,
    pub(crate) note: Option<&'static str>,
    pub(crate) entries: &'static [Entry],
}

pub(super) fn group_view(ui: Ui<'_>, group: &Group) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(metrics::SPACE_MD))
        .children(head(ui, group))
        .child(card(ui, group.entries))
        .into_any_element()
}

fn head(ui: Ui<'_>, group: &Group) -> Option<AnyElement> {
    if group.name.is_none() && group.note.is_none() {
        return None;
    }
    let head = div()
        .flex()
        .flex_col()
        .gap(px(metrics::SHORTCUT_HEAD_GAP))
        .children(group.name.map(|name| legend(ui, name)))
        .children(group.note.map(|text| note(ui, tr(text))));
    Some(head.into_any_element())
}

fn legend(ui: Ui<'_>, name: &'static str) -> AnyElement {
    div()
        .text_size(px(metrics::TITLE_TEXT_SIZE))
        .line_height(px(metrics::TITLE_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ui.ink(|theme| theme.text))
        .child(SharedString::from(tr(name)))
        .into_any_element()
}

fn card(ui: Ui<'_>, entries: &'static [Entry]) -> AnyElement {
    let mut rows = Vec::with_capacity(entries.len() * 2);
    for (index, entry) in entries.iter().enumerate() {
        if index > 0 {
            rows.push(rule().into_any_element());
        }
        rows.push(entry_row(ui, entry));
    }
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_MD))
        .py(px(metrics::SPACE_MD))
        .rounded(px(metrics::RADIUS_MD))
        .border_1()
        .border_color(ui.ink(|theme| theme.line))
        .bg(ui.ink(|theme| theme.raised))
        .children(rows)
        .into_any_element()
}
