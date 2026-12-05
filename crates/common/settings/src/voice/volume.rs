use selixyyap_layout::Voice;

pub fn set_volume(voice: &mut Voice, input: bool, value: u32) -> (&'static str, u8) {
    let value = value.min(if input { 100 } else { 200 }) as u8;
    let (kept, key) = if input {
        (&mut voice.microphone_volume, "microphone_volume")
    } else {
        (&mut voice.speaker_volume, "speaker_volume")
    };
    *kept = Some(value);
    voice.play_volumes();
    (key, value)
}

pub fn set_sound_volume(voice: &mut Voice, value: u32) -> u8 {
    let value = value.min(200) as u8;
    voice.sound_volume = Some(value);
    value
}
