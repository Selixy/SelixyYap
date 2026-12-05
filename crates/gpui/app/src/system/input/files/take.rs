use std::path::PathBuf;

use gpui::{Context, Window};
use selixyyap_desktop_transfer::pasted_files;
use selixyyap_gpui_kit::PasteText;

use super::FileDrops;

impl FileDrops {
    pub(super) fn paste(&mut self, aside: bool, window: &mut Window, cx: &mut Context<'_, Self>) {
        if std::mem::take(&mut self.passes)
            || aside != self.aside.contains_focused(window, cx)
            || !self.session.read(cx).takes_files(aside)
        {
            return;
        }
        cx.stop_propagation();
        let pasted = self.pasted.clone();
        let reading = cx
            .background_executor()
            .spawn(async move { pasted_files(&pasted) });
        cx.spawn_in(window, async move |drops, cx| {
            let files = reading.await;
            drops
                .update_in(cx, |drops, window, cx| match files {
                    Some(files) => drops.session.update(cx, |session, cx| {
                        session.paste_files(aside, files, cx);
                    }),
                    None => {
                        drops.passes = true;
                        window.dispatch_action(Box::new(PasteText), cx);
                    }
                })
                .ok();
        })
        .detach();
    }

    pub(super) fn dropped(&mut self, aside: bool, paths: &[PathBuf], cx: &mut Context<'_, Self>) {
        let paths = paths.to_vec();
        self.refusal = self
            .session
            .update(cx, |session, cx| session.drop_files(aside, paths, cx));
        cx.notify();
    }
}
