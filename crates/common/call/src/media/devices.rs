use selixyyap_core::{
    i18n::{self, tr},
    voice,
};

pub const DEFAULT_DEVICE: &str = "name:default: ";

pub fn device_rows(
    devices: &[voice::Device],
    chosen: Option<&str>,
) -> (Vec<String>, Option<usize>) {
    let mut rows: Vec<String> = devices
        .iter()
        .map(|device| device_label(&device.name))
        .collect();
    let index = match chosen {
        None => (!devices.is_empty()).then_some(0),
        Some(chosen) => Some(
            devices
                .iter()
                .position(|device| device.id == chosen)
                .or_else(|| {
                    let default = |id: &str| id.starts_with(DEFAULT_DEVICE);
                    default(chosen)
                        .then(|| devices.iter().position(|device| default(&device.id)))
                        .flatten()
                })
                .unwrap_or_else(|| {
                    let name = chosen
                        .strip_prefix(voice::NAMED)
                        .map_or_else(|| tr("call.device.chosen_device").to_owned(), device_label);
                    rows.push(i18n::fill(tr("call.device.not_connected"), &[&name]));
                    rows.len() - 1
                }),
        ),
    };
    (rows, index)
}

pub fn device_label(name: &str) -> String {
    match name.strip_prefix("default: ") {
        Some(device) => i18n::fill(tr("call.device.default"), &[&device]),
        None => name.to_owned(),
    }
}
