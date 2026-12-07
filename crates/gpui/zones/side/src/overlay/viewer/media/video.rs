use gpui::{Context, Pixels, Window};
use selixyyap_core::{
    application::Action,
    chat::{Picture, Pixels as Rgba, VideoCommand},
};
use selixyyap_side::{fitted, gallery, natural_size};

use super::{frames::watch, video_of};
use crate::overlay::viewer::state::{Kind, Viewer};

impl Viewer {
    pub(in crate::overlay::viewer) fn play(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(shown) = self.shown.clone() else {
            return;
        };
        let state = self.session.read(cx).state();
        let Some(attachment) = state
            .message(&shown.item)
            .and_then(|message| message.attachments.get(shown.index))
        else {
            return;
        };
        let several = state
            .message(&shown.item)
            .is_some_and(|message| gallery(message, true).len() > 1);
        let viewport = window.viewport_size();
        let room = (f32::from(viewport.width), f32::from(viewport.height));
        let (width, height) = fitted(natural_size(None, attachment), room, several);
        let scale = window.scale_factor();
        let device = |side: f32| ((side * scale).round() as u32).max(1);
        self.watch = Some(watch(window, cx));
        let action = Action::PlayVideo {
            item: shown.item,
            index: shown.index,
            width: device(width),
            height: device(height),
        };
        self.dispatch(action, cx);
    }

    pub(in crate::overlay::viewer) fn toggle(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(shown) = self.shown.clone() else {
            return;
        };
        let state = self.session.read(cx).state();
        let video = video_of(state, &shown).filter(|video| video.error.is_none() && !video.ended);
        match (shown.kind, video.map(|video| video.playing)) {
            (Kind::Voice, _) => self.dispatch(Action::ToggleVoiceMessage(shown.item), cx),
            (Kind::Video, Some(playing)) => {
                let command = if playing {
                    VideoCommand::Pause
                } else {
                    VideoCommand::Play
                };
                self.dispatch(Action::Video(command), cx);
            }
            (Kind::Video, None) => self.play(window, cx),
            (Kind::Picture | Kind::File, _) => {}
        }
    }

    pub(in crate::overlay::viewer) fn seek(&mut self, at: Pixels, cx: &mut Context<'_, Self>) {
        let track = self.track.get();
        let state = self.session.read(cx).state();
        let duration = state.video.as_ref().and_then(|video| video.duration_ms);
        let Some(duration) = duration.filter(|_| f32::from(track.size.width) > 0.0) else {
            return;
        };
        let fraction = ((at - track.origin.x) / track.size.width).clamp(0.0, 1.0);
        let to = (f64::from(fraction) * duration as f64) as u64;
        self.dispatch(Action::Video(VideoCommand::Seek(to)), cx);
    }

    pub(in crate::overlay::viewer) fn mute(&mut self, cx: &mut Context<'_, Self>) {
        let state = self.session.read(cx).state();
        if let Some(muted) = state.video.as_ref().map(|video| video.muted) {
            self.dispatch(Action::Video(VideoCommand::Mute(!muted)), cx);
        }
    }

    pub(super) fn take_frame(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let state = self.session.read(cx).state();
        let video = self.shown.as_ref().and_then(|shown| video_of(state, shown));
        let Some(frames) = video.and_then(|video| video.frames.clone()) else {
            return;
        };
        let taken = frames.take_timed(|width, height, pixels| Picture {
            width,
            height,
            rgba: Rgba::new(width, height, pixels.to_vec()),
            animation: None,
        });
        if let Some((picture, time)) = taken {
            self.time = time;
            self.texture.replace(&picture, window);
            cx.notify();
        }
    }
}
