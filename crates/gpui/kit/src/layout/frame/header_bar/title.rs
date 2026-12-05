use gpui::{
    AnyElement, App, Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px,
};

use crate::{color, metrics, theme};

const DOT: f32 = 4.0;

pub(super) fn title_block(
    title: Option<AnyElement>,
    (subtitle, undivided, controls): (Option<AnyElement>, bool, bool),
    cx: &App,
) -> Div {
    let (muted, faint) = (color(theme(cx).muted), color(theme(cx).faint));
    let divided = title.is_some() && subtitle.is_some() && !undivided;
    div()
        .flex()
        .items_center()
        .flex_1()
        .min_w_0()
        .gap(px(metrics::SPACE_XS))
        .when_some(title, |block, title| {
            block.child(
                div()
                    .flex_shrink()
                    .min_w_0()
                    .truncate()
                    .line_height(px(metrics::ICON_MEDIUM))
                    .font_weight(FontWeight::MEDIUM)
                    .child(title),
            )
        })
        .when(divided, |block| {
            block.child(
                div()
                    .flex_none()
                    .size(px(DOT))
                    .mx(px(metrics::SPACE_XXS))
                    .rounded_full()
                    .bg(faint),
            )
        })
        .when_some(subtitle, |block, subtitle| {
            block.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .when(controls, |slot| slot.overflow_hidden())
                    .when(!controls, |slot| slot.truncate())
                    .when(undivided, |status| status.ml(px(metrics::SPACE_SM)))
                    .text_size(px(metrics::SMALL_TEXT_SIZE))
                    .text_color(muted)
                    .child(subtitle),
            )
        })
}
