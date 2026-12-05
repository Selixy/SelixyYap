use gpui::{
    AnyElement, ElementId, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div,
};
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use super::{Dropdown, MenuHost, Pick};
use crate::{controls::boxed_with, ui::Ui};

pub fn select<S: MenuHost + 'static>(
    ui: Ui<'_, S>,
    id: impl Into<ElementId>,
    shown: impl Into<SharedString>,
    picks: Vec<Pick>,
) -> AnyElement {
    select_with(ui, id, None, shown, None, picks)
}

pub fn select_with<S: MenuHost + 'static>(
    ui: Ui<'_, S>,
    id: impl Into<ElementId>,
    leading: Option<AnyElement>,
    shown: impl Into<SharedString>,
    trailing: Option<SharedString>,
    picks: Vec<Pick>,
) -> AnyElement {
    let enabled = !picks.is_empty();
    let open = ui.handle.act(move |screen, event, _| {
        screen.open_menu(Dropdown::new(event.position(), picks.clone()));
    });
    let face = boxed_with(ui, leading, shown, trailing).child(
        Glyph::new(Icon::ChevronDown)
            .size(metrics::ICON_SMALL)
            .color(ui.ink(|theme| theme.secondary)),
    );
    let part = div().id(id).w_full().child(face);
    if enabled {
        part.cursor_pointer().on_click(open).into_any_element()
    } else {
        part.opacity(metrics::DISABLED_OPACITY).into_any_element()
    }
}
