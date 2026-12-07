use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use selixyyap_core::{
    application::{
        Action, ChannelInput, ChannelSettingsScreen, OverwriteState, Overwrites, channel_groups,
        channel_permission,
    },
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{ButtonKind, Glyph, Icon, Tooltip, metrics};

use crate::common::{Tri, Ui, button, label, line, note, rule, section_title, stack, tri_state};

fn state(tri: Tri) -> OverwriteState {
    match tri {
        Tri::Deny => OverwriteState::Deny,
        Tri::Pass => OverwriteState::Neutral,
        Tri::Allow => OverwriteState::Allow,
    }
}

fn tri(state: OverwriteState) -> Tri {
    match state {
        OverwriteState::Deny => Tri::Deny,
        OverwriteState::Neutral => Tri::Pass,
        OverwriteState::Allow => Tri::Allow,
    }
}

fn permission_row(ui: Ui<'_>, bit: u32, core: &ChannelSettingsScreen, ready: bool) -> AnyElement {
    let shown = core.permissions.shown();
    let everyone = core.permissions.is_everyone(&shown);
    let (title, about) = channel_permission(bit, core.kind, everyone);
    let (title, about) = (tr(title), tr(about));
    let locked = ui.app.overwrite_rules(&core.room).locked(bit);
    let choose = (ready && !locked).then(|| {
        move |choice: Tri| {
            let input = ChannelInput::Set(bit, state(choice));
            ui.handle
                .send(move || Action::ChannelSettings(input.clone()))
        }
    });
    let lock = locked.then(|| {
        div()
            .id(("permission-lock", bit as usize))
            .child(
                Glyph::new(Icon::Lock)
                    .size(metrics::ICON_SMALL)
                    .color(ui.ink(|theme| theme.muted)),
            )
            .tooltip(Tooltip::text(tr(
                "common.you_cannot_modify_this_permission_becaus",
            )))
    });
    let name = line().child(label(ui, title)).children(lock);
    let current = tri(Overwrites::state(&shown, bit));
    let words = stack()
        .flex_1()
        .min_w_0()
        .gap(px(metrics::SPACE_XXS))
        .child(name)
        .child(note(ui, about));
    let choice = tri_state(ui, ("permission", bit as usize), current, choose);
    stack()
        .gap(px(metrics::SPACE_LG))
        .child(
            line()
                .items_start()
                .gap(px(metrics::SPACE_LG))
                .child(words)
                .child(choice),
        )
        .child(rule())
        .into_any_element()
}

pub(super) fn permission_rows(ui: Ui<'_>, core: &ChannelSettingsScreen, ready: bool) -> AnyElement {
    let mut list = stack().gap(px(metrics::SPACE_LG));
    for (group, bits) in channel_groups(core.kind) {
        list = list.child(section_title(ui, tr(group)));
        for &bit in *bits {
            list = list.child(permission_row(ui, bit, core, ready));
        }
    }
    let shown = core.permissions.shown();
    let remove = (!core.permissions.is_everyone(&shown)).then(|| {
        button(
            "channel-remove",
            fill(
                tr("common.remove_2"),
                &[&ui.app.overwrite_name(&core.room, &shown)],
            ),
            ButtonKind::Danger,
            ready.then(|| {
                ui.handle
                    .send(|| Action::ChannelSettings(ChannelInput::Remove))
            }),
        )
    });
    stack()
        .flex_1()
        .min_w_0()
        .pr(px(metrics::PERMISSION_END))
        .child(list)
        .children(remove)
        .into_any_element()
}
