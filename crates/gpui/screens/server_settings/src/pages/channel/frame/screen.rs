use gpui::{AnyElement, IntoElement};
use selixyyap_core::{
    application::{Action, ChannelInput, ChannelSection, ChannelSettingsScreen},
    chat::ChannelKind,
    i18n::tr,
};
use selixyyap_gpui_kit::metrics;

use super::nav::channel_nav;
use crate::{
    common::{Sheet, Ui, Unsaved, note, problem},
    pages::channel::{
        dialogs::channel_dialogs, overview::overview_page, permissions::permissions_page,
    },
};

fn label(ui: Ui<'_>, core: &ChannelSettingsScreen) -> String {
    let title = ui.app.channel_title(&core.room);
    if core.kind == ChannelKind::Text {
        format!("#{title}")
    } else {
        title
    }
}

fn unsaved(ui: Ui<'_>, core: &ChannelSettingsScreen) -> Option<AnyElement> {
    (core.changed() || core.saving).then(|| {
        Unsaved {
            saving: core.saving,
            may_save: core.ready() && ui.app.state.discord_online,
            undo: || Action::ChannelSettings(ChannelInput::Undo),
            save: || Action::ChannelSettings(ChannelInput::Save),
        }
        .view(ui)
    })
}

pub(crate) fn channel_screen(ui: Ui<'_>, core: &ChannelSettingsScreen) -> Vec<AnyElement> {
    let name = label(ui, core);
    let loading =
        core.section == ChannelSection::Overview && core.overview.is_none() && core.error.is_none();
    let filled = !loading && core.section == ChannelSection::Permissions;
    let mut content = Vec::new();
    if loading {
        content.push(note(ui, tr("common.loading")).into_any_element());
    } else if core.section == ChannelSection::Permissions {
        content.push(permissions_page(ui, core));
    } else {
        content.push(overview_page(ui, core));
    }
    for words in core.problem().into_iter().chain(core.error.clone()) {
        content.push(problem(ui, words).into_any_element());
    }
    let sheet = Sheet {
        page: tr("channel_settings.channel_settings").into(),
        nav: channel_nav(ui, core, &name),
        content,
        width: metrics::LAYER_CONTENT_WIDTH,
    };
    let close = ui
        .handle
        .send(|| Action::ChannelSettings(ChannelInput::Close));
    let bar = unsaved(ui, core);
    let frame = if filled {
        sheet.view_filled(ui, close, bar)
    } else {
        sheet.view_with_bar(ui, close, bar)
    };
    let mut layers = vec![frame];
    layers.extend(channel_dialogs(ui, core, &name));
    layers
}
