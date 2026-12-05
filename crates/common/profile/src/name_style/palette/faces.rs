use selixyyap_core::i18n::later;

use super::{GRADIENT, GUMMY, NEON, POP, PRISM, SOLID, TOON};

pub const FACES: [(u8, &str); 12] = [
    (11, later("common.default")),
    (12, later("profile.name_style.tempo")),
    (3, later("profile.name_style.sakura")),
    (4, later("profile.name_style.jellybean")),
    (6, later("profile.name_style.modern")),
    (7, later("profile.name_style.medieval")),
    (8, later("profile.name_style.8bit")),
    (10, later("profile.name_style.vampyre")),
    (13, later("profile.name_style.monkey_bars")),
    (14, later("profile.name_style.mainframe")),
    (15, later("profile.name_style.headbang")),
    (16, later("profile.name_style.journal")),
];

pub const EFFECTS: [(u8, &str); 7] = [
    (1, later("profile.name_style.solid")),
    (2, later("profile.name_style.gradient")),
    (3, later("profile.name_style.neon")),
    (4, later("profile.name_style.toon")),
    (5, later("profile.name_style.pop")),
    (8, later("profile.name_style.gummy")),
    (7, later("profile.name_style.prism")),
];

pub fn presets(effect: u8) -> &'static [&'static str] {
    match effect {
        2 => &GRADIENT,
        3 => &NEON,
        4 => &TOON,
        5 => &POP,
        7 => &PRISM,
        8 => &GUMMY,
        _ => &SOLID,
    }
}
