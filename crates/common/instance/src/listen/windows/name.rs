use std::{os::windows::ffi::OsStrExt, path::Path};

pub(super) fn name(root: &Path) -> Vec<u16> {
    let root = std::path::absolute(root).unwrap_or_else(|_| root.to_owned());
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for unit in root.as_os_str().encode_wide() {
        let unit = char::from_u32(unit.into()).map_or(unit, |c| c.to_ascii_lowercase() as u16);
        for byte in unit.to_le_bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("Local\\selixyyap-{hash:016x}")
        .encode_utf16()
        .chain([0])
        .collect()
}
