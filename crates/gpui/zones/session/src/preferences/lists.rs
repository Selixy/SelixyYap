use std::collections::BTreeSet;

use crate::session::Session;

impl Session {
    pub fn collapsed(&self, server: &str) -> Option<&BTreeSet<String>> {
        self.layout.collapsed.get(server)
    }

    pub fn is_collapsed(&self, server: &str, category: &str) -> bool {
        self.collapsed(server)
            .is_some_and(|collapsed| collapsed.contains(category))
    }

    pub fn is_folder_open(&self, folder: &str) -> bool {
        self.layout.open_folders.contains(folder)
    }
}
