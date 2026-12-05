use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::metrics;

use super::{
    data::{CHAT, DRAG, LIST, MESSAGES, MISC, NAVIGATION, VOICE},
    group::{Group, group_view},
};
use crate::common::{Ui, page_section};

const GROUPS: [&Group; 7] = [&LIST, &MESSAGES, &NAVIGATION, &DRAG, &CHAT, &VOICE, &MISC];

pub(crate) fn default_section(ui: Ui<'_>) -> AnyElement {
    let groups = GROUPS.iter().map(|group| group_view(ui, group));
    let column = div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(metrics::SHORTCUT_GROUP_GAP))
        .children(groups)
        .into_any_element();
    page_section(
        ui,
        tr("settings.default_keybinds.default_keybinds"),
        vec![column],
    )
}
