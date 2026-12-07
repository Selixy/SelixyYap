use selixyyap_model::{chat::ServerSettingsChange, template::ServerTemplate};

use crate::SettingsText;
use selixyyap_i18n::i18n::tr;

const TEMPLATE_NAME_LIMIT: usize = 100;
const TEMPLATE_ABOUT_LIMIT: usize = 120;
const NAME_MINIMUM: usize = 2;

#[derive(Clone, Debug)]
pub struct TemplatePage {
    pub template: Option<ServerTemplate>,
    pub name: String,
    pub description: String,
    pub busy: bool,
    pub deleting: bool,
}

impl TemplatePage {
    pub(crate) fn new(template: Option<ServerTemplate>) -> Self {
        let (name, description) = template
            .as_ref()
            .map(|known| (known.name.clone(), known.description.clone()))
            .unwrap_or_default();
        Self {
            template,
            name,
            description,
            busy: false,
            deleting: false,
        }
    }

    pub fn named(&self) -> bool {
        self.name.trim().chars().count() >= NAME_MINIMUM
    }

    pub(crate) fn problem(&self) -> Option<String> {
        (self.template.is_some() && !self.named())
            .then(|| tr("server_settings.template.name_short").to_owned())
    }

    pub(crate) fn write(&mut self, field: SettingsText, text: String) {
        match field {
            SettingsText::Name => {
                self.name = text.chars().take(TEMPLATE_NAME_LIMIT).collect();
            }
            SettingsText::Description => {
                self.description = text.chars().take(TEMPLATE_ABOUT_LIMIT).collect();
            }
        }
    }

    pub(crate) fn change(&self) -> Option<ServerSettingsChange> {
        let known = self.template.as_ref()?;
        let (name, description) = (self.name.trim(), self.description.trim());
        (name != known.name || description != known.description).then(|| {
            ServerSettingsChange::Template {
                code: known.code.clone(),
                name: name.to_owned(),
                description: description.to_owned(),
            }
        })
    }
}
