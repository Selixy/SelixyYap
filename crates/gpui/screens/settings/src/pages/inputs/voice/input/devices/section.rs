use gpui::{AnyElement, IntoElement, ParentElement, Styled, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::metrics;

use super::column::{Column, device_column};
use crate::common::{Ui, line, note};

const MOST_INPUT: u32 = 100;
const MOST_OUTPUT: u32 = 200;

pub(crate) fn devices_section(ui: Ui<'_>) -> Vec<AnyElement> {
    let session = ui.handle.session().read(ui.cx);
    let state = session.state();
    let voice = &state.voice;
    let layout = session.layout();
    let microphone = u32::from(layout.voice.microphone_volume.unwrap_or(100)).min(MOST_INPUT);
    let speaker = u32::from(layout.voice.speaker_volume.unwrap_or(100));

    let columns = line()
        .items_start()
        .gap(px(metrics::SPACE_MD))
        .child(device_column(
            ui,
            Column {
                input: true,
                title: tr("settings.devices.microphone"),
                volume: (
                    tr("settings.devices.microphone_volume"),
                    microphone,
                    MOST_INPUT,
                ),
                devices: &voice.microphones,
                chosen: voice.microphone.as_deref(),
            },
        ))
        .child(device_column(
            ui,
            Column {
                input: false,
                title: tr("settings.devices.speaker"),
                volume: (tr("settings.devices.speaker_volume"), speaker, MOST_OUTPUT),
                devices: &voice.speakers,
                chosen: voice.speaker.as_deref(),
            },
        ));
    let empty = voice.microphones.is_empty() && voice.speakers.is_empty();
    let mut rows = vec![columns.into_any_element()];
    rows.extend(empty.then(|| {
        note(
            ui,
            tr("settings.devices.no_audio_devices_found_connect_one_then"),
        )
        .into_any_element()
    }));
    rows
}
