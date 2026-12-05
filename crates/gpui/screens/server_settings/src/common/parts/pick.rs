use gpui::{Context, PathPromptOptions, SharedString};
use selixyyap_core::{application::Action, chat::ServerPicture, i18n::tr};

use crate::root::ServerSettings;

fn title(kind: ServerPicture) -> &'static str {
    match kind {
        ServerPicture::Icon => tr("common.change_server_icon"),
        ServerPicture::Banner => tr("server_settings.upload_server_banner"),
        ServerPicture::Splash => tr("server_settings.upload_invite_background"),
        ServerPicture::RoleIcon => tr("server_settings.choose_role_icon"),
        ServerPicture::Emoji => tr("common.upload_emoji"),
        ServerPicture::Sticker => tr("common.upload_sticker"),
    }
}

impl ServerSettings {
    pub(crate) fn pick(&mut self, kind: ServerPicture, cx: &mut Context<'_, Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(SharedString::from(title(kind))),
        });
        cx.spawn(async move |screen, cx| {
            if let Ok(Ok(Some(paths))) = chosen.await
                && let Some(path) = paths.into_iter().next()
            {
                screen
                    .update(cx, |screen, cx| {
                        screen.dispatch(Action::PickServerPicture { kind, path }, cx);
                    })
                    .ok();
            }
        })
        .detach();
    }
}
