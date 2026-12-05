use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    px,
};
use selixyyap_core::{
    application::{Action, BanInput},
    chat::RoleMember,
};
use selixyyap_gpui_kit::metrics;

use crate::common::{Ui, avatar, label, line, note, stack};

const BAN_ROW: f32 = 60.0;

pub(super) fn ban_row(ui: Ui<'_>, index: usize, user: &RoleMember) -> AnyElement {
    let hover = ui.ink(|theme| theme.row_hover);
    let id = user.id.clone();
    let press = ui
        .handle
        .send(move || Action::Bans(BanInput::Open(id.clone())));
    let mut names = stack()
        .flex_1()
        .min_w_0()
        .gap(px(2.0))
        .child(label(ui, user.name.clone()));
    if let Some(username) = &user.username {
        names = names.child(note(ui, username.clone()).truncate());
    }
    line()
        .id(("ban", index))
        .h(px(BAN_ROW))
        .pl(px(metrics::SPACE_XS))
        .pr(px(metrics::SPACE_SM))
        .gap(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_XS))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .on_click(press)
        .child(avatar(
            ui,
            ("ban-face", index),
            (&user.avatar, &user.name),
            metrics::AVATAR,
        ))
        .child(names)
        .into_any_element()
}
