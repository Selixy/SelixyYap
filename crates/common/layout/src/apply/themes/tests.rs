use selixyyap_core::theme::DEFAULT;

use crate::{LAYOUT, Layout, Themes};

#[test]
fn a_layout_without_a_known_theme_shows_the_default() {
    let folder = tempfile::tempdir().unwrap();
    let shown = || {
        Themes::read(&Layout::read(folder.path()))
            .chosen_id()
            .to_owned()
    };
    assert_eq!(shown(), DEFAULT.id);
    std::fs::write(folder.path().join(LAYOUT), r#"{"theme": "gone"}"#).unwrap();
    assert_eq!(shown(), DEFAULT.id);
    std::fs::write(folder.path().join(LAYOUT), r#"{"theme": "discord-onyx"}"#).unwrap();
    assert_eq!(shown(), "discord-onyx");
}
