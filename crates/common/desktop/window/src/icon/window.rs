#[cfg(target_os = "linux")]
use super::{Rgba, rasterize};

#[cfg(target_os = "linux")]
pub fn window_icon() -> Option<Rgba> {
    rasterize(include_bytes!("../../../../../../packaging/icon.svg"), 64)
}

#[cfg(windows)]
pub const RESOURCE: u16 = 1;

#[cfg(windows)]
pub fn set_on(hwnd: isize) {
    use windows_sys::Win32::{
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            GetSystemMetrics, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW,
            SM_CXICON, SM_CXSMICON, SendMessageW, WM_SETICON,
        },
    };
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        for (which, metric) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
            let side = GetSystemMetrics(metric);
            let icon = LoadImageW(
                module,
                RESOURCE as usize as *const u16,
                IMAGE_ICON,
                side,
                side,
                LR_DEFAULTCOLOR,
            );
            if !icon.is_null() {
                SendMessageW(hwnd as _, WM_SETICON, which as usize, icon as isize);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "linux")]
    #[test]
    fn the_window_icon_is_drawn_square() {
        let icon = super::window_icon().unwrap();
        assert_eq!((icon.width, icon.height), (64, 64));
        assert!(icon.pixels.chunks_exact(4).any(|pixel| pixel[3] == 255));
    }
}
