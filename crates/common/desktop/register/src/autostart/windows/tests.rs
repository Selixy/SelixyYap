use windows_sys::Win32::System::Registry::{
    HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegSetKeyValueW,
};

use super::{
    APPROVED, NAME, RUN,
    registry::{checked, query, wide},
    run::{enabled, remove, write},
};

#[test]
#[ignore = "writes the current user's Run key"]
fn turns_on_and_off_as_task_manager_sees_it() {
    remove().unwrap();
    assert!(!enabled());
    write(&[
        r"C:\Program Files\SelixyYap\selixyyap.exe".into(),
        "--background".into(),
    ])
    .unwrap();
    assert!(enabled());
    let value = query(RUN, RRF_RT_REG_SZ).unwrap();
    let text: Vec<u16> = value
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .take_while(|&unit| unit != 0)
        .collect();
    assert_eq!(
        String::from_utf16(&text).unwrap(),
        r#""C:\Program Files\SelixyYap\selixyyap.exe" --background"#
    );
    let disabled = [3u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            wide(APPROVED).as_ptr(),
            wide(NAME).as_ptr(),
            windows_sys::Win32::System::Registry::REG_BINARY,
            disabled.as_ptr().cast(),
            disabled.len() as u32,
        )
    };
    checked(status).unwrap();
    assert!(!enabled());
    write(&["selixyyap.exe".into()]).unwrap();
    assert!(enabled(), "turning it on here turns it on in Task Manager");
    remove().unwrap();
    assert!(!enabled());
    assert!(query(APPROVED, RRF_RT_REG_BINARY).is_none());
}
