use base64::Engine;

use crate::client_theme::APPEARANCE;
use crate::settings::{Field, VARINT, fields, message, put_varint, without};

const DEVELOPER_MODE: u64 = 2;

fn decode(encoded: &str) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .unwrap_or_default()
}

pub fn read(encoded: &str) -> Option<bool> {
    let data = decode(encoded);
    let appearance = message(&data, APPEARANCE)?;
    Some(fields(appearance).any(|(number, value)| {
        number == DEVELOPER_MODE && matches!(value, Field::Varint(on) if on != 0)
    }))
}

pub fn write(current: &[u8], on: bool) -> Vec<u8> {
    let mut appearance = without(current, DEVELOPER_MODE);
    if on {
        put_varint(&mut appearance, DEVELOPER_MODE << 3 | VARINT);
        put_varint(&mut appearance, 1);
    }
    appearance
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(bytes: &[u8]) -> String {
        base64::engine::general_purpose::STANDARD.encode(bytes)
    }

    fn apply(current: &str, on: bool) -> String {
        let data = decode(current);
        let appearance = message(&data, APPEARANCE).unwrap_or_default();
        crate::display_settings::encode(
            crate::display_settings::Part::Appearance,
            &write(appearance, on),
        )
    }

    #[test]
    fn reads_the_mode_where_the_settings_have_an_appearance() {
        assert_eq!(read(&encoded(&[106, 2, 16, 1])), Some(true));
        assert_eq!(read(&encoded(&[106, 2, 8, 1])), Some(false));
        assert_eq!(read(&encoded(&[90, 0])), None);
    }

    #[test]
    fn writes_the_mode_keeping_the_rest_of_the_appearance() {
        let current = encoded(&[106, 6, 8, 2, 16, 1, 26, 0]);
        let off = apply(&current, false);
        assert_eq!(read(&off), Some(false));
        assert_eq!(decode(&off), [106, 4, 8, 2, 26, 0]);
        let on = apply(&off, true);
        assert_eq!(read(&on), Some(true));
        assert_eq!(decode(&on), [106, 6, 8, 2, 26, 0, 16, 1]);
        assert_eq!(decode(&apply("", true)), [106, 2, 16, 1]);
    }
}
