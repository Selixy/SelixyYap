use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use selixyyap_gpui_kit::{color, metrics, theme};

use super::tile::tile;
use crate::composer::files::Files;

impl Render for Files {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        if self.staged.is_empty() {
            return div();
        }
        let tiles = self
            .staged
            .iter()
            .enumerate()
            .map(|(index, file)| tile(self, index, file, cx))
            .collect::<Vec<_>>();
        let row = div()
            .id("upload-tray")
            .flex()
            .w_full()
            .gap(px(metrics::SPACE_SM))
            .p(px(metrics::SPACE_SM))
            .overflow_x_scroll()
            .children(tiles);
        div()
            .w_full()
            .border_b_1()
            .border_color(color(theme(cx).line))
            .child(row)
    }
}
