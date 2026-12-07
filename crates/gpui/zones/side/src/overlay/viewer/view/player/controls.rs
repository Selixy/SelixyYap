use gpui::{
    Context, Div, InteractiveElement, MouseButton, MouseDownEvent, ParentElement, Styled, canvas,
    div, px, relative,
};
use selixyyap_core::{chat::Video, i18n::tr};
use selixyyap_gpui_kit::{Icon, IconButton, color, metrics, theme};
use selixyyap_side::{video_progress, video_time};

use crate::overlay::viewer::{state::Viewer, view::chrome::surface};

const TRACK_WIDTH: f32 = 240.0;
const TRACK_HEIGHT: f32 = 4.0;

impl Viewer {
    fn track(&self, progress: f32, cx: &Context<'_, Self>) -> Div {
        let theme = theme(cx);
        let bounds = self.track.clone();
        let measure = canvas(move |area, _, _| bounds.set(area), |_, _, _, _| {});
        let filled = div()
            .h_full()
            .w(relative(progress))
            .rounded_full()
            .bg(color(theme.accent));
        let line = div()
            .w_full()
            .h(px(TRACK_HEIGHT))
            .rounded_full()
            .bg(color(theme.line))
            .child(filled);
        let seek = cx.listener(|viewer, event: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            viewer.seek(event.position.x, cx);
        });
        div()
            .relative()
            .flex()
            .items_center()
            .w(px(TRACK_WIDTH))
            .h(px(metrics::BUTTON_XS))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, seek)
            .child(measure.absolute().size_full())
            .child(line)
    }

    pub(super) fn controls(&self, video: &Video, cx: &Context<'_, Self>) -> Div {
        let (at, progress) = video_progress(video, self.time);
        let (icon, tip) = if video.playing {
            (Icon::Pause, tr("playback.pause"))
        } else {
            (Icon::Play, tr("playback.play"))
        };
        let play = IconButton::new("viewer-play", icon)
            .tooltip(tip)
            .on_click(cx.listener(|viewer, _, window, cx| viewer.toggle(window, cx)));
        let mute = video.sound.then(|| {
            let (icon, tip) = if video.muted {
                (Icon::VolumeX, tr("common.unmute"))
            } else {
                (Icon::Volume2, tr("common.mute"))
            };
            IconButton::new("viewer-mute", icon)
                .tooltip(tip)
                .on_click(cx.listener(|viewer, _, _, cx| viewer.mute(cx)))
        });
        surface(cx)
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .child(play)
            .child(video_time(at, video.duration_ms))
            .child(self.track(progress, cx))
            .children(mute)
    }
}
