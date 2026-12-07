// Un thème posé le temps de construire une zone : `theme` le rend à la place du thème choisi.

use std::cell::Cell;

use selixyyap_theme::{standard_theme::STANDARD, theme::Theme};

thread_local! {
    static SCOPED: Cell<Option<Theme>> = const { Cell::new(None) };
}

pub struct ThemeScope {
    earlier: Option<Theme>,
}

pub fn scoped_theme(theme: Theme) -> ThemeScope {
    ThemeScope {
        earlier: SCOPED.replace(Some(theme)),
    }
}

pub fn standard_light() -> Theme {
    STANDARD[3].theme
}

pub fn standard_dark() -> Theme {
    STANDARD[1].theme
}

pub(in crate::theme) fn scoped() -> Option<Theme> {
    SCOPED.get()
}

impl Drop for ThemeScope {
    fn drop(&mut self) {
        SCOPED.set(self.earlier);
    }
}
