use gpui::{
    AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use selixyyap_core::{i18n::tr, voice::Command};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, color, metrics, theme};

use super::{content::Face, parts::chip, place::Placed};
use crate::{
    common::command,
    panels::{Panel, toggle_panel},
    screen::stage::CallStage,
};

const RING: f32 = 2.0;

fn stop(cx: &mut Context<'_, CallStage>) -> AnyElement {
    IconButton::new("call-stop-watching", Icon::X)
        .size(ButtonSize::Sm)
        .tooltip(tr("common.stop_watching"))
        .on_click(cx.listener(|stage, _, _, cx| {
            cx.stop_propagation();
            command(&stage.session, Command::StopWatching, cx);
        }))
        .into_any_element()
}

fn menu(
    stage: &mut CallStage,
    user: &str,
    event: &MouseDownEvent,
    (window, cx): (&mut Window, &mut Context<'_, CallStage>),
) {
    let session = stage.session.clone();
    let Some(room) = session.read(cx).state().voice.room.clone() else {
        return;
    };
    let panel = Panel::Person {
        room,
        user: user.to_owned(),
    };
    toggle_panel(stage, &session, (panel, event.position), window, cx);
}

pub(super) fn tile(placed: &Placed, mut face: Face, cx: &mut Context<'_, CallStage>) -> AnyElement {
    let rect = placed.rect;
    let colors = theme(cx);
    let live = face.live.then(|| color(colors.danger));
    let label = chip(face.marks, &face.name, live);
    if face.watching {
        face.corners.push(stop(cx));
    }
    let ring = div()
        .absolute()
        .inset_0()
        .rounded(px(metrics::RADIUS_SM))
        .border(px(RING))
        .border_color(color(colors.live));
    let (place, watch) = (placed.place, face.watch);
    let press = cx.listener(move |stage, _: &ClickEvent, _, cx| match &watch {
        Some(user) => command(&stage.session, Command::Watch(user.clone()), cx),
        None => stage.toggle_focus(place, cx),
    });
    let user = face.user;
    div()
        .id(("call-tile", place))
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.width))
        .h(px(rect.height))
        .overflow_hidden()
        .rounded(px(metrics::RADIUS_SM))
        .bg(face.ground)
        .cursor_pointer()
        .child(face.content)
        .when(face.ring, |tile| tile.child(ring))
        .child(
            div()
                .absolute()
                .left(px(metrics::SPACE_XS))
                .right(px(metrics::SPACE_XS))
                .bottom(px(metrics::SPACE_XS))
                .flex()
                .child(label),
        )
        .child(
            div()
                .absolute()
                .top(px(metrics::SPACE_XS))
                .right(px(metrics::SPACE_XS))
                .flex()
                .gap(px(metrics::SPACE_XXS))
                .children(face.corners),
        )
        .on_click(press)
        .when_some(user, |tile, user| {
            tile.on_mouse_down(
                MouseButton::Right,
                cx.listener(move |stage, event: &MouseDownEvent, window, cx| {
                    menu(stage, &user, event, (window, cx));
                }),
            )
        })
        .into_any_element()
}
