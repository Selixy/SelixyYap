use std::path::Path;

use selixyyap_core::theme::{self, Custom, Theme};

use crate::{Layout, store};

pub struct Themes {
    pub custom: Vec<Custom>,
    pub chosen: Option<String>,
}

impl Themes {
    pub fn read(layout: &Layout) -> Self {
        let mut custom = layout.custom_themes.clone();
        theme::tidy(&mut custom);
        Self {
            custom,
            chosen: layout.theme.clone(),
        }
    }

    pub fn palette(&self) -> (&str, Theme) {
        theme::chosen(self.chosen.as_deref(), &self.custom)
    }

    pub fn chosen_id(&self) -> &str {
        self.palette().0
    }

    pub fn lookup<'a>(&'a self, id: &str) -> Option<(&'a str, Theme)> {
        theme::lookup(id, &self.custom)
    }

    pub fn choose(&mut self, root: &Path, id: &str) {
        self.chosen = Some(id.to_owned());
        store(root, "theme", id);
    }
}
