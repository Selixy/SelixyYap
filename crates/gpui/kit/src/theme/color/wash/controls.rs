use gpui::Hsla;

use crate::rgb_color;

const INFO_ICON: u32 = 0x87b4f5;
const SHADE: u32 = 0x000000;
const INPUT_SHADE: f32 = 0.1216;
const RADIO_SHADE: f32 = 0.08;
const RADIO_EDGE: u32 = 0x97979f;
const RADIO_EDGE_REST: f32 = 0.64;
const RADIO_EDGE_CHOSEN: f32 = 0.12;
const SWITCH_EDGE_OFF: f32 = 0.2;

pub fn input_ground_color() -> Hsla {
    rgb_color(SHADE).opacity(INPUT_SHADE)
}

pub fn radio_ground_color() -> Hsla {
    rgb_color(SHADE).opacity(RADIO_SHADE)
}

pub fn radio_edge_color(chosen: bool) -> Hsla {
    rgb_color(RADIO_EDGE).opacity(if chosen {
        RADIO_EDGE_CHOSEN
    } else {
        RADIO_EDGE_REST
    })
}

pub fn info_icon_color() -> Hsla {
    rgb_color(INFO_ICON)
}

pub fn switch_edge_color(on: bool) -> Hsla {
    rgb_color(RADIO_EDGE).opacity(if on {
        RADIO_EDGE_CHOSEN
    } else {
        SWITCH_EDGE_OFF
    })
}
