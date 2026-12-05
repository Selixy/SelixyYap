use base64::Engine;

use crate::settings::{Field, VARINT, fields, message, put_bytes, put_varint, without};

pub(crate) const APPEARANCE: u64 = 13;
const THEME: u64 = 1;
const CLIENT_THEME: u64 = 3;
const PRESET: u64 = 2;
const CUSTOM: u64 = 4;
const CUSTOM_COLOURS: u64 = 1;
const CUSTOM_STOPS: u64 = 2;
const CUSTOM_ANGLE: u64 = 3;
const CUSTOM_BASE_MIX: u64 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Standard {
    Ash,
    Light,
    Dark,
    Onyx,
}

impl Standard {
    fn proto(self) -> u64 {
        match self {
            Standard::Ash => 1,
            Standard::Light => 2,
            Standard::Dark => 3,
            Standard::Onyx => 4,
        }
    }

    fn from_proto(value: u64) -> Self {
        match value {
            2 => Standard::Light,
            3 => Standard::Dark,
            4 => Standard::Onyx,
            _ => Standard::Ash,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CustomTheme {
    pub colours: Vec<String>,
    pub stops: Vec<f32>,
    pub angle: i32,
    pub base_mix: i32,
}

impl Eq for CustomTheme {}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ClientTheme {
    Preset(u32),
    Custom(CustomTheme),
}

pub fn read(encoded: &str) -> Option<Option<ClientTheme>> {
    let data = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .ok()?;
    let appearance = message(&data, APPEARANCE)?;
    let Some(settings) = message(appearance, CLIENT_THEME) else {
        return Some(None);
    };
    if let Some(custom) = message(settings, CUSTOM).map(custom_theme)
        && !custom.colours.is_empty()
    {
        return Some(Some(ClientTheme::Custom(custom)));
    }
    let preset = message(settings, PRESET).and_then(|wrapper| {
        fields(wrapper).find_map(|(number, value)| match value {
            Field::Varint(id) if number == 1 => u32::try_from(id).ok(),
            _ => None,
        })
    });
    let preset = preset.or_else(|| message(settings, PRESET).map(|_| 0));
    Some(preset.map(ClientTheme::Preset))
}

pub fn read_standard(encoded: &str) -> Option<Standard> {
    let data = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .ok()?;
    let appearance = message(&data, APPEARANCE)?;
    let theme = fields(appearance).find_map(|(number, value)| match value {
        Field::Varint(theme) if number == THEME => Some(theme),
        _ => None,
    });
    Some(Standard::from_proto(theme.unwrap_or_default()))
}

pub fn write(appearance: &[u8], standard: Standard, client: Option<&ClientTheme>) -> Vec<u8> {
    let settings = message(appearance, CLIENT_THEME).unwrap_or_default();
    let mut settings = without(&without(settings, PRESET), CUSTOM);
    match client {
        Some(ClientTheme::Preset(id)) => {
            let mut wrapper = Vec::new();
            if *id != 0 {
                put_varint(&mut wrapper, 1 << 3 | VARINT);
                put_varint(&mut wrapper, u64::from(*id));
            }
            put_bytes(&mut settings, PRESET, &wrapper);
        }
        Some(ClientTheme::Custom(custom)) => {
            put_bytes(&mut settings, CUSTOM, &write_custom(custom));
        }
        None => {}
    }
    let mut appearance = without(&without(appearance, THEME), CLIENT_THEME);
    put_varint(&mut appearance, THEME << 3 | VARINT);
    put_varint(&mut appearance, standard.proto());
    if !settings.is_empty() {
        put_bytes(&mut appearance, CLIENT_THEME, &settings);
    }
    appearance
}

fn write_custom(custom: &CustomTheme) -> Vec<u8> {
    let mut written = Vec::new();
    for colour in &custom.colours {
        put_bytes(&mut written, CUSTOM_COLOURS, colour.as_bytes());
    }
    if !custom.stops.is_empty() {
        let packed: Vec<u8> = custom
            .stops
            .iter()
            .flat_map(|stop| stop.to_le_bytes())
            .collect();
        put_bytes(&mut written, CUSTOM_STOPS, &packed);
    }
    for (number, value) in [
        (CUSTOM_ANGLE, custom.angle),
        (CUSTOM_BASE_MIX, custom.base_mix),
    ] {
        if value != 0 {
            put_varint(&mut written, number << 3 | VARINT);
            put_varint(&mut written, i64::from(value) as u64);
        }
    }
    written
}

fn custom_theme(data: &[u8]) -> CustomTheme {
    let mut theme = CustomTheme::default();
    for (number, value) in fields(data) {
        match (number, value) {
            (CUSTOM_COLOURS, Field::Bytes(text)) => {
                theme
                    .colours
                    .push(String::from_utf8_lossy(text).into_owned());
            }
            (CUSTOM_STOPS, Field::Bytes(packed)) => {
                theme.stops.extend(
                    packed
                        .chunks_exact(4)
                        .map(|bytes| f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
                );
            }
            (CUSTOM_STOPS, Field::Fixed32(bits)) => theme.stops.push(f32::from_bits(bits)),
            (CUSTOM_ANGLE, Field::Varint(angle)) => theme.angle = angle as i32,
            (CUSTOM_BASE_MIX, Field::Varint(mix)) => theme.base_mix = mix as i32,
            _ => {}
        }
    }
    theme
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(bytes: &[u8]) -> String {
        base64::engine::general_purpose::STANDARD.encode(bytes)
    }

    fn apply(current: &str, standard: Standard, client: Option<&ClientTheme>) -> String {
        let data = base64::engine::general_purpose::STANDARD
            .decode(current)
            .unwrap_or_default();
        let appearance = message(&data, APPEARANCE).unwrap_or_default();
        crate::display_settings::encode(
            crate::display_settings::Part::Appearance,
            &write(appearance, standard, client),
        )
    }

    #[test]
    fn reads_a_preset() {
        let settings = [106, 6, 26, 4, 18, 2, 8, 9];
        assert_eq!(read(&encoded(&settings)), Some(Some(ClientTheme::Preset(9))));
    }

    #[test]
    fn reads_the_first_preset_whose_value_is_left_out() {
        let settings = [106, 4, 26, 2, 18, 0];
        assert_eq!(read(&encoded(&settings)), Some(Some(ClientTheme::Preset(0))));
    }

    #[test]
    fn reads_no_theme_and_no_word() {
        assert_eq!(read(&encoded(&[106, 2, 8, 1])), Some(None));
        assert_eq!(read(&encoded(&[90, 0])), None);
    }

    #[test]
    fn reads_a_custom_gradient() {
        let mut custom = vec![10, 7];
        custom.extend(b"#9a53ff");
        custom.extend([10, 7]);
        custom.extend(b"#140730");
        custom.extend([18, 8]);
        custom.extend(10.0f32.to_le_bytes());
        custom.extend(90.0f32.to_le_bytes());
        custom.extend([24, 135, 1, 32, 40]);
        let mut theme = vec![34, custom.len() as u8];
        theme.extend(&custom);
        let mut appearance = vec![26, theme.len() as u8];
        appearance.extend(&theme);
        let mut settings = vec![106, appearance.len() as u8];
        settings.extend(&appearance);
        assert_eq!(
            read(&encoded(&settings)),
            Some(Some(ClientTheme::Custom(CustomTheme {
                colours: vec!["#9a53ff".into(), "#140730".into()],
                stops: vec![10.0, 90.0],
                angle: 135,
                base_mix: 40,
            })))
        );
    }

    #[test]
    fn writes_the_theme_and_keeps_the_rest_of_appearance() {
        let current = encoded(&[106, 6, 8, 4, 96, 4, 120, 1]);
        let written = apply(&current, Standard::Light, Some(&ClientTheme::Preset(9)));
        assert_eq!(read_standard(&written), Some(Standard::Light));
        assert_eq!(read(&written), Some(Some(ClientTheme::Preset(9))));
        let data = base64::engine::general_purpose::STANDARD
            .decode(&written)
            .unwrap();
        let appearance = message(&data, APPEARANCE).unwrap();
        assert!(fields(appearance).any(|(number, _)| number == 12));
        assert!(fields(appearance).any(|(number, _)| number == 15));
        let cleared = apply(&written, Standard::Dark, None);
        assert_eq!(read_standard(&cleared), Some(Standard::Dark));
        assert_eq!(read(&cleared), Some(None));
    }

    #[test]
    fn writes_the_first_preset_and_a_custom_gradient_as_they_read() {
        let first = apply("", Standard::Light, Some(&ClientTheme::Preset(0)));
        assert_eq!(read(&first), Some(Some(ClientTheme::Preset(0))));
        let custom = ClientTheme::Custom(CustomTheme {
            colours: vec!["#9a53ff".into(), "#140730".into()],
            stops: vec![10.0, 90.0],
            angle: 135,
            base_mix: 74,
        });
        let written = apply("", Standard::Ash, Some(&custom));
        assert_eq!(read(&written), Some(Some(custom)));
        assert_eq!(read_standard(&written), Some(Standard::Ash));
    }
}
