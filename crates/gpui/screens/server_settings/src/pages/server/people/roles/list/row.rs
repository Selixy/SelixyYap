use gpui::{
    AnyElement, App, ClickEvent, Div, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::{
    application::{RoleInput, RoleLock},
    chat::{RoleDetail, RoleManager},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonSize, Glyph, Icon, IconButton, Tooltip, metrics};
use selixyyap_server_settings::{lock_text, role_colour};

use super::{
    drag::{Dragged, drop_target, handle},
    menu::more_button,
};
use crate::common::{Ui, label, line, picture};
use crate::pages::server::people::roles::send_role;

const ROW: f32 = 52.0;
const MARK: f32 = 20.0;
const DOT: f32 = 14.0;
const MEMBERS: f32 = 80.0;

#[derive(Clone, Copy)]
pub(super) struct Place {
    pub index: usize,
    pub count: usize,
    pub first_movable: usize,
}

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
    let dot = div()
        .size(px(DOT))
        .rounded(px(DOT))
        .bg(gpui::rgb(role_colour(role.color)));
    frame().child(dot).into_any_element()
}

fn badge(ui: Ui<'_>, role: &RoleDetail) -> Option<Div> {
    let words = match role.managed.as_ref()? {
        RoleManager::Bot => tr("server_settings.list.bot"),
        RoleManager::Booster => tr("server_settings.list.booster"),
        RoleManager::Integration => tr("server_settings.list.integration"),
    };
    Some(
        div()
            .flex_none()
            .px(px(metrics::SPACE_XXS))
            .rounded(px(metrics::RADIUS_XS))
            .bg(ui.ink(|theme| theme.accent))
            .text_color(ui.ink(|theme| theme.on_accent))
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .child(words),
    )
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
    (place, movable): (Place, bool),
) -> AnyElement {
    let index = place.index;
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
    let edit = IconButton::new(("role-edit", index), icon)
        .size(ButtonSize::Sm)
        .tooltip(words)
        .on_click(stopping(edit_open));
    let count = line()
        .w(px(MEMBERS))
        .flex_none()
        .gap(px(metrics::SPACE_XXS))
        .child(label(ui, role.members.to_string()))
        .child(
            Glyph::new(Icon::User)
                .size(metrics::ICON_SMALL)
                .color(ui.ink(|theme| theme.secondary)),
        );
    let name = line()
        .flex_1()
        .min_w_0()
        .child(label(ui, role.name.clone()))
        .children(badge(ui, role));
    let may_copy = lock.is_none() && role.managed.is_none();
    let hover = ui.ink(|theme| theme.row_hover);
    let row = line()
        .id(("role-row", index))
        .h(px(ROW))
        .px(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_XS))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .on_click(open)
        .child(handle(ui, index, dragged))
        .child(mark(ui, role))
        .children(lock_mark(ui, index, lock))
        .child(name)
        .child(count)
        .child(edit)
        .child(more_button(ui, &role.id, place, (movable, may_copy)));
    if movable {
        drop_target(row, ui, index).into_any_element()
    } else {
        row.into_any_element()
    }
}
