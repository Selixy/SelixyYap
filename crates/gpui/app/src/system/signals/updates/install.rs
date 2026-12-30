use std::future::{Ready, ready};

use gpui::{Context, PromptLevel, Window};
use selixyyap_core::i18n::tr;
use selixyyap_desktop_update::install::kept_arguments;

use super::model::{Stage, Updates};

impl Updates {
    pub fn clicked(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if !self.session.read(cx).state().voice.active() {
            self.install(cx);
            return;
        }
        let answers = [tr("window_bar.update_anyway"), tr("common.cancel")];
        let answer = window.prompt(
            PromptLevel::Critical,
            tr("window_bar.briefly_leave_voice"),
            Some(tr("window_bar.updating_leaves_voice")),
            &answers,
            cx,
        );
        cx.spawn(async move |updates, cx| {
            if answer.await == Ok(0) {
                let _ = updates.update(cx, Self::install);
            }
        })
        .detach();
    }

    fn install(&mut self, cx: &mut Context<'_, Self>) {
        let prepared = match std::mem::replace(&mut self.stage, Stage::Leaving) {
            Stage::Downloaded { prepared, .. } => prepared,
            Stage::Manually { page } => {
                cx.open_url(&page);
                self.stage = Stage::Manually { page };
                return;
            }
            other => {
                self.stage = other;
                return;
            }
        };
        let given: Vec<String> = std::env::args().skip(1).collect();
        match prepared.finish(&kept_arguments(&given)) {
            Ok(()) => cx.quit(),
            Err(error) => {
                tracing::warn!(error, "could not install the newer SelixyYap");
                prepared.discard();
                self.put(Stage::Idle, cx);
            }
        }
    }

    pub(super) fn quitting(&mut self, cx: &mut Context<'_, Self>) -> Ready<()> {
        if !matches!(self.stage, Stage::Leaving) {
            self.put(Stage::Idle, cx);
        }
        ready(())
    }
}
