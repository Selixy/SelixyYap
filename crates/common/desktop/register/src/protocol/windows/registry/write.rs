use std::io;

use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR},
    System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, REG_VALUE_TYPE, RegDeleteKeyValueW, RegSetKeyValueW,
    },
};

pub fn set_string(key: &str, name: Option<&str>, value: &str) -> io::Result<()> {
    set_value(key, name, value, REG_SZ)
}

pub(in crate::protocol::windows) fn set_value(
    key: &str,
    name: Option<&str>,
    value: &str,
    kind: REG_VALUE_TYPE,
) -> io::Result<()> {
    let value = wide(value);
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            name.map(wide)
                .as_ref()
                .map_or(std::ptr::null(), Vec::as_ptr),
            kind,
            value.as_ptr().cast(),
            (value.len() * 2) as u32,
        )
    };
    checked(status)
}

pub(in crate::protocol::windows) fn delete_value(key: &str, name: Option<&str>) -> io::Result<()> {
    let status = unsafe {
        RegDeleteKeyValueW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            name.map(wide)
                .as_ref()
                .map_or(std::ptr::null(), Vec::as_ptr),
        )
    };
    match status {
        ERROR_FILE_NOT_FOUND => Ok(()),
        status => checked(status),
    }
}

pub(in crate::protocol::windows) fn checked(status: WIN32_ERROR) -> io::Result<()> {
    match status {
        ERROR_SUCCESS => Ok(()),
        status => Err(io::Error::from_raw_os_error(status as i32)),
    }
}

pub(in crate::protocol::windows) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}
