use gpui::{Context, PathPromptOptions};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_suggest::{close_command, missing_command_file, next_command_option};

use super::{Key, Suggest};
use crate::conversation::common::live;

impl Suggest {
    pub(super) fn command_key(&mut self, key: Key, cx: &mut Context<'_, Self>) -> bool {
        if self.editing {
            return false;
        }
        let state = self.session.read(cx).state();
        match key {
            Key::Accept => missing_command_file(state)
                .map(|index| self.pick_file(index, cx))
                .is_some(),
            Key::Tab { back } => next_command_option(state, back)
                .map(|index| self.focus_option(index, cx))
                .is_some(),
            Key::Dismiss => live(&self.session, cx, |live| close_command(live, false)),
            Key::Erase => {
                self.input.read(cx).text().is_empty()
                    && live(&self.session, cx, |live| close_command(live, true))
            }
            Key::Previous | Key::Next => false,
        }
    }

    pub(in crate::composer::suggest) fn focus_option(
        &mut self,
        index: usize,
        cx: &mut Context<'_, Self>,
    ) {
        let found = &mut self.found;
        live(&self.session, cx, |live| found.focus_option(live, index));
        cx.notify();
    }

    pub(in crate::composer::suggest) fn pick_file(&self, index: usize, cx: &Context<'_, Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(tr("commands.choose_a_file").into()),
        });
        let session = self.session.clone();
        cx.spawn(async move |_, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(path) = paths.first() else {
                return;
            };
            let value = path.to_string_lossy().into_owned();
            session
                .update(cx, |session, cx| {
                    session.dispatch(Action::SetCommandOption { index, value }, cx);
                })
                .ok();
        })
        .detach();
    }
}
