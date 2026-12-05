use gpui::{Context, ElementId, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_chat::ChatContext;
use selixyyap_core::application::Action;
use selixyyap_gpui_kit::{Badge, ListItem, color, metrics, theme};
use selixyyap_look::count_badge;

use super::Switcher;
use crate::common::{Host, clicked, face};

const FACE: f32 = 24.0;

pub(super) fn rows(
    switcher: &Switcher,
    chat: &ChatContext,
    cx: &Context<'_, Host<Switcher>>,
) -> Vec<ListItem> {
    let muted = color(theme(cx).muted);
    switcher
        .places
        .iter()
        .enumerate()
        .map(|(index, found)| {
            let id = found.id.clone();
            let shown = face(
                &found.face,
                ElementId::from(("switcher-face", index)),
                &found.name,
                FACE,
                chat,
                cx,
            );
            let mentions = (found.mentions > 0).then(|| Badge::new(count_badge(found.mentions)));
            let end = div()
                .flex()
                .items_center()
                .gap(px(metrics::SPACE_XS))
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .text_color(muted)
                .child(SharedString::from(found.place.clone()))
                .children(mentions.map(IntoElement::into_any_element));
            ListItem::new(ElementId::from(("switcher-row", index)))
                .leading(shown)
                .label(SharedString::from(found.name.clone()))
                .trailing(end)
                .unread(found.unread)
                .selected(index == switcher.chosen)
                .on_click(clicked(move |_| Some(Action::SwitchTo(id.clone())), cx))
        })
        .collect()
}
