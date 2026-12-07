use std::{collections::BTreeMap, path::PathBuf};

use gpui::Context;
use selixyyap_core::i18n_plugins;
use selixyyap_plugins::{Kept, Plugin, find, switch};

use crate::root::Settings;

impl Settings {
    fn change_plugins(
        &self,
        change: impl FnOnce(&mut BTreeMap<String, Kept>),
        cx: &mut Context<'_, Self>,
    ) {
        self.session.update(cx, |session, cx| {
            let root = session.root().to_path_buf();
            let plugins = &mut session.layout_mut().prefs.plugins;
            change(plugins);
            selixyyap_layout::store(&root, "plugins", plugins.clone());
            i18n_plugins::load(&root, session.layout().prefs.active_plugins());
            session.reconcile_plugins(cx);
            cx.notify();
        });
        cx.notify();
    }

    pub(super) fn keep_plugin(&self, id: &str, binary: PathBuf, cx: &mut Context<'_, Self>) {
        let kept = Kept {
            binary: Some(binary),
            active: false,
        };
        self.change_plugins(
            |plugins| {
                plugins.insert(id.to_owned(), kept);
            },
            cx,
        );
    }

    pub(in super::super) fn add_plugin(&mut self, plugin: &Plugin, cx: &mut Context<'_, Self>) {
        match find(plugin) {
            Some(binary) => {
                self.plugins.missing = None;
                self.keep_plugin(&plugin.id, binary, cx);
            }
            None => self.plugins.missing = Some(plugin.id.clone()),
        }
    }

    pub(in super::super) fn switch_plugin(
        &self,
        plugin: &Plugin,
        on: bool,
        cx: &mut Context<'_, Self>,
    ) {
        let listed = self.plugins.listed.clone();
        self.change_plugins(|kept| switch(kept, &listed, plugin, on), cx);
    }
}
