use std::{f32::consts::TAU, time::Duration};

use gpui::{
    Animation, AnimationExt, AnyElement, App, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Styled, div, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, UPDATE_ICON, metrics, rgb_color};

use crate::system::{Shown, updates};

const BOUNCE: Duration = Duration::from_secs(2);

fn lifted(done: f32) -> f32 {
    -metrics::UPDATE_ICON_BOUNCE * f32::midpoint(1.0, (done * TAU).cos())
}

fn place(button: IconButton) -> gpui::Div {
    div()
        .relative()
        .flex()
        .flex_none()
        .px(px(metrics::SPACE_XXS))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(button)
}

pub(in crate::window::frame::title) fn update_button(cx: &App) -> Option<AnyElement> {
    let updates = updates(cx)?;
    let shown = updates.read(cx).shown()?;
    let button = IconButton::new("title-update", Icon::Download)
        .size(ButtonSize::Xs)
        .plain()
        .ink(rgb_color(UPDATE_ICON));
    Some(match shown {
        Shown::Downloading => {
            let button = button
                .disabled(true)
                .tooltip(tr("window_bar.downloading_update"));
            place(button)
                .with_animation(
                    "title-update-bounce",
                    Animation::new(BOUNCE).repeat(),
                    |button, done| button.top(px(lifted(done))),
                )
                .into_any_element()
        }
        Shown::Ready => place(button.tooltip(tr("window_bar.update_ready")).on_click(
            move |_, window, cx| {
                updates.update(cx, |updates, cx| updates.clicked(window, cx));
            },
        ))
        .into_any_element(),
    })
}
