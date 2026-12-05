use super::{folders, read};
use crate::{
    entry::write,
    protocol::linux::{
        SCHEMES,
        apply::{apply, enabled_in},
        lines::{default_line, with_line},
    },
};

const DISCORD: &str = SCHEMES[0];

#[test]
fn leaves_a_default_chosen_since() {
    let folders = folders();
    apply(&folders.list, &folders.previous, true).unwrap();
    let chosen = with_line(
        &read(&folders.list),
        DISCORD,
        Some("x-scheme-handler/discord=vesktop.desktop;"),
    );
    write(&folders.list, chosen.as_bytes()).unwrap();
    apply(&folders.list, &folders.previous, false).unwrap();
    assert_eq!(
        default_line(&read(&folders.list), DISCORD),
        Some("x-scheme-handler/discord=vesktop.desktop;")
    );
}

#[test]
fn writes_through_a_linked_list_and_never_replaces_one() {
    use std::os::unix::fs::PermissionsExt;
    let folders = folders();
    let dotfiles = folders.previous.with_file_name("dotfiles");
    std::fs::create_dir_all(&dotfiles).unwrap();
    std::fs::create_dir_all(folders.list.parent().unwrap()).unwrap();
    let target = dotfiles.join("mimeapps.list");
    std::fs::write(&target, "[Default Applications]\n").unwrap();
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).unwrap();
    std::os::unix::fs::symlink(&target, &folders.list).unwrap();
    apply(&folders.list, &folders.previous, true).unwrap();
    assert!(
        std::fs::symlink_metadata(&folders.list)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(enabled_in(&target));
    assert_eq!(
        std::fs::metadata(&target).unwrap().permissions().mode() & 0o777,
        0o600
    );

    let before = read(&target);
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o400)).unwrap();
    assert!(apply(&folders.list, &folders.previous, false).is_err());
    assert_eq!(read(&target), before);
    assert!(
        std::fs::symlink_metadata(&folders.list)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}
