use gpui::{AnyElement, SharedString};
use selixyyap_core::application::Action;
use selixyyap_gpui_screens_common::phrase_link;
pub(crate) use selixyyap_gpui_screens_common::{web_linked, web_linked_note};

use crate::common::Ui;

pub(crate) fn linked(
    ui: Ui<'_>,
    id: &'static str,
    words: (SharedString, &str),
    go: fn() -> Action,
) -> AnyElement {
    let screen = ui.handle.screen();
    phrase_link(ui, id, words, move |cx| {
        let _ = screen.update(cx, |screen, cx| screen.dispatch(go(), cx));
    })
}
