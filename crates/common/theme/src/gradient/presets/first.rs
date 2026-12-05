use super::Preset;
use crate::theme::Colour;
use selixyyap_i18n::i18n::later;

pub(super) const PRESETS: &[Preset] = &[
    Preset {
        id: 0,
        name: later("gradient.mint_apple"),
        angle: 180.00,
        dark: false,
        stops: &[
            (Colour::rgb(0x56b69f), 0.0615),
            (Colour::rgb(0x63bc61), 0.4870),
            (Colour::rgb(0x9eca67), 0.9307),
        ],
    },
    Preset {
        id: 1,
        name: later("gradient.citrus_sherbert"),
        angle: 180.00,
        dark: false,
        stops: &[
            (Colour::rgb(0xf3b336), 0.3110),
            (Colour::rgb(0xee8558), 0.6709),
        ],
    },
    Preset {
        id: 2,
        name: later("gradient.retro_raincloud"),
        angle: 148.71,
        dark: false,
        stops: &[
            (Colour::rgb(0x3a7ca1), 0.0564),
            (Colour::rgb(0x7f7eb9), 0.2638),
            (Colour::rgb(0x7f7eb9), 0.4992),
            (Colour::rgb(0x3a7ca1), 0.7312),
        ],
    },
    Preset {
        id: 3,
        name: later("gradient.hanami"),
        angle: 38.08,
        dark: false,
        stops: &[
            (Colour::rgb(0xefaab3), 0.0356),
            (Colour::rgb(0xefd696), 0.3549),
            (Colour::rgb(0xa6daa2), 0.6878),
        ],
    },
    Preset {
        id: 4,
        name: later("gradient.sunrise"),
        angle: 154.19,
        dark: false,
        stops: &[
            (Colour::rgb(0x9f4175), 0.0862),
            (Colour::rgb(0xc49064), 0.4807),
            (Colour::rgb(0xa6953d), 0.7604),
        ],
    },
    Preset {
        id: 5,
        name: later("gradient.cotton_candy"),
        angle: 180.14,
        dark: false,
        stops: &[
            (Colour::rgb(0xf4abb8), 0.0850),
            (Colour::rgb(0xb1c2fc), 0.9428),
        ],
    },
    Preset {
        id: 6,
        name: later("gradient.lofi_vibes"),
        angle: 179.52,
        dark: false,
        stops: &[
            (Colour::rgb(0xa4c0f7), 0.0708),
            (Colour::rgb(0xa9e4e8), 0.3494),
            (Colour::rgb(0xb0e2b8), 0.6512),
            (Colour::rgb(0xcfdfa2), 0.9623),
        ],
    },
    Preset {
        id: 7,
        name: later("gradient.desert_khaki"),
        angle: 38.99,
        dark: false,
        stops: &[
            (Colour::rgb(0xe7dbd0), 0.1292),
            (Colour::rgb(0xdfd0b2), 0.3292),
            (Colour::rgb(0xe0d6a3), 0.5211),
        ],
    },
    Preset {
        id: 8,
        name: later("gradient.sunset"),
        angle: 141.68,
        dark: true,
        stops: &[
            (Colour::rgb(0x48288c), 0.2757),
            (Colour::rgb(0xdb7f4b), 0.7125),
        ],
    },
    Preset {
        id: 9,
        name: later("gradient.chroma_glow"),
        angle: 128.92,
        dark: true,
        stops: &[
            (Colour::rgb(0x0eb5bf), 0.0394),
            (Colour::rgb(0x4c0ce0), 0.2610),
            (Colour::rgb(0xa308a7), 0.3982),
            (Colour::rgb(0x9a53ff), 0.5689),
            (Colour::rgb(0x218be0), 0.7645),
        ],
    },
    Preset {
        id: 10,
        name: later("gradient.forest"),
        angle: 162.27,
        dark: true,
        stops: &[
            (Colour::rgb(0x142215), 0.1120),
            (Colour::rgb(0x2d4d39), 0.2993),
            (Colour::rgb(0x454c32), 0.4864),
            (Colour::rgb(0x5a7c58), 0.6785),
            (Colour::rgb(0xa98e4b), 0.8354),
        ],
    },
];
