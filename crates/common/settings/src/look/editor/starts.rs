use selixyyap_core::{
    i18n::{self, tr},
    theme::{self, Custom},
};

use crate::Editor;

pub fn copy_name(name: &str) -> String {
    i18n::fill(tr("settings.appearance.copy"), &[&name])
}

impl Editor {
    pub fn starting(custom: &[Custom], current: &str) -> Self {
        let start = theme::starts(custom)
            .position(|start| start.id == current)
            .unwrap_or(0);
        let mut editor = match theme::starts(custom).nth(start) {
            Some(from) => Self::new(None, from.base, from.theme, copy_name(from.name)),
            None => {
                let from = theme::DEFAULT;
                Self::new(None, from.id, from.theme, copy_name(from.name))
            }
        };
        editor.start = start;
        editor
    }

    pub fn edited(custom: &[Custom], id: &str) -> Option<Self> {
        custom.iter().find(|custom| custom.id == id).map(|custom| {
            Self::new(
                Some(custom.id.clone()),
                custom.base,
                custom.theme,
                custom.name.clone(),
            )
        })
    }

    pub fn restart(&mut self, custom: &[Custom], index: usize) -> bool {
        let starts: Vec<_> = theme::starts(custom)
            .map(|start| (start.base, start.theme, copy_name(start.name)))
            .collect();
        let Some((base, theme, name)) = starts.get(index).cloned() else {
            return false;
        };
        if starts
            .get(self.start)
            .is_some_and(|before| before.2 == self.name)
        {
            self.name = name;
        }
        self.base = base;
        self.theme = theme;
        self.start = index;
        self.fill();
        true
    }
}
