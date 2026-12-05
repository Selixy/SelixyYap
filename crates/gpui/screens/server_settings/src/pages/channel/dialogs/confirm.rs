use gpui::AnyElement;
use selixyyap_core::{
    application::{Action, ChannelInput, ChannelSettingsScreen, OverwriteConfirm},
    chat::ChannelOverwrite,
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::ButtonKind;

use crate::common::{Cancel, Confirm, Ui};

fn confirm(
    ui: Ui<'_>,
    core: &ChannelSettingsScreen,
    channel: &str,
    shown: &OverwriteConfirm,
) -> Confirm {
    let app = ui.app;
    match shown {
        OverwriteConfirm::Remove(id) => {
            let listed = app.listed_overwrites();
            let overwrite = listed
                .iter()
                .find(|known| known.id == *id)
                .cloned()
                .unwrap_or_else(|| ChannelOverwrite {
                    id: id.clone(),
                    ..Default::default()
                });
            Confirm {
                title: tr("channel_settings.delete_permission_settings").into(),
                question: fill(
                    tr("channel_settings.are_you_sure_you_want_to_delete_permissi"),
                    &[&app.overwrite_name(&core.room, &overwrite)],
                )
                .into(),
                answer: tr("common.delete").into(),
                cancel: Cancel::Common,
                kind: ButtonKind::Danger,
            }
        }
        OverwriteConfirm::Sync => {
            let category = app
                .sync_category(&core.room)
                .map(|(_, name)| name)
                .unwrap_or_default();
            Confirm {
                title: tr("common.sync_permissions_2").into(),
                question: fill(
                    tr("common.would_you_like_to_sync_0_permissions_wit"),
                    &[&channel, &category],
                )
                .into(),
                answer: tr("common.sync_permissions").into(),
                cancel: Cancel::Named(tr("common.keep_current_permissions").into()),
                kind: ButtonKind::Primary,
            }
        }
        OverwriteConfirm::DenySelf(name) => Confirm {
            title: tr("channel_settings.pretty_sure_you_don_t_want_to_do_this").into(),
            question: fill(
                tr("channel_settings.you_cannot_deny_this_permission_to_becau"),
                &[name],
            )
            .into(),
            answer: tr("channel_settings.okay").into(),
            cancel: Cancel::Hidden,
            kind: ButtonKind::Primary,
        },
    }
}

pub(crate) fn confirm_dialog(
    ui: Ui<'_>,
    core: &ChannelSettingsScreen,
    channel: &str,
) -> Option<AnyElement> {
    let shown = core.permissions.confirm.as_ref()?;
    let yes = match shown {
        OverwriteConfirm::DenySelf(_) => || Action::ChannelSettings(ChannelInput::Cancel),
        _ => || Action::ChannelSettings(ChannelInput::Confirm),
    };
    let no = || Action::ChannelSettings(ChannelInput::Cancel);
    Some(confirm(ui, core, channel, shown).view(ui, yes, no))
}
