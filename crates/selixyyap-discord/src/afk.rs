use crate::{
    settings::{message, put_bytes, put_varint, without},
    soundboard::{decode, encode},
};

const VOICE_AND_VIDEO: u64 = 5;
const VOICE_AFK_TIMEOUT: u64 = 6;

pub fn write_timeout(current: &str, seconds: u64) -> String {
    let data = decode(current);
    let voice = message(&data, VOICE_AND_VIDEO).unwrap_or_default();
    let mut wrapper = Vec::new();
    put_varint(&mut wrapper, 1 << 3);
    put_varint(&mut wrapper, seconds);
    let mut voice = without(voice, VOICE_AFK_TIMEOUT);
    put_bytes(&mut voice, VOICE_AFK_TIMEOUT, &wrapper);
    let mut settings = Vec::new();
    put_bytes(&mut settings, VOICE_AND_VIDEO, &voice);
    encode(&settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::read;

    #[test]
    fn writes_the_timeout_keeping_the_rest_of_voice_and_video() {
        let current = crate::soundboard::write_volume("", 42.5);
        let written = write_timeout(&current, 300);
        assert_eq!(read(&written).afk_timeout, Some(300));
        assert_eq!(
            crate::soundboard::read_settings(&written).volume,
            Some(42.5)
        );
        assert_eq!(read(&write_timeout(&written, 120)).afk_timeout, Some(120));
    }
}
