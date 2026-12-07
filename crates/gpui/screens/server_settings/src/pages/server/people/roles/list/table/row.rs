use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::{
    application::{RoleInput, RoleLock},
    chat::RoleDetail,
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonSize, Glyph, Icon, IconButton, Tooltip, metrics};
use selixyyap_server_settings::{lock_text, role_colour};

use super::{
    drag::{Dragged, HANDLE, drop_target, handle},
    menu::more_button,
};
use crate::common::{Ui, label, line, picture};
use crate::pages::server::people::roles::send_role;

const ROW: f32 = 60.0;
const MARK: f32 = metrics::ICON;
pub(super) const NAME: f32 = 273.0;
pub(super) const MEMBERS: f32 = 112.0;
pub(super) const GROUP: &str = "role-row";

pub(super) fn stopping(
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |event, window, cx| {
        cx.stop_propagation();
        press(event, window, cx);
    }
}

fn mark(ui: Ui<'_>, role: &RoleDetail) -> AnyElement {
    let frame = || {
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(MARK))
    };
    if let Some(url) = role.icon.as_deref() {
        return picture(ui, Some(url), (MARK, MARK, metrics::RADIUS_XS), None);
    }
    if let Some(emoji) = &role.unicode_emoji {
        return frame().child(emoji.clone()).into_any_element();
    }
    let shield = Glyph::new(Icon::RoleShield)
        .size(MARK)
        .color(gpui::rgb(role_colour(role.color)).into());
    frame().child(shield).into_any_element()
}

fn lock_mark(ui: Ui<'_>, index: usize, lock: Option<RoleLock>) -> Option<AnyElement> {
    lock?;
    let glyph = Glyph::new(Icon::Lock)
        .size(metrics::ICON_SMALL)
        .color(ui.ink(|theme| theme.muted));
    Some(
        div()
            .id(("role-lock", index))
            .child(glyph)
            .tooltip(Tooltip::text(lock_text(lock)))
            .into_any_element(),
    )
}

pub(super) fn role_row(
    ui: Ui<'_>,
    role: &RoleDetail,
    lock: Option<RoleLock>,
    (index, movable): (usize, bool),
) -> AnyElement {
    let dragged = movable.then(|| Dragged {
        role: role.id.clone(),
        name: role.name.clone().into(),
    });
    let open = send_role(ui, RoleInput::Open(Some(role.id.clone())));
    let edit_open = send_role(ui, RoleInput::Open(Some(role.id.clone())));
    let (icon, words) = match lock {
        Some(_) => (Icon::Eye, tr("common.view")),
        None => (Icon::Pencil, tr("common.edit")),
    };
    let may_copy = lock.is_none() && role.managed.is_none();
    let edit = IconButton::new(("role-edit", index), icon)
        .secondary()
        .size(ButtonSize::Md)
        .glyph_size(metrics::ICON_MEDIUM)
        .tooltip(words)
        .on_click(stopping(edit_open));
    let secondary = ui.ink(|theme| theme.secondary);
    let count = line()
        .w(px(MEMBERS))
        .flex_none()
        .ml(px(metrics::SPACE_MD))
        .justify_end()
        .gap(px(metrics::SPACE_XXS))
        .child(
            label(ui, role.members.to_string())
                .font_weight(gpui::FontWeight::NORMAL)
                .text_color(secondary),
        )
        .child(
            Glyph::new(Icon::Person)
                .size(metrics::ICON_MEDIUM)
                .color(secondary),
        );
    let name = line()
        .w(px(NAME))
        .flex_shrink()
        .min_w_0()
        .gap(px(metrics::SPACE_XS))
        .child(mark(ui, role))
        .children(lock_mark(ui, index, lock))
        .child(label(ui, role.name.clone()));
    let buttons = line()
        .flex_1()
        .ml(px(metrics::SPACE_MD))
        .justify_end()
        .gap(px(metrics::SPACE_XS))
        .child(edit)
        .child(more_button(ui, &role.id, index, may_copy));
    let hover = ui.ink(|theme| theme.row_hover);
    let row = div()
        .flex()
        .flex_row()
        .items_center()
        .id(("role-row", index))
        .group(GROUP)
        .h(px(ROW))
        .ml(px(-HANDLE))
        .mr(px(-metrics::SPACE_XS))
        .pr(px(metrics::SPACE_XS))
        .gap_0()
        .rounded(px(metrics::RADIUS_XS))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .on_click(open)
        .child(handle(ui, index, dragged))
        .child(name)
        .child(count)
        .child(buttons);
    if movable {
        drop_target(row, ui, index).into_any_element()
    } else {
        row.into_any_element()
    }
}
