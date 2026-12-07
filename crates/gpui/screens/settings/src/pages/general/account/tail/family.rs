use gpui::{AnyElement, IntoElement, ParentElement, StatefulInteractiveElement};
use selixyyap_core::{i18n::tr, links::FAMILY_CENTER};
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use crate::common::{Ui, control_item, note, page_section};

pub(in super::super) fn family_section(ui: Ui<'_>) -> AnyElement {
    let about = note(ui, tr("settings.account.family_center_about")).into_any_element();
    let chevron = Glyph::new(Icon::ChevronLargeRight)
        .size(metrics::ICON)
        .color(ui.ink(|theme| theme.secondary));
    let link = control_item(
        ui,
        ("family-center", true),
        None,
        tr("settings.account.set_up_family_center"),
        vec![about],
        chevron.into_any_element(),
    )
    .on_click(|_, _, cx| cx.open_url(FAMILY_CENTER));
    page_section(
        ui,
        tr("settings.account.family_center"),
        vec![link.into_any_element()],
    )
}
