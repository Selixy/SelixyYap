pub(crate) fn icon_png() -> Option<&'static [u8]> {
    const ICON: &[u8] = include_bytes!("../../../../../../../packaging/windows/selixyyap.ico");
    let count = u16::from_le_bytes(ICON.get(4..6)?.try_into().ok()?);
    (0..usize::from(count)).find_map(|index| {
        let entry = ICON.get(6 + index * 16..)?.get(..16)?;
        if entry[0] != 0 {
            return None;
        }
        let size = u32::from_le_bytes(entry[8..12].try_into().ok()?) as usize;
        let start = u32::from_le_bytes(entry[12..16].try_into().ok()?) as usize;
        ICON.get(start..start.checked_add(size)?)
    })
}

pub(crate) fn file_uri(path: &str) -> String {
    use std::fmt::Write as _;

    let mut uri = String::from("file:///");
    for byte in path.bytes() {
        match byte {
            b'\\' => uri.push('/'),
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' | b':' => {
                uri.push(char::from(byte));
            }
            _ => {
                let _ = write!(uri, "%{byte:02X}");
            }
        }
    }
    uri
}

pub(crate) fn xml_text(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\t' | '\n' | '\r' => escaped.push(c),
            c if c < ' ' => {}
            c => escaped.push(c),
        }
    }
    escaped
}
