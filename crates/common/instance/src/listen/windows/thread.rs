use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0},
    System::Threading::{INFINITE, WaitForMultipleObjects},
};

use super::listener::Listener;
use crate::{claim::Launch, listen::queue::drain_link_queue};

impl Listener {
    pub(crate) fn listen(&mut self, opened: impl Fn(Launch) + Send + 'static) {
        let (event, stop) = (self.event, self.stop);
        let root = self.root.clone();
        let thread = std::thread::Builder::new()
            .name("selixyyap-instance".into())
            .stack_size(64 * 1024)
            .spawn(move || {
                let handles = [event as HANDLE, stop as HANDLE];
                while unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, INFINITE) }
                    == WAIT_OBJECT_0
                {
                    let links = drain_link_queue(&root);
                    if links.is_empty() {
                        opened(Launch::default());
                    } else {
                        for link in links {
                            opened(Launch {
                                token: None,
                                link: Some(link),
                            });
                        }
                    }
                }
                unsafe {
                    CloseHandle(handles[0]);
                    CloseHandle(handles[1]);
                }
            });
        match thread {
            Ok(_) => self.listening = true,
            Err(error) => {
                tracing::warn!(%error, "starting SelixyYap again can't show this window");
            }
        }
    }
}
