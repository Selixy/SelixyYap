use gpui::{Context, Task, Window};
use selixyyap_core::{application::AppState, chat::Video};

use crate::overlay::viewer::state::{Shown, Viewer};

pub(in crate::overlay::viewer) fn video_of<'a>(
    state: &'a AppState,
    shown: &Shown,
) -> Option<&'a Video> {
    state
        .video
        .as_ref()
        .filter(|video| video.item == shown.item && video.index == shown.index)
}

pub(super) fn watch(window: &Window, cx: &mut Context<'_, Viewer>) -> Task<()> {
    let mut frames = selixyyap_call::watch_frames();
    cx.spawn_in(window, async move |this, cx| {
        while frames.changed().await.is_ok() {
            let taken = this.update_in(cx, |viewer, window, cx| viewer.take_frame(window, cx));
            if taken.is_err() {
                break;
            }
        }
    })
}
