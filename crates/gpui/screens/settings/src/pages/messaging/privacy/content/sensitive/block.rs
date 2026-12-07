use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{i18n::tr, links::SENSITIVE_CONTENT_HELP};
use selixyyap_gpui_kit::metrics;

use super::{rows::panel, tabs::tabs};
use crate::common::{FILTER_PANEL_GAP, Ui, setting_label, stack, web_links};

fn heading(ui: Ui<'_>) -> AnyElement {
    let learn = tr("common.learn_more");
    let words = format!(
        "{} {learn}",
        tr("settings.messaging.sensitive_filters_about")
    );
    stack()
        .gap(px(metrics::SPACE_XXS))
        .child(setting_label(
            ui,
            tr("settings.messaging.sensitive_filters"),
        ))
        .child(web_links(
            ui,
            "sensitive-filters-learn",
            words.into(),
            (false, &[(learn, SENSITIVE_CONTENT_HELP)]),
        ))
        .into_any_element()
}

pub(in crate::pages::messaging::privacy::content) fn sensitive_filters(ui: Ui<'_>) -> AnyElement {
    let body = div()
        .flex()
        .items_start()
        .w_full()
        .gap(px(FILTER_PANEL_GAP))
        .child(tabs(ui))
        .child(panel(ui));
    stack()
        .py(px(metrics::SPACE_XS))
        .gap(px(metrics::SPACE_MD))
        .child(heading(ui))
        .child(body)
        .into_any_element()
}
