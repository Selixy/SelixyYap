use gpui::{Context, Div, ParentElement, Styled, div, px};

use crate::{Glyph, Icon, TextInput, color, metrics, theme};

impl TextInput {
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
}

pub(super) fn lead(input: &TextInput, cx: &Context<'_, TextInput>) -> Option<Div> {
    let ink = color(theme(cx).text);
    let side = if input.small {
        metrics::SEARCH_ICON_BOX_SMALL
    } else {
        metrics::SEARCH_ICON_BOX
    };
    input.leading.map(|icon| {
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(side))
            .child(Glyph::new(icon).size(metrics::ICON_SMALL).color(ink))
    })
}
