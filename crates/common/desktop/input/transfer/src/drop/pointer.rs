use std::path::PathBuf;

#[cfg_attr(
    windows,
    allow(
        dead_code,
        reason = "on Windows the window has its own drag events and asks only where the pointer is"
    )
)]
pub enum Drag {
    Entered,
    Moved { x: f64, y: f64 },
    Left,
    Dropped(Vec<PathBuf>),
}

pub struct Pointer {
    source: Source,
    scale: f64,
}

enum Source {
    #[cfg(target_os = "linux")]
    X11(x11rb::rust_connection::RustConnection, u32),
    #[cfg(windows)]
    Win32(isize),
}

impl Pointer {
    pub fn of(
        window: &(impl raw_window_handle::HasWindowHandle + ?Sized),
        scale: f64,
    ) -> Option<Self> {
        use raw_window_handle::RawWindowHandle;
        let handle = window.window_handle().ok()?.as_raw();
        let source = match handle {
            #[cfg(target_os = "linux")]
            RawWindowHandle::Xlib(handle) => Self::x11(handle.window as u32)?,
            #[cfg(target_os = "linux")]
            RawWindowHandle::Xcb(handle) => Self::x11(handle.window.get())?,
            #[cfg(windows)]
            RawWindowHandle::Win32(handle) => Source::Win32(handle.hwnd.get()),
            _ => return None,
        };
        Some(Self { source, scale })
    }

    #[cfg(target_os = "linux")]
    fn x11(window: u32) -> Option<Source> {
        match x11rb::connect(None) {
            Ok((connection, _)) => Some(Source::X11(connection, window)),
            Err(error) => {
                tracing::warn!(%error, "could not follow files dragged over the window");
                None
            }
        }
    }

    pub fn at(&self) -> Option<Drag> {
        let (x, y) = match &self.source {
            #[cfg(target_os = "linux")]
            Source::X11(connection, window) => {
                use x11rb::protocol::xproto::ConnectionExt;
                let pointer = connection.query_pointer(*window).ok()?.reply().ok()?;
                (f64::from(pointer.win_x), f64::from(pointer.win_y))
            }
            #[cfg(windows)]
            Source::Win32(hwnd) => {
                use windows_sys::Win32::Foundation::POINT;
                use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
                use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
                let mut point = POINT { x: 0, y: 0 };
                if unsafe { GetCursorPos(&mut point) } == 0
                    || unsafe { ScreenToClient(*hwnd as _, &mut point) } == 0
                {
                    return None;
                }
                (f64::from(point.x), f64::from(point.y))
            }
        };
        Some(Drag::Moved {
            x: x / self.scale,
            y: y / self.scale,
        })
    }
}
