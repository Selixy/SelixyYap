use selixyyap_model::{
    chat::{Command, DiscordCommand},
    template::TemplateAction,
};

use super::TemplatePage;
use crate::{Application, Effect, SettingsPage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemplateInput {
    Generate,
    Sync,
    AskDelete,
    CancelDelete,
    Delete,
}

fn action(page: &mut TemplatePage, input: TemplateInput) -> Option<TemplateAction> {
    let code = page.template.as_ref().map(|known| known.code.clone());
    match input {
        TemplateInput::Generate if code.is_none() && page.named() => Some(TemplateAction::Create {
            name: page.name.trim().to_owned(),
            description: page.description.trim().to_owned(),
        }),
        TemplateInput::Sync => code.map(TemplateAction::Sync),
        TemplateInput::Delete if page.deleting => code.map(TemplateAction::Delete),
        TemplateInput::AskDelete | TemplateInput::CancelDelete => {
            page.deleting = input == TemplateInput::AskDelete && code.is_some();
            None
        }
        _ => None,
    }
}

impl Application {
    pub(crate) fn template_input(&mut self, input: TemplateInput) -> Vec<Effect> {
        let Some(settings) = self
            .state
            .server_settings
            .as_mut()
            .filter(|settings| !settings.saving)
        else {
            return vec![];
        };
        let Some(SettingsPage::Template(page)) = &mut settings.page else {
            return vec![];
        };
        let Some(action) = action(page, input) else {
            return vec![];
        };
        page.busy = true;
        page.deleting = false;
        settings.saving = true;
        settings.error = None;
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::ServerTemplate {
                server: settings.server.clone(),
                action,
            },
        ))]
    }
}
