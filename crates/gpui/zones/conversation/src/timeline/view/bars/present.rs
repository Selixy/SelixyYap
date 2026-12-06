use gpui::{
    App, BoxShadow, ClickEvent, Context, FontWeight, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement, Styled, Window, black, div, point,
    prelude::FluentBuilder, px,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Button, ButtonSize, Spinner, color, metrics, theme};

use crate::timeline::Timeline;

fn shadow() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: black().opacity(metrics::JUMP_BAR_SHADOW_OPACITY),
        offset: point(px(0.), px(metrics::JUMP_BAR_SHADOW_DROP)),
        blur_radius: px(metrics::JUMP_BAR_SHADOW_BLUR),
        spread_radius: px(0.),
    }]
}

fn back(
    reply: Option<String>,
    cx: &mut Context<'_, Timeline>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |timeline, _, _, cx| {
        cx.stop_propagation();
        let action = match reply.clone() {
            Some(item) => Action::Jump(item),
            None => {
                timeline.to_present = true;
                Action::JumpToPresent
            }
        };
        timeline.session.update(cx, |session, cx| session.dispatch(action, cx));
        cx.notify();
    })
}

pub(in crate::timeline) fn present_bar(
    loading: bool,
    reply: Option<String>,
    cx: &mut Context<'_, Timeline>,
) -> impl IntoElement + use<> {
    let theme = theme(cx);
    let (says, button) = match reply {
        Some(_) => (
            tr("timeline.view.you_are_viewing_a_reply"),
            tr("timeline.view.jump_to_original_message"),
        ),
        None => (
            tr("timeline.view.you_re_viewing_older_messages"),
            tr("timeline.view.jump_to_present"),
        ),
    };
    let label = div()
        .pl(px(metrics::SPACE_XXS))
        .pr(px(metrics::SPACE_SM))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .child(says);
    let bar = div()
        .id("present-bar")
        .occlude()
        .cursor_pointer()
        .flex()
        .items_center()
        .min_w(px(metrics::JUMP_BAR_MIN_WIDTH))
        .min_h(px(metrics::JUMP_BAR_MIN_HEIGHT))
        .px(px(metrics::SPACE_SM))
        .py(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_LG))
        .border_1()
        .border_color(color(theme.border_normal))
        .bg(color(theme.surface_highest))
        .shadow(shadow())
        .text_color(color(theme.text))
        .on_click(back(reply.clone(), cx))
        .child(label)
        .map(|bar| {
            if loading {
                bar.child(Spinner::new("present-bar-wait").color(color(theme.on_accent)))
            } else {
                bar.child(
                    Button::new("jump-to-present", button)
                        .size(ButtonSize::Sm)
                        .on_click(back(reply, cx)),
                )
            }
        });
    div()
        .absolute()
        .bottom(px(metrics::JUMP_BAR_BOTTOM))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(bar)
}
