use gpui::{
    App, InteractiveElement, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px,
};

use super::MenuOverlay;
use crate::{Separator, card_block_color, metrics};

impl RenderOnce for MenuOverlay {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let last = self.items.len().saturating_sub(1);
        let rows = self.items.into_iter().enumerate().map(|(index, item)| {
            let line = (index < last).then(|| {
                Separator::horizontal()
                    .my(px(metrics::SPACE_XS))
                    .mx(px(metrics::SPACE_XXS))
            });
            div().flex().flex_col().child(item).children(line)
        });
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .p(px(metrics::SPACE_XS))
            .rounded(px(metrics::RADIUS_SM))
            .bg(card_block_color())
            .children(rows)
    }
}
