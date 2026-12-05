use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::{
        GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL, MONITORINFO,
        MonitorFromRect, MonitorFromWindow,
    },
    UI::WindowsAndMessaging::{
        GetWindowRect, IsIconic, IsZoomed, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos,
    },
};

const TITLE_BAR: i32 = 32;

fn monitor_info(monitor: HMONITOR) -> Option<MONITORINFO> {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    (unsafe { GetMonitorInfoW(monitor, &mut info) } != 0).then_some(info)
}

fn frame(window: HWND) -> Option<RECT> {
    let mut frame = RECT::default();
    (unsafe { GetWindowRect(window, &mut frame) } != 0).then_some(frame)
}

pub fn read(window: HWND) -> Option<[i32; 2]> {
    if unsafe { IsIconic(window) != 0 || IsZoomed(window) != 0 } {
        return None;
    }
    let frame = frame(window)?;
    let monitor = unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) };
    let covers = monitor_info(monitor).is_some_and(|info| {
        let whole = info.rcMonitor;
        (frame.left, frame.top, frame.right, frame.bottom)
            == (whole.left, whole.top, whole.right, whole.bottom)
    });
    (!covers).then_some([frame.left, frame.top])
}

pub fn put(window: HWND, at: [i32; 2]) {
    let Some(made) = frame(window) else {
        return;
    };
    let (width, height) = (made.right - made.left, made.bottom - made.top);
    let rect = |height: i32| RECT {
        left: at[0],
        top: at[1],
        right: at[0].saturating_add(width),
        bottom: at[1].saturating_add(height),
    };
    let (monitor, [x, y]) = unsafe {
        if MonitorFromRect(&rect(TITLE_BAR), MONITOR_DEFAULTTONULL).is_null() {
            (
                MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST),
                [made.left, made.top],
            )
        } else {
            (MonitorFromRect(&rect(height), MONITOR_DEFAULTTONEAREST), at)
        }
    };
    let (width, height) = monitor_info(monitor).map_or((width, height), |info| {
        let work = info.rcWork;
        (
            width.min(work.right - work.left),
            height.min(work.bottom - work.top),
        )
    });
    unsafe {
        SetWindowPos(
            window,
            std::ptr::null_mut(),
            x,
            y,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}
