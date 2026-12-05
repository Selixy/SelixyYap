use gpui::{App, Entity, PathPromptOptions};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_session::Session;

pub(in crate::composer::files) fn pick(session: Entity<Session>, cx: &mut App) {
    let chosen = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: true,
        prompt: Some(tr("common.attach_files").into()),
    });
    cx.spawn(async move |cx| {
        if let Ok(Ok(Some(paths))) = chosen.await {
            session
                .update(cx, |session, cx| {
                    session.dispatch(Action::Stage(paths), cx);
                })
                .ok();
        }
    })
    .detach();
}
