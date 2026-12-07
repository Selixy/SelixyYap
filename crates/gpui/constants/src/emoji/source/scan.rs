// Trouve les émojis d'un texte : personnalisés (`<:nom:id>`), puis Unicode connus de Twemoji
// (séquences ZWJ, variantes, drapeaux, tons de peau). Un texte sans émoji n'alloue rien.

use std::ops::Range;

use crate::emoji::pack::has;

const LONGEST: usize = 16;
const VARIATION: char = '\u{fe0f}';
const KEYCAP: char = '\u{20e3}';

fn custom_length(text: &str) -> Option<(usize, &str)> {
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
    (named && numbered).then(|| (text.len() - inner.len() + end + 1, id))
}

fn starts_emoji(text: &str) -> bool {
    let mut characters = text.chars();
    match (characters.next(), characters.next()) {
        (Some('©' | '®' | '\u{203c}'..='\u{3299}' | '\u{1f000}'..), _) => true,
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

pub(super) fn scan(text: &str, mut each: impl FnMut(Range<usize>, Option<&str>)) {
    if text.is_ascii() && !text.contains("<:") && !text.contains("<a:") {
        return;
    }
    let mut at = 0;
    while let Some(next) = text[at..].chars().next() {
        let (length, custom) = match custom_length(&text[at..]) {
            Some((length, id)) => (length, Some(id)),
            None => (emoji_length(&text[at..]), None),
        };
        if length > 0 {
            each(at..at + length, custom);
        }
        at += length.max(next.len_utf8());
    }
}
