mod audio;
mod colour;
mod display;
mod motion;

pub(crate) use audio::*;
pub(crate) use colour::*;
pub(crate) use display::*;
pub(crate) use motion::*;

use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{ChatPreview, metrics};

use crate::common::{Ui, page_section, setting_label};

pub(crate) fn with_preview(ui: Ui<'_>, title: &'static str, rows: Vec<AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(metrics::SETTINGS_PREVIEW_GAP))
        .child(preview(ui))
        .child(page_section(ui, tr(title), rows))
        .into_any_element()
}

fn preview(ui: Ui<'_>) -> AnyElement {
    let name = ui
        .handle
        .session()
        .read(ui.cx)
        .state()
        .account_username
        .clone()
        .unwrap_or_default();
    let sample = ChatPreview {
        name: name.into(),
        time: "21:01".into(),
        first: tr("settings.messages.what_happened_to_all_the_beans").into(),
        second: tr("settings.messages.here_is_a_link").into(),
        link: "https://discord.com/accessibility".into(),
        button: tr("settings.messages.example_button").into(),
        counts: ["3".into(), "1".into()],
    };
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(metrics::SPACE_XS))
        .child(setting_label(ui, tr("common.preview")))
        .child(sample)
        .into_any_element()
}
