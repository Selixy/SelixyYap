use std::{io, path::Path};

pub const LAYOUT: &str = "layout.json";

pub fn write(root: &Path, bytes: &[u8]) -> io::Result<()> {
    crate::private::folder(root)?;
    let beside = root.join("layout.json.tmp");
    crate::private::write(&beside, bytes)?;
    std::fs::rename(&beside, root.join(LAYOUT))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_layout_is_replaced_whole() {
        let folder = tempfile::tempdir().expect("a folder");
        super::write(folder.path(), b"{\"a\": 1}").expect("written");
        super::write(folder.path(), b"{\"a\": 2}").expect("written again");
        let kept = std::fs::read(folder.path().join(super::LAYOUT)).expect("kept");
        assert_eq!(kept, b"{\"a\": 2}");
        assert!(!folder.path().join("layout.json.tmp").exists());
    }
}
