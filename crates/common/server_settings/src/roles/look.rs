use selixyyap_core::application::DEFAULT_ROLE_COLOR;

pub fn role_colour(colour: u32) -> u32 {
    if colour == 0 {
        DEFAULT_ROLE_COLOR
    } else {
        colour
    }
}

pub fn hex_colour(text: &str) -> Option<u32> {
    let hex = text.trim();
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}
