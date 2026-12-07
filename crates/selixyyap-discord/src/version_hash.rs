use std::sync::OnceLock;

const KEY: &[u8] = br#""VERSION_HASH":""#;
const SHOWN: usize = 7;
static HASH: OnceLock<String> = OnceLock::new();

pub fn version_hash() -> Option<&'static str> {
    HASH.get().map(String::as_str)
}

pub(crate) fn learn_version_hash(page: &[u8]) -> bool {
    match short_hash(page) {
        Some(hash) => {
            let _ = HASH.set(hash);
            true
        }
        None => false,
    }
}

fn short_hash(page: &[u8]) -> Option<String> {
    let at = page.windows(KEY.len()).position(|window| window == KEY)?;
    let hash = page.get(at + KEY.len()..at + KEY.len() + SHOWN)?;
    hash.iter()
        .all(u8::is_ascii_hexdigit)
        .then(|| String::from_utf8_lossy(hash).into_owned())
}

#[cfg(test)]
mod tests {
    use super::short_hash;

    #[test]
    fn reads_the_first_seven_characters_of_the_web_pages_hash() {
        let page = br#"{"VERSION_HASH":"20bac4c73309a0f3"}"#;
        assert_eq!(short_hash(page).as_deref(), Some("20bac4c"));
        assert_eq!(short_hash(br#"{"VERSION_HASH":"20ba"#), None);
        assert_eq!(short_hash(br#"{"VERSION_HASH":""}   "#), None);
    }
}
