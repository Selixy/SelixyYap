// Le thème d'une fiche suit la clarté de sa couleur primaire, comme le client web de Discord.

const HALF: u32 = 127_500;

pub fn light_profile(primary: u32) -> bool {
    let (red, green, blue) = ((primary >> 16) & 255, (primary >> 8) & 255, primary & 255);
    299 * red + 587 * green + 114 * blue >= HALF
}

#[cfg(test)]
mod tests {
    use super::light_profile;

    #[test]
    fn a_pale_primary_makes_a_light_profile() {
        assert!(light_profile(0xf5e6ff));
        assert!(light_profile(0xffffff));
    }

    #[test]
    fn a_deep_primary_keeps_the_dark_profile() {
        assert!(!light_profile(0x361657));
        assert!(!light_profile(0x000000));
    }
}
