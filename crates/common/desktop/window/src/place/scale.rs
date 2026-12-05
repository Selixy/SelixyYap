use windows_sys::Win32::{
    Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow},
    UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
};

pub fn monitor_scale(hwnd: isize) -> Option<f32> {
    let (mut x, mut y) = (0, 0);
    let read = unsafe {
        let monitor = MonitorFromWindow(hwnd as _, MONITOR_DEFAULTTONEAREST);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y)
    };
    (read == 0 && x > 0).then(|| x as f32 / 96.)
}
