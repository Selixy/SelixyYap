use std::{io, path::Path};

use selixyyap_desktop_launch::OPEN_LINK;

use super::{SELIXYYAP_COMMAND, SELIXYYAP_ICON, SELIXYYAP_PROTOCOL, registry::set_string};
use crate::{
    protocol::api::command,
    quote::{windows_argument, windows_program},
};

pub(super) fn register_selixyyap(root: &Path, ours: &str) -> io::Result<()> {
    set_string(SELIXYYAP_PROTOCOL, None, "URL:SelixyYap Protocol")?;
    set_string(SELIXYYAP_PROTOCOL, Some("URL Protocol"), "")?;
    let program = command(root)?
        .into_iter()
        .next()
        .ok_or_else(|| io::Error::other("SelixyYap's own path is unavailable"))?;
    set_string(
        SELIXYYAP_ICON,
        None,
        &format!("{},0", windows_argument(&program)),
    )?;
    set_string(SELIXYYAP_COMMAND, None, ours)
}

pub(super) fn command_line(command: &[String]) -> String {
    let mut line: Vec<String> = command
        .iter()
        .enumerate()
        .map(|(at, argument)| match at {
            0 => windows_program(argument),
            _ => windows_argument(argument),
        })
        .collect();
    line.extend([OPEN_LINK.to_owned(), "\"%1\"".to_owned()]);
    line.join(" ")
}

pub(super) fn is_ours(command: &str) -> bool {
    let command = command.to_ascii_lowercase();
    command.contains("selixyyap.exe") && command.contains("%1")
}
