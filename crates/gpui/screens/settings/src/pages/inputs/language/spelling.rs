use gpui::AnyElement;
use selixyyap_core::i18n::tr;

use crate::common::{Toggle, Ui};

pub(super) fn spelling(ui: Ui<'_>) -> AnyElement {
    let on = ui
        .handle
        .session()
        .read(ui.cx)
        .layout()
        .prefs
        .spellcheck
        .unwrap_or(true);
    let flip = ui.handle.store("spellcheck", !on, move |layout, _| {
        layout.prefs.spellcheck = Some(!on);
        layout.prefs.apply_spelling();
    });
    Toggle::new(tr("settings.messages.check_spelling"), on).row(ui, "toggle-spellcheck", Some(flip))
}
