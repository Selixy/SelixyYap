use super::super::weights::PHONE_DIGITS;

pub(super) fn number(text: &str) -> Option<String> {
    let only = text
        .chars()
        .all(|char| char.is_ascii_digit() || " +-().".contains(char));
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    if !only || digits.len() < PHONE_DIGITS {
        return None;
    }
    match digits.strip_prefix('0') {
        Some(rest) if digits.len() == 10 => Some(format!("33{rest}")),
        _ => Some(digits),
    }
}

pub(super) fn plain(text: &str) -> String {
    let lower: String = text
        .to_lowercase()
        .chars()
        .map(|char| match char {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            char if char.is_alphanumeric() => char,
            _ => ' ',
        })
        .collect();
    lower.split_whitespace().collect::<Vec<_>>().join(" ")
}
