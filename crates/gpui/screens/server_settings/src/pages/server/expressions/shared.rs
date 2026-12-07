use std::sync::Arc;

use gpui::{
    AnyElement, Corners, ElementId, IntoElement, ObjectFit, ParentElement, RenderImage, Styled,
    div, px,
};
use selixyyap_core::{
    chat::Picture,
    i18n::{tr, trn},
};
use selixyyap_gpui_kit::{Motion, animated, metrics};

use crate::common::Ui;

pub(super) fn slots(free: usize) -> String {
    match free {
        0 => tr("server_settings.expressions.no_slots_available").to_owned(),
        free => trn("{n} slot available", "{n} slots available", free),
    }
}

pub(super) fn stage(ui: Ui<'_>, height: f32, content: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(metrics::SPACE_LG))
        .w_full()
        .h(px(height))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ui.ink(|theme| theme.sunken))
        .child(content)
        .into_any_element()
}

pub(super) fn shown(id: impl Into<ElementId>, image: Arc<RenderImage>, side: f32) -> AnyElement {
    div()
        .flex_none()
        .size(px(side))
        .child(animated(
            id,
            Motion::Media,
            image,
            ObjectFit::Contain,
            Corners::default(),
        ))
        .into_any_element()
}

pub(super) fn preview(ui: Ui<'_>, picture: &Arc<Picture>, side: f32) -> AnyElement {
    let key = format!("preview {:p}", Arc::as_ptr(picture));
    let store = &ui.screen.local.picked;
    if store.get(&key).is_none() {
        store.insert(&key, picture);
    }
    match store.get(&key) {
        Some(image) => shown(("preview", side as u32), image, side),
        None => div().flex_none().size(px(side)).into_any_element(),
    }
}
