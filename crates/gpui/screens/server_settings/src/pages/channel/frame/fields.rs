use selixyyap_core::{
    application::{Action, Application, ChannelInput, ChannelSection},
    chat::ChannelKind,
    i18n::tr,
};

use gpui::Context;

use crate::{common::Want, root::ServerSettings};

pub(crate) const NAME: &str = "channel-name";
pub(crate) const TOPIC: &str = "channel-topic";
pub(crate) const SEARCH: &str = "channel-add-search";

fn name(screen: &mut ServerSettings, _: &str, text: String, cx: &mut Context<'_, ServerSettings>) {
    screen.dispatch(Action::ChannelSettings(ChannelInput::Name(text)), cx);
}

fn topic(screen: &mut ServerSettings, _: &str, text: String, cx: &mut Context<'_, ServerSettings>) {
    screen.dispatch(Action::ChannelSettings(ChannelInput::Topic(text)), cx);
}

fn search(
    screen: &mut ServerSettings,
    _: &str,
    text: String,
    cx: &mut Context<'_, ServerSettings>,
) {
    screen.dispatch(Action::ChannelSettings(ChannelInput::FindMembers(text)), cx);
}

pub(crate) fn channel_fields(app: &Application) -> Vec<Want> {
    let Some(core) = app.state.channel_settings.as_ref() else {
        return Vec::new();
    };
    let mut wants = Vec::new();
    if let Some((_, draft)) = core
        .overview
        .as_ref()
        .filter(|_| core.section == ChannelSection::Overview)
    {
        wants.push(Want::new(NAME, draft.name.clone(), name));
        if core.kind == ChannelKind::Text {
            wants.push(Want::new(TOPIC, draft.topic.clone(), topic).hint(tr(
                "channel_settings.let_everyone_know_how_to_use_this_channe",
            )));
        }
    }
    if let Some(adding) = &core.permissions.adding {
        wants.push(
            Want::new(SEARCH, adding.query.clone(), search)
                .hint(tr("channel_settings.role_member"))
                .focused(),
        );
    }
    wants
}
