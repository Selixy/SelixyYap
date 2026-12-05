pub fn colours(key: &str) -> Vec<u32> {
    key.split(',')
        .filter_map(|hex| u32::from_str_radix(hex.trim().trim_start_matches('#'), 16).ok())
        .collect()
}

pub fn spread(colours: &[u32]) -> [u32; 5] {
    let (Some(&first), Some(&last)) = (colours.first(), colours.last()) else {
        return [0; 5];
    };
    std::array::from_fn(|index| {
        let at = index as f32 / 4.0 * (colours.len() - 1) as f32;
        let low = at.floor() as usize;
        let (from, to) = (
            colours.get(low).copied().unwrap_or(first),
            colours.get(low + 1).copied().unwrap_or(last),
        );
        blend(from, to, at.fract())
    })
}

pub fn blend(from: u32, to: u32, share: f32) -> u32 {
    let channel = |shift: u32| {
        let (a, b) = (((from >> shift) & 255) as f32, ((to >> shift) & 255) as f32);
        ((a + (b - a) * share) as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}

pub fn parse(code: &str) -> Option<u32> {
    let hex = code.trim().trim_start_matches('#');
    (hex.len() == 6)
        .then(|| u32::from_str_radix(hex, 16).ok())
        .flatten()
}
