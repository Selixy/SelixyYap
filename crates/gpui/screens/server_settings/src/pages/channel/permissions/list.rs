use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, ChannelInput, ChannelSettingsScreen},
    i18n::tr,
    links::PERMISSIONS_HELP,
};
use selixyyap_gpui_kit::{Glyph, Icon, IconButton, ListItem, metrics};
use selixyyap_server_settings::role_colour;

use crate::common::{Ui, line, note, rule, stack, web_linked_note};

const DOT: f32 = 10.0;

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

fn help(ui: Ui<'_>) -> Div {
    let words = tr("server_settings.list.need_help_with_permissions");
    web_linked_note(
        ui,
        "permissions-help",
        (words.into(), words),
        PERMISSIONS_HELP,
    )
}

pub(super) fn overwrite_list(ui: Ui<'_>, core: &ChannelSettingsScreen, ready: bool) -> AnyElement {
    let page = &core.permissions;
    let roles = ui.app.server_roles(&core.room);
    let add = IconButton::new("overwrite-add", Icon::CirclePlus)
        .glyph_size(metrics::ICON_SMALL)
        .tooltip(tr("channel_settings.add_a_role_or_member"))
        .disabled(!ready)
        .on_click(
            ui.handle
                .send(|| Action::ChannelSettings(ChannelInput::Adding(true))),
        );
    let head = line()
        .justify_between()
        .child(note(ui, tr("channel_settings.roles_members")).font_weight(FontWeight::MEDIUM))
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
        let leading =
            (!page.is_everyone(&overwrite)).then(|| mark(ui, overwrite.member, colour));
        let id = overwrite.id.clone();
        let press = ui
            .handle
            .send(move || Action::ChannelSettings(ChannelInput::Select(id.clone())));
        let mut item = ListItem::new(("overwrite", index));
        if let Some(leading) = leading {
            item = item.leading(leading);
        }
        rows = rows.child(
            item.label(div().truncate().child(name))
                .selected(overwrite.id == page.selected)
                .on_click(press),
        );
    }
    stack()
        .w(px(metrics::PERMISSION_SIDE_WIDTH))
        .flex_none()
        .child(head)
        .child(rows)
        .child(
            stack()
                .gap_0()
                .child(
                    div()
                        .px(px(metrics::SPACE_XS))
                        .pt(px(metrics::SPACE_SM))
                        .pb(px(metrics::PERMISSION_HELP_GAP))
                        .child(rule()),
                )
                .child(help(ui).pr(px(metrics::SPACE_MD))),
        )
        .into_any_element()
}
