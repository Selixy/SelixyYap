use super::{
    flush,
    store::{SET_ASIDE, WRITE_AFTER, store},
};
use crate::{LAYOUT, Layout};

#[test]
fn changes_together_write_once_and_reading_writes_them_first() {
    let folder = tempfile::tempdir().expect("a folder");
    let root = folder.path();
    std::fs::write(root.join(LAYOUT), r#"{"theme": "sakura"}"#).expect("the layout");
    store(root, "members_hidden", true);
    store(root, "zoom", 1.25);
    let on_disk = std::fs::read_to_string(root.join(LAYOUT)).expect("the file");
    assert_eq!(on_disk, r#"{"theme": "sakura"}"#, "not yet written");
    let layout = Layout::read(root);
    assert!(layout.members_hidden);
    assert_eq!(layout.zoom, Some(1.25));
    assert_eq!(layout.theme.as_deref(), Some("sakura"), "the rest kept");
}

#[test]
fn a_file_that_isnt_a_layout_is_set_aside_not_overwritten() {
    let folder = tempfile::tempdir().expect("a folder");
    let root = folder.path();
    std::fs::write(root.join(LAYOUT), b"{\"theme\": \"sak").expect("the layout");
    store(root, "zoom", 1.25);
    flush(root);
    let aside = std::fs::read(root.join(SET_ASIDE)).expect("set aside");
    assert_eq!(aside, b"{\"theme\": \"sak");
    assert_eq!(Layout::read(root).zoom, Some(1.25));
}

#[test]
fn the_writer_writes_a_while_after_the_last_change() {
    let folder = tempfile::tempdir().expect("a folder");
    let root = folder.path();
    store(root, "zoom", 1.25);
    let written = (0..300).any(|_| {
        std::thread::sleep(WRITE_AFTER / 10);
        std::fs::read_to_string(root.join(LAYOUT)).is_ok_and(|file| file.contains("1.25"))
    });
    assert!(written);
}
