use super::{
    entry::{entry_enabled, write_entry},
    state::entry,
};

#[test]
fn writes_an_entry_that_starts_in_the_tray() {
    let config = tempfile::tempdir().unwrap();
    assert!(!entry_enabled(config.path()));
    let command = [
        "/opt/SelixyYap Builds/selixyyap".to_owned(),
        "--background".to_owned(),
        "--data-dir".to_owned(),
        "/home/a/100% $data".to_owned(),
    ];
    write_entry(config.path(), &command).unwrap();
    assert!(entry_enabled(config.path()));
    let text = std::fs::read_to_string(entry(config.path())).unwrap();
    assert!(text.contains(
        r#"Exec="/opt/SelixyYap Builds/selixyyap" --background --data-dir "/home/a/100%% \$data""#
    ));
    assert!(text.contains("Name=SelixyYap\n"));
}

#[test]
fn an_entry_a_desktop_turned_off_is_off() {
    let config = tempfile::tempdir().unwrap();
    write_entry(config.path(), &["selixyyap".to_owned()]).unwrap();
    let path = entry(config.path());
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, text.replace("enabled=true", "enabled=false")).unwrap();
    assert!(!entry_enabled(config.path()));
    std::fs::write(&path, "[Desktop Entry]\nHidden=true\n").unwrap();
    assert!(!entry_enabled(config.path()));
}
