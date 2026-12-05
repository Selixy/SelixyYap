// Le dessin de la ligne : filet en haut, fond arrondi au survol, actions rondes à droite.

use gpui::{
    App, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

use super::ListRow;
use crate::{border_subtle, color, metrics, theme};

impl RenderOnce for ListRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = theme(cx);
        let hover = color(theme.row_hover);
        let texts = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .truncate()
                    .text_size(px(metrics::TEXT_SIZE))
                    .line_height(px(metrics::ICON_MEDIUM))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color(theme.text))
                    .children(self.label),
            )
            .children(self.sublabel.map(|sublabel| {
                div()
                    .truncate()
                    .text_size(px(metrics::SMALL_TEXT_SIZE))
                    .line_height(px(metrics::SMALL_LINE_HEIGHT))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(color(theme.secondary))
                    .child(sublabel)
            }));
        let divider = div()
            .flex_none()
            .h(px(metrics::BORDER))
            .ml(px(metrics::LIST_DIVIDER_INSET))
            .mr(px(metrics::LIST_ROW_PADDING))
            .bg(color(border_subtle(cx)));
        let row = div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(metrics::SPACE_SM))
            .h(px(metrics::LIST_ROW_HEIGHT))
            .px(px(metrics::LIST_ROW_PADDING))
            .when(self.click.is_some(), |row| row.cursor_pointer())
            .hover(move |style| style.bg(hover).rounded(px(metrics::RADIUS_SM)))
            .children(self.leading)
            .child(texts)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(metrics::LIST_ROW_ACTION_GAP))
                    .children(self.actions),
            )
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            });
        div()
            .flex()
            .flex_col()
            .flex_none()
            .child(divider)
            .child(row)
    }
}
