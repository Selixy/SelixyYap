use gpui::{AnyElement, ElementId, IntoElement, ParentElement, Styled, px};
use selixyyap_core::{
    application::Action,
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{ButtonKind, metrics};

use crate::common::{Ui, button, line, note};

pub(crate) struct Pager {
    pub id: &'static str,
    pub words: &'static str,
    pub at: usize,
    pub pages: usize,
    pub more: bool,
}

pub(crate) fn pager(ui: Ui<'_>, pager: Pager, go: fn(usize) -> Action) -> AnyElement {
    let Pager {
        id,
        words,
        at,
        pages,
        more,
    } = pager;
    let previous = (at > 0).then(|| ui.handle.send(move || go(at - 1)));
    let next = (more && at + 1 < pages).then(|| ui.handle.send(move || go(at + 1)));
    line()
        .w_auto()
        .flex_none()
        .gap(px(metrics::SPACE_XS))
        .child(button(
            (ElementId::from(id), "previous"),
            tr("server_settings.moderation.previous"),
            ButtonKind::Secondary,
            previous,
        ))
        .child(note(ui, fill(tr(words), &[&(at + 1), &pages])))
        .child(button(
            (ElementId::from(id), "next"),
            tr("common.next"),
            ButtonKind::Secondary,
            next,
        ))
        .into_any_element()
}
