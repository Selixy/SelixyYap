use gpui::AnyElement;
use selixyyap_core::i18n::tr;

use crate::common::{Toggle, Ui};

pub(crate) fn message_toggles(ui: Ui<'_>) -> Vec<AnyElement> {
    let session = ui.handle.session();
    let prefs = &session.read(ui.cx).layout().prefs;
    let previews = prefs.link_previews.unwrap_or(true);
    let reactions = prefs.show_reactions.unwrap_or(true);
    vec![
        Toggle::new(
            tr("settings.messages.show_embeds_and_link_previews"),
            previews,
        )
        .row(
            ui,
            "toggle-link-previews",
            Some(ui.handle.store("link_previews", !previews, |layout, _| {
                let cur = layout.prefs.link_previews.unwrap_or(true);
                layout.prefs.link_previews = Some(!cur);
            })),
        ),
        Toggle::new(tr("settings.messages.show_emoji_reactions"), reactions).row(
            ui,
            "toggle-show-reactions",
            Some(ui.handle.store("show_reactions", !reactions, |layout, _| {
                let cur = layout.prefs.show_reactions.unwrap_or(true);
                layout.prefs.show_reactions = Some(!cur);
            })),
        ),
    ]
}
