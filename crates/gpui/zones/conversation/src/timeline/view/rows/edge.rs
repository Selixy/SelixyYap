use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Icon, Spinner, color, metrics, theme};

use super::{Scene, start};
use crate::{
    conversation::common::sends,
    timeline::model::{EDGE_HEIGHT, Edge},
};

fn line() -> gpui::Div {
    div()
        .flex()
        .w_full()
        .h(px(EDGE_HEIGHT))
        .items_center()
        .justify_center()
        .gap(px(metrics::SPACE_XS))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
}

fn load(failed: bool, newer: bool, scene: &Scene) -> Button {
    let label = match (failed, newer) {
        (true, false) => tr("timeline.view.couldn_t_load_earlier_messages_retry"),
        (true, true) => tr("timeline.view.couldn_t_load_newer_messages_retry"),
        (false, false) => tr("timeline.view.earlier_messages"),
        (false, true) => tr("timeline.view.newer_messages"),
    };
    let icon = if failed {
        Icon::TriangleAlert
    } else {
        Icon::History
    };
    let id = if newer { "load-later" } else { "load-earlier" };
    Button::new(id, label)
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Sm)
        .icon(icon)
        .on_click(sends(&scene.session, move || {
            if newer {
                Action::Later
            } else {
                Action::Earlier
            }
        }))
}

pub(super) fn edge(edge: Edge, newer: bool, scene: &Scene, cx: &App) -> AnyElement {
    match edge {
        Edge::Start => start(scene, false, cx),
        Edge::Loading => {
            let words = if newer {
                tr("timeline.view.loading_newer_messages")
            } else {
                tr("timeline.view.loading_earlier_messages")
            };
            line()
                .text_color(color(theme(cx).muted))
                .child(Spinner::new("history-loading"))
                .child(words)
                .into_any_element()
        }
        Edge::Failed => line().child(load(true, newer, scene)).into_any_element(),
        Edge::More => line().child(load(false, newer, scene)).into_any_element(),
    }
}
