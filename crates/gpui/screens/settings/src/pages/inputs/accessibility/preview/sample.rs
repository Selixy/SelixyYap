use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{clock, i18n::tr};
use selixyyap_gpui_kit::{ChatPreview, metrics};

use super::people::{account_face, account_name, stack};
use crate::common::{Ui, setting_label};

const EMOJI: [&str; 2] = ["\u{1f940}", "\u{1faa4}"];

pub(crate) fn accessibility_preview(ui: Ui<'_>) -> AnyElement {
    let now = clock::now_ms() / 1000;
    let sample = ChatPreview {
        names: [
            account_name(ui, "preview-first-name"),
            account_name(ui, "preview-second-name"),
        ],
        faces: [
            account_face(ui, "preview-first-face"),
            account_face(ui, "preview-second-face"),
        ],
        stack: stack(ui),
        time: clock::time_on(now, ui.chat.clock.twelve_hour).into(),
        first: tr("settings.messages.what_happened_to_all_the_beans").into(),
        second: tr("settings.messages.here_is_a_link").into(),
        link: "https://discord.com/accessibility".into(),
        button: tr("settings.messages.example_button").into(),
        emoji: EMOJI.map(Into::into),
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
