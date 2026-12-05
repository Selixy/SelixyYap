// Les couleurs de chaque présence, relevées sur le client web de Discord,
// pour un thème sombre puis pour un thème clair.

use super::DotInk;

pub fn dot_color(ink: DotInk, dark: bool) -> Option<u32> {
    let (night, day) = match ink {
        DotInk::Ground => return None,
        DotInk::Live => (0x45a366, 0x24934e),
        DotInk::Idle => (0xffc04e, 0xfaaa00),
        DotInk::Busy => (0xda3e44, 0xd22d39),
        DotInk::Faint => (0x84858d, 0x5f606a),
    };
    Some(if dark { night } else { day })
}
