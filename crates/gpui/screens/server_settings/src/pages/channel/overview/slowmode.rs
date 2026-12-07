use gpui::{AnyElement, IntoElement, ParentElement, Styled, px};
use selixyyap_core::{
    application::{Action, ChannelInput, SLOWMODES},
    i18n::{later, tr},
};
use selixyyap_gpui_kit::metrics;

use crate::common::{Pick, Ui, group, note, select, stack};

const LINES: f32 = 4.0 / 3.0;

const NAMES: [&str; 14] = [
    later("common.off"),
    later("channel_settings.slowmode_5s"),
    later("channel_settings.slowmode_10s"),
    later("channel_settings.slowmode_15s"),
    later("channel_settings.slowmode_30s"),
    later("channel_settings.slowmode_1m"),
    later("channel_settings.slowmode_2m"),
    later("channel_settings.slowmode_5m"),
    later("channel_settings.slowmode_10m"),
    later("channel_settings.slowmode_15m"),
    later("channel_settings.slowmode_30m"),
    later("channel_settings.slowmode_1h"),
    later("channel_settings.slowmode_2h"),
    later("channel_settings.slowmode_6h"),
];

pub(super) fn slowmode(ui: Ui<'_>, current: u32, ready: bool) -> AnyElement {
    let index = SLOWMODES
        .iter()
        .position(|seconds| *seconds == current)
        .unwrap_or(0);
    let picks = if ready {
        SLOWMODES
            .iter()
            .enumerate()
            .map(|(at, seconds)| {
                let seconds = *seconds;
                let press = ui
                    .handle
                    .send(move || Action::ChannelSettings(ChannelInput::Slowmode(seconds)));
                Pick::new(tr(NAMES[at]), press).chosen(at == index)
            })
            .collect()
    } else {
        Vec::new()
    };
    let shown = select(ui, "slowmode", tr(NAMES[index.min(NAMES.len() - 1)]), picks);
    let about = note(ui, tr("channel_settings.members_will_be_restricted_to_sending_on"))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TIME_TEXT_SIZE * LINES));
    stack()
        .gap(px(metrics::SPACE_XXS))
        .child(group(ui, tr("channel_settings.slowmode"), None, shown))
        .child(about)
        .into_any_element()
}
