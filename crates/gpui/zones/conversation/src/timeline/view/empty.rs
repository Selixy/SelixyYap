use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Button, ButtonSize, Spinner, color, metrics, theme};

use super::rows::{Scene, start};
use crate::conversation::common::sends;

fn centered() -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .items_center()
        .justify_center()
        .gap(px(metrics::SPACE_SM))
        .p(px(metrics::SPACE_MD))
}

fn failed(scene: &Scene, room: String, failure: String, cx: &App) -> AnyElement {
    let retry = Button::new("retry-room", tr("message.retry"))
        .size(ButtonSize::Sm)
        .on_click(sends(&scene.session, move || {
            Action::SelectRoom(room.clone())
        }));
    centered()
        .text_color(color(theme(cx).danger))
        .child(failure)
        .child(retry)
        .into_any_element()
}

pub(super) fn empty(scene: &Scene, cx: &App) -> AnyElement {
    let marks = &scene.marks;
    let Some(room) = marks.room.clone() else {
        return div().into_any_element();
    };
    if marks.ready {
        return div()
            .flex()
            .flex_col()
            .flex_1()
            .justify_end()
            .child(start(scene, true, cx))
            .into_any_element();
    }
    if let Some(failure) = marks.failure.clone() {
        return failed(scene, room, failure, cx);
    }
    centered()
        .text_color(color(theme(cx).muted))
        .child(Spinner::new("room-loading"))
        .child(tr("timeline.view.loading_conversation"))
        .into_any_element()
}
