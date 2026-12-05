use gpui::AnyElement;
use selixyyap_core::application::ChannelSettingsScreen;

use super::{add::add_dialog, confirm::confirm_dialog};
use crate::common::Ui;

pub(crate) fn channel_dialogs(
    ui: Ui<'_>,
    core: &ChannelSettingsScreen,
    channel: &str,
) -> Vec<AnyElement> {
    let mut layers = Vec::new();
    layers.extend(confirm_dialog(ui, core, channel));
    layers.extend(add_dialog(ui, core));
    layers
}
