use std::io;

use windows_sys::Win32::{
    Foundation::ERROR_FILE_NOT_FOUND,
    System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegDeleteKeyValueW,
        RegSetKeyValueW,
    },
};

use super::{
    APPROVED, NAME, RUN,
    registry::{checked, query, wide},
};
use crate::quote::{windows_argument, windows_program};

pub fn enabled() -> bool {
    let run = query(RUN, RRF_RT_REG_SZ);
    let off = query(APPROVED, RRF_RT_REG_BINARY)
        .is_some_and(|approved| approved.first().is_some_and(|byte| byte & 1 == 1));
    run.is_some() && !off
}

pub fn write(command: &[String]) -> io::Result<()> {
    let line: Vec<String> = command
        .iter()
        .enumerate()
        .map(|(at, argument)| match at {
            0 => windows_program(argument),
            _ => windows_argument(argument),
        })
        .collect();
    let value = wide(&line.join(" "));
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            wide(RUN).as_ptr(),
            wide(NAME).as_ptr(),
            REG_SZ,
            value.as_ptr().cast(),
            (value.len() * 2) as u32,
        )
    };
    checked(status)?;
    delete(APPROVED)
}

pub fn remove() -> io::Result<()> {
    delete(RUN)?;
    delete(APPROVED)
}

fn delete(key: &str) -> io::Result<()> {
    let status =
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(NAME).as_ptr()) };
    match status {
        ERROR_FILE_NOT_FOUND => Ok(()),
        status => checked(status),
    }
}
