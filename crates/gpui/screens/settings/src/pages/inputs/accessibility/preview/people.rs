use gpui::{AnyElement, IntoElement};
use selixyyap_chat::people::{Avatar, Name, Status};
use selixyyap_core::selixyyap_discord::ready::default_avatar;
use selixyyap_gpui_kit::metrics;

use crate::common::Ui;

const STACK: [(u64, Status); 3] = [(2, Status::Idle), (3, Status::Busy), (4, Status::Online)];

fn display_name(ui: Ui<'_>) -> String {
    let state = ui.handle.session().read(ui.cx).state();
    state
        .account_name
        .clone()
        .or_else(|| state.account_username.clone())
        .unwrap_or_default()
}

pub(super) fn account_name(ui: Ui<'_>, id: &'static str) -> AnyElement {
    let style = ui
        .handle
        .session()
        .read(ui.cx)
        .state()
        .account_style()
        .copied();
    Name::new(id, display_name(ui), ui.chat.clone())
        .style(style)
        .effect(true)
        .into_any_element()
}

pub(super) fn account_face(ui: Ui<'_>, id: &'static str) -> AnyElement {
    let state = ui.handle.session().read(ui.cx).state();
    Avatar::new(id, display_name(ui), ui.chat.clone())
        .picture(state.account_avatar.as_deref())
        .decoration(
            state
                .cosmetics
                .decoration(state.account_decoration.as_deref()),
        )
        .moving(state.cosmetics.moving)
        .ground(ui.ink(|theme| theme.panel))
        .into_any_element()
}

pub(super) fn stack(ui: Ui<'_>) -> [AnyElement; 3] {
    STACK.map(|(index, status)| {
        Avatar::new(("preview-stack", index as usize), "", ui.chat.clone())
            .size(metrics::PREVIEW_AVATAR)
            .picture(Some(&default_avatar(index)))
            .status(Some(status))
            .ground(ui.ink(|theme| theme.panel))
            .into_any_element()
    })
}
