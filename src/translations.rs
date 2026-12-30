macro_rules! texts {
    ($($code:literal),* $(,)?) => {
        &[$((
            $code,
            include_str!(concat!(
                "../translations/",
                $code,
                "/LC_MESSAGES/selixyyap-ui.po",
            )),
        )),*]
    };
}

pub const TEXTS: &[(&str, &str)] = texts![
    "bg", "cs", "da", "de", "el", "en", "en-GB", "en-US", "es-419", "es-ES", "fi", "fr", "hi",
    "hr", "hu", "id", "it", "ja", "ko", "lt", "nl", "no", "pl", "pt-BR", "ro", "ru", "sv-SE", "th",
    "tr", "uk", "vi", "zh-CN", "zh-TW",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_is_built_in() {
        let mut folders: Vec<String> = std::fs::read_dir("translations")
            .unwrap()
            .flatten()
            .filter(|entry| entry.path().is_dir())
            .map(|entry| entry.file_name().into_string().unwrap())
            .collect();
        folders.sort();
        let mut built_in: Vec<&str> = TEXTS.iter().map(|(code, _)| *code).collect();
        built_in.sort_unstable();
        assert_eq!(built_in, folders);
    }
}
