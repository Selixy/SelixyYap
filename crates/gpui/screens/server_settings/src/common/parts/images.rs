use std::sync::Arc;

use gpui::{
    AnyElement, ElementId, IntoElement, ObjectFit, ParentElement, SharedString, Styled,
    StyledImage, div, img, px,
};
use selixyyap_chat::people::Avatar;
use selixyyap_core::chat::Picture;

use crate::common::Ui;

pub(crate) const CARD_ICON: f32 = 36.0;

pub(crate) fn avatar(
    ui: Ui<'_>,
    id: impl Into<ElementId>,
    (url, name): (&str, &str),
    side: f32,
) -> Avatar {
    Avatar::new(id, SharedString::from(name.to_owned()), ui.chat.clone())
        .size(side)
        .picture(Some(url).filter(|url| !url.is_empty()))
}

pub(crate) fn picture(
    ui: Ui<'_>,
    url: Option<&str>,
    (width, height, radius): (f32, f32, f32),
    empty: Option<AnyElement>,
) -> AnyElement {
    let shown = url.and_then(|url| ui.chat.pictures.get(url));
    let frame = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .w(px(width))
        .h(px(height))
        .rounded(px(radius));
    match shown {
        Some(image) => frame
            .child(
                img(image)
                    .size_full()
                    .rounded(px(radius))
                    .object_fit(ObjectFit::Cover),
            )
            .into_any_element(),
        None => frame
            .bg(ui.ink(|theme| theme.sunken))
            .children(empty)
            .into_any_element(),
    }
}

pub(crate) fn picked(
    ui: Ui<'_>,
    new: &Arc<Picture>,
    (width, height, radius): (f32, f32, f32),
) -> AnyElement {
    let key = format!("picked {:p}", Arc::as_ptr(new));
    let store = &ui.screen.local.picked;
    if store.get(&key).is_none() {
        store.insert(&key, new);
    }
    div()
        .flex_none()
        .overflow_hidden()
        .w(px(width))
        .h(px(height))
        .rounded(px(radius))
        .children(store.get(&key).map(|image| {
            img(image)
                .size_full()
                .rounded(px(radius))
                .object_fit(ObjectFit::Cover)
        }))
        .into_any_element()
}
