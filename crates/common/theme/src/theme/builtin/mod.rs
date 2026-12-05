mod bonfire;
mod catppuccin;
mod dark;
mod light;

use crate::standard_theme::STANDARD;
use crate::theme::Theme;
use catppuccin::{CATPPUCCIN_LATTE, CATPPUCCIN_MOCHA};
use dark::{DRACULA, GRUVBOX_DARK, NORD, TOKYO_NIGHT};
use light::{ROSE_PINE_DAWN, SAKURA};

pub(crate) use bonfire::BONFIRE;

pub struct BuiltIn {
    pub id: &'static str,
    pub name: &'static str,
    pub theme: Theme,
}

pub const DEFAULT: BuiltIn = BuiltIn {
    id: "bonfire",
    name: "Bonfire",
    theme: BONFIRE,
};

pub const BUILT_IN: [BuiltIn; 9] = [
    DEFAULT,
    BuiltIn {
        id: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        theme: CATPPUCCIN_MOCHA,
    },
    BuiltIn {
        id: "dracula",
        name: "Dracula",
        theme: DRACULA,
    },
    BuiltIn {
        id: "nord",
        name: "Nord",
        theme: NORD,
    },
    BuiltIn {
        id: "gruvbox-dark",
        name: "Gruvbox Dark",
        theme: GRUVBOX_DARK,
    },
    BuiltIn {
        id: "tokyo-night",
        name: "Tokyo Night",
        theme: TOKYO_NIGHT,
    },
    BuiltIn {
        id: "catppuccin-latte",
        name: "Catppuccin Latte",
        theme: CATPPUCCIN_LATTE,
    },
    BuiltIn {
        id: "rose-pine-dawn",
        name: "Rosé Pine Dawn",
        theme: ROSE_PINE_DAWN,
    },
    BuiltIn {
        id: "sakura",
        name: "Sakura",
        theme: SAKURA,
    },
];

pub fn find(id: &str) -> Option<&'static BuiltIn> {
    BUILT_IN
        .iter()
        .chain(&STANDARD)
        .find(|theme| theme.id == id)
}
