use std::path::PathBuf;

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn files(list: &str) -> Vec<PathBuf> {
    list.lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.strip_prefix("file://"))
        .filter_map(|rest| rest.strip_prefix("localhost").or(Some(rest)))
        .filter(|path| path.starts_with('/'))
        .filter_map(percent_decode)
        .map(PathBuf::from)
        .filter(|path| path.is_file())
        .collect()
}

pub(in crate::paste) fn percent_decode(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        if byte == b'%' {
            let hex = std::str::from_utf8(tail.get(..2)?).ok()?;
            bytes.push(u8::from_str_radix(hex, 16).ok()?);
            rest = &tail[2..];
        } else {
            bytes.push(byte);
            rest = tail;
        }
    }
    String::from_utf8(bytes).ok()
}
