use gpui::{Entity, SharedString};
use selixyyap_core::{
    i18n::tr,
    noise::{self, Suppressor},
    voice::{self, Command},
};
use selixyyap_gpui_kit::MenuItem;
use selixyyap_gpui_session::Session;

use crate::common::{choose_noise, command};

pub(super) fn device_items(
    session: &Entity<Session>,
    devices: &[voice::Device],
    rows: Vec<String>,
    (input, current): (bool, Option<usize>),
) -> Vec<MenuItem> {
    rows.into_iter()
        .enumerate()
        .map(|(index, label)| {
            let id = SharedString::from(format!("call-device-{index}"));
            let item = MenuItem::new(id, label).checked(current == Some(index));
            let Some(device) = devices.get(index) else {
                return item.disabled(true);
            };
            let (session, device) = (session.clone(), device.id.clone());
            item.on_click(move |_, _, cx| {
                let chosen = if input {
                    Command::Microphone(device.clone())
                } else {
                    Command::Speaker(device.clone())
                };
                command(&session, chosen, cx);
            })
        })
        .collect()
}

pub(super) fn noise_items(session: &Entity<Session>) -> Vec<MenuItem> {
    let chosen = noise::chosen();
    [
        (Suppressor::DeepFilterNet, tr("common.deepfilternet")),
        (Suppressor::RNNoise, tr("common.rnnoise")),
        (Suppressor::Off, tr("common.off")),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (suppressor, label))| {
        let id = SharedString::from(format!("call-noise-{index}"));
        let session = session.clone();
        MenuItem::new(id, label)
            .checked(chosen == suppressor)
            .on_click(move |_, _, cx| choose_noise(&session, suppressor, cx))
    })
    .collect()
}
