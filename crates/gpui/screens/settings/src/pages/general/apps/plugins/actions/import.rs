use std::path::PathBuf;

use gpui::{Context, PathPromptOptions, SharedString};
use selixyyap_core::i18n::tr;
use selixyyap_plugins::{ImportError, import};

use crate::root::Settings;

fn why(error: ImportError) -> SharedString {
    match error {
        ImportError::NotZip => tr("plugins.import.this_file_isn_t_a_zip").into(),
        ImportError::Unknown => {
            tr("plugins.import.this_zip_doesn_t_hold_a_known_plugin_s_p").into()
        }
        ImportError::TooLarge => tr("plugins.import.this_program_is_too_large_for_a_plugin").into(),
        ImportError::Io(error) => error.to_string().into(),
    }
}

impl Settings {
    pub(in super::super) fn pick_plugin(&self, cx: &Context<'_, Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(tr("plugins.import.choose_a_plugin").into()),
        });
        cx.spawn(async move |screen, cx| {
            if let Ok(Ok(Some(paths))) = chosen.await
                && let Some(path) = paths.into_iter().next()
            {
                screen
                    .update(cx, |screen, cx| screen.import_plugin(path, cx))
                    .ok();
            }
        })
        .detach();
    }

    fn import_plugin(&self, zip: PathBuf, cx: &Context<'_, Self>) {
        let root = self.session.read(cx).root().to_path_buf();
        let work = cx
            .background_executor()
            .spawn(async move { import(&zip, &root) });
        cx.spawn(async move |screen, cx| {
            let done = work.await;
            screen
                .update(cx, |screen, cx| {
                    screen.plugins.note = Some(match done {
                        Ok((id, binary)) => {
                            screen.keep_plugin(&id, binary, cx);
                            screen.plugins.refresh(screen.session.read(cx).root());
                            (true, tr("settings.plugins.imported_off").into())
                        }
                        Err(error) => (false, why(error)),
                    });
                    cx.notify();
                })
                .ok();
        })
        .detach();
    }
}
