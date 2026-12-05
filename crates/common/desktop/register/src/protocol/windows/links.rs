use std::{io, path::Path};

use windows_sys::Win32::{
    Foundation::ERROR_FILE_NOT_FOUND,
    System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegDeleteKeyW},
};

use super::{
    BACKUP, COMMAND, HAD_COMMAND, HAD_URL_PROTOCOL, PREVIOUS_COMMAND, PROTOCOL,
    command::{command_line, is_ours, register_selixyyap},
    registry::{checked, delete_value, query_string, query_value, set_string, set_value, wide},
};
use crate::protocol::api::command;

pub fn enabled(root: &Path) -> bool {
    let Some(current) = query_string(COMMAND, None) else {
        return false;
    };
    command(root).is_ok_and(|command| command_line(&command) == current)
}

pub fn set(root: &Path, enabled: bool) -> io::Result<()> {
    let ours = command_line(&command(root)?);
    let current = query_string(COMMAND, None);
    match enabled {
        true => {
            if current.as_deref() != Some(ours.as_str()) && !current.as_deref().is_some_and(is_ours)
            {
                set_string(
                    BACKUP,
                    Some(HAD_COMMAND),
                    if current.is_some() { "1" } else { "0" },
                )?;
                let (previous, kind) = query_value(COMMAND, None).unwrap_or_default();
                set_value(BACKUP, Some(PREVIOUS_COMMAND), &previous, kind.max(REG_SZ))?;
                set_string(
                    BACKUP,
                    Some(HAD_URL_PROTOCOL),
                    if query_string(PROTOCOL, Some("URL Protocol")).is_some() {
                        "1"
                    } else {
                        "0"
                    },
                )?;
            }
            register_selixyyap(root, &ours)?;
            if query_string(PROTOCOL, Some("URL Protocol")).is_none() {
                set_string(PROTOCOL, Some("URL Protocol"), "")?;
            }
            set_string(COMMAND, None, &ours)
        }
        false => {
            if current.as_deref().is_some_and(is_ours) {
                match query_string(BACKUP, Some(HAD_COMMAND)).as_deref() {
                    Some("1") => {
                        let (previous, kind) =
                            query_value(BACKUP, Some(PREVIOUS_COMMAND)).unwrap_or_default();
                        set_value(COMMAND, None, &previous, kind.max(REG_SZ))?;
                    }
                    _ => delete_value(COMMAND, None)?,
                }
                if query_string(BACKUP, Some(HAD_URL_PROTOCOL)).as_deref() == Some("0") {
                    delete_value(PROTOCOL, Some("URL Protocol"))?;
                }
            }
            match unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, wide(BACKUP).as_ptr()) } {
                ERROR_FILE_NOT_FOUND => Ok(()),
                status => checked(status),
            }
        }
    }
}

pub fn refresh(root: &Path) -> io::Result<()> {
    if query_string(BACKUP, Some(HAD_COMMAND)).is_some()
        && query_string(COMMAND, None).as_deref().is_some_and(is_ours)
    {
        let ours = command_line(&command(root)?);
        register_selixyyap(root, &ours)?;
        set_string(COMMAND, None, &ours)?;
    }
    Ok(())
}
