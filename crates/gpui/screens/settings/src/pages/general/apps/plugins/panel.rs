use std::{path::Path, sync::Arc};

use gpui::{Context, Entity, SharedString, Subscription};
use selixyyap_gpui_kit::TextInput;
use selixyyap_plugins::{Plugin, catalogue};

use super::rows::LinkForm;
use crate::{frame::make_search, root::Settings};

pub(crate) struct PluginsPanel {
    pub(crate) query: Entity<TextInput>,
    pub(crate) note: Option<(bool, SharedString)>,
    pub(crate) missing: Option<Arc<str>>,
    pub(crate) listed: Vec<Plugin>,
    pub(crate) link: LinkForm,
    _watch: Subscription,
}

impl PluginsPanel {
    pub(crate) fn new(cx: &mut Context<'_, Settings>) -> Self {
        let (query, watch) = make_search("settings.plugins.search_plugins", cx);
        Self {
            query,
            note: None,
            missing: None,
            listed: Vec::new(),
            link: LinkForm::new(cx),
            _watch: watch,
        }
    }

    pub(crate) fn refresh(&mut self, root: &Path) {
        self.listed = catalogue(root);
    }

    pub(crate) fn reset(&mut self, cx: &mut Context<'_, Settings>) {
        self.query.update(cx, |query, cx| query.clear(cx));
        self.link.clear(cx);
        self.note = None;
        self.missing = None;
    }
}
