use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{chat::ChatMessage, i18n::tr};
use selixyyap_gpui_kit::{Icon, IconButton, color, metrics, theme};
use selixyyap_look::voice_time;

use crate::overlay::viewer::{
    state::{Shown, Viewer},
    view::chrome::surface,
};

impl Viewer {
    pub(in crate::overlay::viewer::view) fn voice(
        &self,
        shown: &Shown,
        message: &ChatMessage,
        cx: &Context<'_, Self>,
    ) -> AnyElement {
        let state = self.session.read(cx).state();
        let playback = state
            .voice_message
            .as_ref()
            .filter(|playback| playback.item == shown.item);
        let playing = playback.is_some_and(|playback| playback.playing);
        let position = playback.map_or(0, |playback| playback.position_ms);
        let duration = message.voice.as_ref().map_or(0, |voice| voice.duration_ms);
        let (icon, tip) = if playing {
            (Icon::Pause, tr("playback.pause"))
        } else {
            (Icon::Play, tr("playback.play"))
        };
        let play = IconButton::new("viewer-voice", icon)
            .tooltip(tip)
            .on_click(cx.listener(|viewer, _, window, cx| viewer.toggle(window, cx)));
        let error = playback.and_then(|playback| playback.error.as_deref());
        let words = error.map_or_else(
            || format!("{} / {}", voice_time(position), voice_time(duration)),
            ToOwned::to_owned,
        );
        let card = surface(cx).child(play).child(
            div()
                .px(px(metrics::SPACE_XS))
                .text_color(color(theme(cx).secondary))
                .child(words),
        );
        div()
            .absolute()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(card)
            .into_any_element()
    }
}
