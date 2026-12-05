use super::Preset;
use crate::theme::Colour;
use selixyyap_i18n::i18n::later;

pub(super) const PRESETS: &[Preset] = &[
    Preset {
        id: 11,
        name: later("gradient.crimson_moon"),
        angle: 64.92,
        dark: true,
        stops: &[
            (Colour::rgb(0x950909), 0.1617),
            (Colour::rgb(0x000), 0.7200),
        ],
    },
    Preset {
        id: 12,
        name: later("gradient.midnight_blurple"),
        angle: 48.17,
        dark: true,
        stops: &[
            (Colour::rgb(0x5348ca), 0.1121),
            (Colour::rgb(0x140730), 0.6192),
        ],
    },
    Preset {
        id: 13,
        name: later("gradient.mars"),
        angle: 170.82,
        dark: true,
        stops: &[
            (Colour::rgb(0x895240), 0.1461),
            (Colour::rgb(0x8f4343), 0.7462),
        ],
    },
    Preset {
        id: 14,
        name: later("gradient.dusk"),
        angle: 180.00,
        dark: true,
        stops: &[
            (Colour::rgb(0x665069), 0.1284),
            (Colour::rgb(0x91a3d1), 0.8599),
        ],
    },
    Preset {
        id: 15,
        name: later("gradient.under_the_sea"),
        angle: 179.14,
        dark: true,
        stops: &[
            (Colour::rgb(0x647962), 0.0191),
            (Colour::rgb(0x588575), 0.4899),
            (Colour::rgb(0x6a8482), 0.9635),
        ],
    },
    Preset {
        id: 16,
        name: later("gradient.memory_lane"),
        angle: 180.00,
        dark: false,
        stops: &[
            (Colour::rgb(0x7289da), 0.0400),
            (Colour::rgb(0x4e5d94), 0.9600),
        ],
    },
    Preset {
        id: 17,
        name: later("gradient.retro_storm"),
        angle: 148.71,
        dark: true,
        stops: &[
            (Colour::rgb(0x3a7ca1), 0.0564),
            (Colour::rgb(0x58579a), 0.2638),
            (Colour::rgb(0x58579a), 0.4992),
            (Colour::rgb(0x3a7ca1), 0.7312),
        ],
    },
    Preset {
        id: 18,
        name: later("gradient.neon_nights"),
        angle: 180.00,
        dark: true,
        stops: &[
            (Colour::rgb(0x01a89e), 0.0),
            (Colour::rgb(0x7d60ba), 0.5000),
            (Colour::rgb(0xb43898), 1.0),
        ],
    },
    Preset {
        id: 19,
        name: later("gradient.sepia"),
        angle: 69.98,
        dark: true,
        stops: &[
            (Colour::rgb(0x857664), 0.1414),
            (Colour::rgb(0x5b4421), 0.6035),
        ],
    },
    Preset {
        id: 20,
        name: later("gradient.strawberry_lemonade"),
        angle: 161.03,
        dark: true,
        stops: &[
            (Colour::rgb(0xaf1a6c), 0.1879),
            (Colour::rgb(0xc26b20), 0.4976),
            (Colour::rgb(0xe7a525), 0.8072),
        ],
    },
    Preset {
        id: 21,
        name: later("gradient.aurora"),
        angle: 239.16,
        dark: true,
        stops: &[
            (Colour::rgb(0x062053), 0.1039),
            (Colour::rgb(0x191fbb), 0.2687),
            (Colour::rgb(0x13929a), 0.4831),
            (Colour::rgb(0x218573), 0.6498),
            (Colour::rgb(0x051a81), 0.9250),
        ],
    },
    Preset {
        id: 22,
        name: later("gradient.blurple_twilight"),
        angle: 47.61,
        dark: true,
        stops: &[
            (Colour::rgb(0x2c3fe7), 0.1118),
            (Colour::rgb(0x261d83), 0.6454),
        ],
    },
    Preset {
        id: 23,
        name: later("gradient.vice_city_theme"),
        angle: 135.00,
        dark: true,
        stops: &[
            (Colour::rgb(0x4645ff), 0.0),
            (Colour::rgb(0xaf01f3), 0.3333),
            (Colour::rgb(0xff6698), 0.6667),
            (Colour::rgb(0xf89a03), 1.0),
        ],
    },
];
