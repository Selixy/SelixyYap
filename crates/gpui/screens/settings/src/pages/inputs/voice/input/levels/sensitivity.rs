use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::metrics;
use selixyyap_settings::{SENSITIVITY_RANGE, sensitivity_value, set_sensitivity};

use crate::common::{Ui, note, setting_label, slider_row};

pub(crate) fn sensitivity_row(ui: Ui<'_>) -> AnyElement {
    let session = ui.handle.session().clone();
    let value = sensitivity_value(&session.read(ui.cx).layout().voice);
    let slider = slider_row(
        ui,
        "",
        value,
        SENSITIVITY_RANGE,
        move |value, done, _, cx| {
            session.update(cx, |session, cx| {
                let decibels = set_sensitivity(&mut session.layout_mut().voice, value);
                if done && !session.offline() {
                    selixyyap_layout::store(session.root(), "input_sensitivity", decibels);
                }
                cx.notify();
            });
        },
    );
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XXS))
        .child(setting_label(ui, tr("settings.profile.input_sensitivity")))
        .child(note(
            ui,
            tr("settings.profile.controls_how_much_sound_discord_transmits"),
        ))
        .child(slider)
        .into_any_element()
}
