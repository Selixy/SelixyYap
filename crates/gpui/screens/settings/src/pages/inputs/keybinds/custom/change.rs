use gpui::{App, ClickEvent, Window};
use selixyyap_settings::BindingChange;

use super::capture::cancel;
use crate::common::Ui;

pub(super) fn change(
    ui: Ui<'_>,
    change: BindingChange,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    ui.handle.modify(move |layout, root, cx| {
        if matches!(change, BindingChange::Remove(_)) {
            cancel(cx);
        }
        if change.clone().apply(&mut layout.keybinds) {
            selixyyap_layout::store(root, "keybinds", &layout.keybinds);
        }
    })
}
