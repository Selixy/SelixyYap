use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_call::device_rows;
use selixyyap_core::{
    application::Action,
    voice::{Command, Device},
};
use selixyyap_gpui_kit::metrics;

use super::volume::on_volume;
use crate::common::{Pick, Ui, select, setting_label, slider_row, stack};

pub(super) struct Column<'a> {
    pub input: bool,
    pub title: &'static str,
    pub volume: (&'static str, u32, u32),
    pub devices: &'a [Device],
    pub chosen: Option<&'a str>,
}

pub(super) fn device_column(ui: Ui<'_>, column: Column<'_>) -> AnyElement {
    let Column {
        input,
        title,
        volume: (label, value, most),
        devices,
        chosen,
    } = column;
    let (rows, current) = device_rows(devices, chosen);
    let shown = current
        .and_then(|index| rows.get(index).cloned())
        .unwrap_or_default();
    let picks = devices
        .iter()
        .zip(rows)
        .enumerate()
        .map(|(index, (device, row))| {
            let id = device.id.clone();
            let command = if input {
                Command::Microphone
            } else {
                Command::Speaker
            };
            Pick::new(
                SharedString::from(row),
                ui.handle.send(move || Action::Voice(command(id.clone()))),
            )
            .chosen(current == Some(index))
        })
        .collect();
    let select_id = if input {
        "mic-select"
    } else {
        "speaker-select"
    };
    let slider = slider_row(ui, label, value, most, on_volume(ui, input));
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(metrics::SPACE_MD))
        .child(
            stack()
                .child(setting_label(ui, title))
                .child(select(ui, select_id, shown, picks)),
        )
        .child(slider)
        .into_any_element()
}
