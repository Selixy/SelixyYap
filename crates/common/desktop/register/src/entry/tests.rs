use std::path::Path;

use selixyyap_instance::APP_ID;

use super::{
    install::{ENTRY, ICON, install_in},
    write,
};

const IMAGE: &str = "/home/a/Apps/SelixyYap 0.4.AppImage";

fn entry_in(data: &Path) -> String {
    std::fs::read_to_string(data.join(format!("applications/{APP_ID}.desktop"))).unwrap()
}

#[test]
fn an_appimage_adds_its_entry_and_icon() {
    let data = tempfile::tempdir().unwrap();
    assert!(install_in(data.path(), &[], Path::new(IMAGE)).unwrap());
    let text = entry_in(data.path());
    assert!(text.contains(&format!(
        "\nTryExec={IMAGE}\nExec=\"{IMAGE}\" --open-link %u\n"
    )));
    assert!(text.contains("\nMimeType=x-scheme-handler/selixyyap;\n"));
    assert!(text.contains(&format!("\nIcon={APP_ID}\n")));
    let icon = data
        .path()
        .join(format!("icons/hicolor/scalable/apps/{APP_ID}.svg"));
    assert_eq!(std::fs::read(&icon).unwrap(), ICON);
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(icon).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o644);
    assert!(!install_in(data.path(), &[], Path::new(IMAGE)).unwrap());
}

#[test]
fn a_moved_appimage_updates_its_entry() {
    let data = tempfile::tempdir().unwrap();
    install_in(data.path(), &[], Path::new("/tmp/SelixyYap.AppImage")).unwrap();
    assert!(install_in(data.path(), &[], Path::new(IMAGE)).unwrap());
    assert!(entry_in(data.path()).contains(&format!("\nExec=\"{IMAGE}\" --open-link %u\n")));
}

#[test]
fn a_package_or_a_manager_keeps_its_own_entry() {
    let data = tempfile::tempdir().unwrap();
    let system = tempfile::tempdir().unwrap();
    let package = system.path().join(format!("applications/{APP_ID}.desktop"));
    write(&package, ENTRY.as_bytes()).unwrap();
    let system = [system.path().to_owned()];
    assert!(!install_in(data.path(), &system, Path::new(IMAGE)).unwrap());

    let gear_lever = data.path().join("applications/selixyyap.desktop");
    write(
        &gear_lever,
        format!("[Desktop Entry]\nExec=\"{IMAGE}\"\n").as_bytes(),
    )
    .unwrap();
    assert!(!install_in(data.path(), &[], Path::new(IMAGE)).unwrap());
    assert!(
        !data
            .path()
            .join(format!("applications/{APP_ID}.desktop"))
            .exists()
    );
}
