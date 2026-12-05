use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, ChannelInput, ChannelSettingsScreen},
    i18n::tr,
};
use selixyyap_gpui_kit::{Glyph, Icon, IconButton, ListItem, Scroller, metrics};
use selixyyap_server_settings::role_colour;

use crate::common::{Ui, heading, line, stack};

const DOT: f32 = 10.0;
const WIDTH: f32 = 180.0;

fn mark(ui: Ui<'_>, member: bool, colour: Option<u32>) -> AnyElement {
    if member {
        return Glyph::new(Icon::User)
            .size(metrics::ICON_SMALL)
            .color(ui.ink(|theme| theme.muted))
            .into_any_element();
    }
    div()
        .flex_none()
        .size(px(DOT))
        .rounded(px(DOT))
        .bg(gpui::rgb(role_colour(colour.unwrap_or(0))))
        .into_any_element()
}

pub(super) fn overwrite_list(ui: Ui<'_>, core: &ChannelSettingsScreen, ready: bool) -> AnyElement {
    let page = &core.permissions;
    let roles = ui.app.server_roles(&core.room);
    let add = IconButton::new("overwrite-add", Icon::CirclePlus)
        .tooltip(tr("channel_settings.add_a_role_or_member"))
        .disabled(!ready)
        .on_click(
            ui.handle
                .send(|| Action::ChannelSettings(ChannelInput::Adding(true))),
        );
    let head = line()
        .justify_between()
        .child(heading(ui, tr("channel_settings.roles_members")))
        .child(add);
    let mut rows = stack().gap(px(metrics::SPACE_XXS));
    for (index, overwrite) in ui.app.listed_overwrites().into_iter().enumerate() {
        let name = ui.app.overwrite_name(&core.room, &overwrite);
        let colour = if page.is_everyone(&overwrite) {
            None
        } else {
            roles
                .iter()
                .find(|role| role.id == overwrite.id)
                .and_then(|role| role.color)
        };
        let id = overwrite.id.clone();
        let press = ui
            .handle
            .send(move || Action::ChannelSettings(ChannelInput::Select(id.clone())));
        rows = rows.child(
            ListItem::new(("overwrite", index))
                .leading(mark(ui, overwrite.member, colour))
                .label(div().truncate().child(name))
                .selected(overwrite.id == page.selected)
                .on_click(press),
        );
    }
    stack()
        .w(px(WIDTH))
        .flex_none()
        .h_full()
        .child(head)
        .child(
            Scroller::new("overwrite-rows")
                .flex_1()
                .min_h_0()
                .child(rows),
        )
        .into_any_element()
}
