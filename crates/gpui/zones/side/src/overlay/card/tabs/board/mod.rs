mod covers;
mod tag;
mod title;

use gpui::{App, Div, ParentElement, Styled, div, px};
use selixyyap_chat::ChatContext;
use selixyyap_core::chat::ProfileWidget;
use selixyyap_gpui_kit::{border_wash_color, color, metrics, theme};

pub use title::widget_title;

use crate::overlay::card::face::Press;

const FEATURED: &str = "Favorite Game";

fn boxed(widget: &ProfileWidget, cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(metrics::SPACE_XS))
        .pt(px(metrics::SPACE_SM))
        .px(px(metrics::SPACE_MD))
        .pb(px(metrics::SPACE_MD))
        .rounded(px(metrics::RADIUS_LG))
        .border_1()
        .border_color(color(theme.border_normal))
        .bg(border_wash_color(metrics::PROFILE_ACTIVITY_WASH, cx))
        .child(
            div()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::TITLE_LINE_HEIGHT))
                .font_weight(gpui::FontWeight::MEDIUM)
                .child(widget_title(&widget.title).to_owned()),
        )
}

pub fn board(
    widgets: &[ProfileWidget],
    chat: &ChatContext,
    (unfolded, unfold): (&[usize], impl Fn(usize) -> Press),
    cx: &App,
) -> Vec<Div> {
    widgets
        .iter()
        .enumerate()
        .filter(|(_, widget)| !widget.games.is_empty())
        .map(|(index, widget)| {
            let body = match widget.title == FEATURED {
                true => covers::featured(&widget.games[0], chat, cx),
                false => {
                    let open = unfolded.contains(&index);
                    covers::grid(&widget.games, (index, open, unfold(index)), chat, cx)
                }
            };
            boxed(widget, cx).child(body)
        })
        .collect()
}
