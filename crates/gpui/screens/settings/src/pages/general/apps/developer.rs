use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{application::Action, i18n::tr, links::DEVELOPER_DOCS};
use selixyyap_gpui_kit::metrics;

use crate::common::{DESCRIPTION_MAX_WIDTH, Toggle, Ui, web_linked_note};

pub(crate) fn developer_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    let state = ui.handle.session().read(ui.cx).state();
    let on = state.discord_developer_mode == Some(true);
    let about = web_linked_note(
        ui,
        "developer-api",
        (
            tr("settings.developer.developer_mode_exposes_context_menu_item").into(),
            tr("settings.developer.discord_api"),
        ),
        DEVELOPER_DOCS,
    )
    .max_w(px(DESCRIPTION_MAX_WIDTH));
    let row = Toggle::new(tr("settings.developer.developer_mode"), on)
        .under(about)
        .row(
            ui,
            "developer-mode",
            Some(ui.handle.send(move || Action::DeveloperMode(!on))),
        );
    vec![
        div()
            .w_full()
            .pt(px(metrics::BORDER))
            .child(row)
            .into_any_element(),
    ]
}
