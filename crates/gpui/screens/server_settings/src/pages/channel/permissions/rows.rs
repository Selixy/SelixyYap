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
use selixyyap_gpui_kit::{ButtonKind, Glyph, Icon, Scroller, Tooltip, metrics};

use crate::common::{Tri, Ui, button, heading, label, line, note, rule, stack, tri_state};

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
    let name = line().flex_1().child(label(ui, title)).children(lock);
    let current = tri(Overwrites::state(&shown, bit));
    stack()
        .child(line().child(name).child(tri_state(
            ui,
            ("permission", bit as usize),
            current,
            choose,
        )))
        .child(note(ui, about))
        .child(rule())
        .into_any_element()
}

pub(super) fn permission_rows(ui: Ui<'_>, core: &ChannelSettingsScreen, ready: bool) -> AnyElement {
    let mut list = stack().gap(px(metrics::SPACE_SM));
    for (group, bits) in channel_groups(core.kind) {
        list = list.child(heading(ui, tr(group).to_uppercase()));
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
    div()
        .flex()
        .flex_col()
        .flex_1()
        .h_full()
        .min_w_0()
        .min_h_0()
        .gap(px(metrics::SPACE_XS))
        .child(
            Scroller::new("permission-rows")
                .flex_1()
                .min_h_0()
                .child(list),
        )
        .children(remove)
        .into_any_element()
}
