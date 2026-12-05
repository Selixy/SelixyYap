// Découpe un texte en mots et en émojis : séquences ZWJ, variantes, drapeaux et tons de peau.
// Un émoji n'est retenu que si le bloc Twemoji en a l'image.

use super::pack::has;

const LONGEST: usize = 16;
const VARIATION: char = '\u{fe0f}';
const KEYCAP: char = '\u{20e3}';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece<'a> {
    Words(&'a str),
    Emoji(&'a str),
    Custom { name: &'a str, id: &'a str },
}

fn custom_length(text: &str) -> Option<(usize, &str, &str)> {
    let inner = text
        .strip_prefix("<a:")
        .or_else(|| text.strip_prefix("<:"))?;
    let end = inner.find('>')?;
    let (name, id) = inner[..end].split_once(':')?;
    let named = !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
    let numbered = !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit());
    (named && numbered).then(|| (text.len() - inner.len() + end + 1, name, id))
}

fn starts_emoji(text: &str) -> bool {
    let mut characters = text.chars();
    match (characters.next(), characters.next()) {
        (Some(first), _) if !first.is_ascii() => true,
        (Some(_), Some(next)) => next == VARIATION || next == KEYCAP,
        _ => false,
    }
}

fn emoji_length(text: &str) -> usize {
    if !starts_emoji(text) {
        return 0;
    }
    let mut best = 0;
    for (count, (index, character)) in text.char_indices().enumerate() {
        if count == LONGEST {
            break;
        }
        let end = index + character.len_utf8();
        if has(&text[..end]) {
            best = end;
        }
    }
    match text[best..].chars().next() {
        Some(VARIATION) if best > 0 => best + VARIATION.len_utf8(),
        _ => best,
    }
}

pub fn pieces(text: &str) -> Vec<Piece<'_>> {
    let mut found = Vec::new();
    let (mut start, mut at) = (0, 0);
    while let Some(next) = text[at..].chars().next() {
        if let Some((length, name, id)) = custom_length(&text[at..]) {
            if start < at {
                found.push(Piece::Words(&text[start..at]));
            }
            found.push(Piece::Custom { name, id });
            at += length;
            start = at;
            continue;
        }
        let length = emoji_length(&text[at..]);
        if length == 0 {
            at += next.len_utf8();
            continue;
        }
        if start < at {
            found.push(Piece::Words(&text[start..at]));
        }
        found.push(Piece::Emoji(&text[at..at + length]));
        at += length;
        start = at;
    }
    if start < text.len() {
        found.push(Piece::Words(&text[start..]));
    }
    found
}
