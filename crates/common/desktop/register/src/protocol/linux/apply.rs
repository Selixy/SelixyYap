use std::{io, path::Path};

use super::{
    SCHEMES, desktop,
    lines::{default_line, key, names_selixyyap, with_line},
    write::write_list,
};
use crate::entry::write;

pub(super) fn enabled_in(list: &Path) -> bool {
    std::fs::read_to_string(list)
        .is_ok_and(|text| default_line(&text, SCHEMES[0]).is_some_and(names_selixyyap))
}

pub(super) fn apply(list: &Path, previous: &Path, enabled: bool) -> io::Result<()> {
    let current = match std::fs::read_to_string(list) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        text => text?,
    };
    let mut text = current.clone();
    if enabled {
        if !previous.exists() {
            let lines = SCHEMES
                .map(|scheme| default_line(&current, scheme).filter(|line| !names_selixyyap(line)));
            let mut kept = String::new();
            for line in lines.into_iter().flatten() {
                kept.push_str(line);
                kept.push('\n');
            }
            write(previous, kept.as_bytes())?;
        }
        for scheme in SCHEMES {
            text = with_line(&text, scheme, Some(&format!("{scheme}={};", desktop())));
        }
    } else {
        let kept = std::fs::read_to_string(previous).unwrap_or_default();
        for scheme in SCHEMES {
            if default_line(&text, scheme).is_some_and(names_selixyyap) {
                let line = kept.lines().find(|line| key(line) == Some(scheme));
                text = with_line(&text, scheme, line);
            }
        }
    }
    if text != current {
        write_list(list, &text)?;
    }
    if !enabled {
        match std::fs::remove_file(previous) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            result => result?,
        }
    }
    Ok(())
}
