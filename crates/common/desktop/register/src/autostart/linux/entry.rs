use std::path::Path;

use selixyyap_instance::APP_ID;

use super::state::entry;
use crate::entry::{quoted, write};

pub(super) fn entry_enabled(config: &Path) -> bool {
    std::fs::read_to_string(entry(config)).is_ok_and(|entry| {
        !entry.lines().any(|line| {
            matches!(
                line.replace(' ', "").as_str(),
                "Hidden=true" | "X-GNOME-Autostart-enabled=false"
            )
        })
    })
}

pub(super) fn write_entry(config: &Path, command: &[String]) -> std::io::Result<()> {
    let exec: Vec<String> = command.iter().map(|argument| quoted(argument)).collect();
    let text = format!(
        "[Desktop Entry]\nType=Application\nName=SelixyYap\n\
         Comment=Starts SelixyYap in the system tray when you sign in\n\
         Exec={}\nIcon={}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
        exec.join(" "),
        APP_ID,
    );
    write(&entry(config), text.as_bytes())
}
