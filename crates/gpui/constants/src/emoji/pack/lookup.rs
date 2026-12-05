use std::fmt::Write;

include!(concat!(env!("OUT_DIR"), "/twemoji_index.rs"));

static BLOB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/twemoji.bin"));

const VARIATION: &str = "-fe0f";

fn name_of(emoji: &str) -> String {
    let mut name = String::with_capacity(emoji.len() * 3);
    for character in emoji.chars() {
        if !name.is_empty() {
            name.push('-');
        }
        write!(name, "{:x}", character as u32).ok();
    }
    name
}

fn entry(name: &str) -> Option<&'static [u8]> {
    let at = ENTRIES
        .binary_search_by(|(found, _, _)| (*found).cmp(name))
        .ok()?;
    let (_, start, length) = ENTRIES[at];
    BLOB.get(start..start + length)
}

pub(crate) fn png(emoji: &str) -> Option<&'static [u8]> {
    let name = name_of(emoji);
    entry(&name).or_else(|| entry(&name.replace(VARIATION, "")))
}

pub fn has(emoji: &str) -> bool {
    png(emoji).is_some()
}
