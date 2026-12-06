use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{ButtonKind, metrics};

use super::super::Inert;
use crate::common::{Toggle, Ui, button, select, setting_label, stack};

pub(super) fn camera_rows(ui: Ui<'_>) -> Vec<AnyElement> {
    let preview = div()
        .flex()
        .items_center()
        .justify_center()
        .w_full()
        .h(px(metrics::VIDEO_PREVIEW_HEIGHT))
        .rounded(px(metrics::RADIUS_LG))
        .bg(ui.ink(|theme| theme.raised))
        .child(button(
            "camera-test",
            tr("settings.camera.test_video"),
            ButtonKind::Primary,
            None::<Inert>,
        ));
    let always = Toggle::new(tr("settings.camera.always_show_video_preview"), false)
        .about(tr(
            "settings.camera.opens_preview_each_time_camera_turns_on",
        ))
        .row(ui, "toggle-camera-preview", None::<Inert>);
    let camera = stack()
        .child(setting_label(ui, tr("settings.camera.camera")))
        .child(select(
            ui,
            "camera-select",
            tr("common.default"),
            Vec::new(),
        ));
    vec![
        preview.into_any_element(),
        always,
        camera.into_any_element(),
    ]
}
