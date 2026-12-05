use gpui::{Context, ElementId, ParentElement, SharedString, div};
use selixyyap_core::application::{Action, SelectMenu};
use selixyyap_gpui_kit::{Glyph, Icon, ListItem, metrics};

use super::Select;
use crate::common::{Host, clicked};

const CUSTOM_EMOJI: char = '<';

pub(super) fn rows(
    menu: &SelectMenu,
    matching: &[usize],
    cx: &Context<'_, Host<Select>>,
) -> Vec<ListItem> {
    matching
        .iter()
        .map(|&index| {
            let choice = &menu.choices[index];
            let mut row = ListItem::new(ElementId::from(("select-row", index)))
                .label(SharedString::from(choice.label.clone()))
                .selected(choice.selected)
                .on_click(clicked(move |_| Some(Action::ToggleSelect(index)), cx));
            if !choice.description.is_empty() {
                row = row.sublabel(SharedString::from(choice.description.clone()));
            }
            if !choice.emoji.is_empty() && !choice.emoji.starts_with(CUSTOM_EMOJI) {
                row = row.leading(div().child(SharedString::from(choice.emoji.clone())));
            }
            if choice.selected {
                row = row.trailing(Glyph::new(Icon::Check).size(metrics::ICON_SMALL));
            }
            row
        })
        .collect()
}
