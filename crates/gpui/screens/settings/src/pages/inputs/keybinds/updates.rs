use gpui::AnyElement;
use selixyyap_core::i18n::tr;

use crate::common::{Toggle, Ui, page_section};

pub(super) fn updates_section(ui: Ui<'_>) -> AnyElement {
    let session = ui.handle.session();
    let on = session
        .read(ui.cx)
        .layout()
        .prefs
        .check_for_updates
        .unwrap_or(true);
    let row = Toggle::new(tr("settings.about.check_for_updates"), on)
        .about(tr("settings.about.checks_for_new_versions_every_6_hours"))
        .row(
            ui,
            "toggle-check-for-updates",
            Some(ui.handle.store("check_for_updates", !on, |layout, _| {
                let on = layout.prefs.check_for_updates.unwrap_or(true);
                layout.prefs.check_for_updates = Some(!on);
            })),
        );
    page_section(ui, tr("settings.updates.updates"), vec![row])
}
