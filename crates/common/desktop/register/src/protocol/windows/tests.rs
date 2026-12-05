use std::path::Path;

use super::{
    COMMAND,
    command::{command_line, is_ours},
    links::{enabled, set},
    registry::query_string,
};

#[test]
fn recognises_its_own_registered_command() {
    assert!(is_ours(
        r#""C:\Apps\SelixyYap\selixyyap.exe" --open-link "%1""#
    ));
    assert!(is_ours(r#""C:\Apps\SelixyYap\selixyyap.exe" "%1""#));
    assert!(!is_ours(r#""C:\Apps\Discord\Discord.exe" "%1""#));
    assert_eq!(
        command_line(&[r"C:\Apps\SelixyYap\selixyyap.exe".into()]),
        r#""C:\Apps\SelixyYap\selixyyap.exe" --open-link "%1""#
    );
}

#[test]
#[ignore = "writes the current user's Classes key"]
fn claims_and_restores_the_discord_protocol() {
    let previous = query_string(COMMAND, None);
    set(Path::new("."), true).unwrap();
    assert!(enabled(Path::new(".")));
    set(Path::new("."), false).unwrap();
    assert!(!enabled(Path::new(".")));
    assert_eq!(query_string(COMMAND, None), previous);
}
