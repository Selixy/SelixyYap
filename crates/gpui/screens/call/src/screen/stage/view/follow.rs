use gpui::{Context, Pixels, Size, Task, Window};
use selixyyap_call::{Focus, focus_at_place, focus_gone, follow_watched, watch_frames};

use super::CallStage;

impl CallStage {
    pub(super) fn frames(window: &Window, cx: &mut Context<'_, Self>) -> Task<()> {
        let mut frames = watch_frames();
        cx.spawn_in(window, async move |stage, cx| {
            while frames.changed().await.is_ok() {
                let taken = stage.update_in(cx, |stage, window, cx| {
                    if stage.screens.take(window) {
                        cx.notify();
                    }
                });
                if taken.is_err() {
                    break;
                }
            }
        })
    }

    pub(super) fn follow(&mut self, cx: &mut Context<'_, Self>) {
        let voice = &self.session.read(cx).state().voice;
        follow_watched(voice, &mut self.focus, &mut self.watched);
        if focus_gone(voice, self.focus.as_ref()) {
            self.focus = None;
        }
    }

    pub(in crate::screen::stage) fn toggle_focus(
        &mut self,
        place: usize,
        cx: &mut Context<'_, Self>,
    ) {
        let voice = &self.session.read(cx).state().voice;
        let chosen: Option<Focus> = focus_at_place(voice, Some(place));
        self.focus = chosen.filter(|chosen| self.focus.as_ref() != Some(chosen));
        cx.notify();
    }

    pub(super) fn measured(&mut self, area: Size<Pixels>, cx: &mut Context<'_, Self>) {
        if self.area != area {
            self.area = area;
            cx.notify();
        }
    }
}
