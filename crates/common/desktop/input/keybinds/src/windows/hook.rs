use std::{collections::HashMap, ptr, sync::mpsc};

use selixyyap_core::{
    i18n::tr,
    keybinds::{MOUSE_4, MOUSE_5, Reach, Status},
};
use windows_sys::Win32::{
    System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
    UI::{
        Input::KeyboardAndMouse::{MAPVK_VSC_TO_VK_EX, MapVirtualKeyW},
        WindowsAndMessaging::{
            GetMessageW, MSG, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx,
            WH_KEYBOARD_LL, WH_MOUSE_LL, WM_QUIT, WM_TIMER,
        },
    },
};

use super::{
    HOOKED, Hooked,
    events::check_held,
    procs::{mouse_proc, proc},
};
use crate::{
    matcher::Matcher,
    watcher::{Report, Sink},
};

pub(crate) struct Hook {
    thread: u32,
}

impl Hook {
    pub(crate) fn start(matcher: Matcher, sink: Sink, report: Report) -> Option<Self> {
        let mouse = |code: &u32| matches!(*code, MOUSE_4 | MOUSE_5);
        let (keys, buttons) = (
            matcher.codes.iter().any(|code| !mouse(code)),
            matcher.codes.iter().any(mouse),
        );
        let virtual_keys = matcher
            .codes
            .iter()
            .filter(|code| !mouse(code))
            .map(|&code| unsafe { MapVirtualKeyW(code, MAPVK_VSC_TO_VK_EX) })
            .filter(|&virtual_key| virtual_key != 0)
            .collect();
        let (started, thread) = mpsc::sync_channel(1);
        let spawned = std::thread::Builder::new()
            .name("selixyyap-keybinds".into())
            .spawn(move || {
                HOOKED.set(Some(Hooked {
                    matcher,
                    sink,
                    timer: 0,
                    seen: Vec::new(),
                    virtual_keys,
                    logged: 0,
                }));
                unsafe {
                    let module = GetModuleHandleW(ptr::null());
                    let keyboard = if keys {
                        SetWindowsHookExW(WH_KEYBOARD_LL, Some(proc), module, 0)
                    } else {
                        ptr::null_mut()
                    };
                    let mouse = if buttons {
                        SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), module, 0)
                    } else {
                        ptr::null_mut()
                    };
                    if (keys && keyboard.is_null()) || (buttons && mouse.is_null()) {
                        for hook in [keyboard, mouse] {
                            if !hook.is_null() {
                                UnhookWindowsHookEx(hook);
                            }
                        }
                        let _ = started.send(None);
                        return;
                    }
                    let _ = started.send(Some(GetCurrentThreadId()));
                    let mut message: MSG = std::mem::zeroed();
                    while GetMessageW(&mut message, ptr::null_mut(), 0, 0) > 0 {
                        if message.message == WM_TIMER {
                            check_held();
                        }
                    }
                    for hook in [keyboard, mouse] {
                        if !hook.is_null() {
                            UnhookWindowsHookEx(hook);
                        }
                    }
                }
                if let Some(mut hooked) = HOOKED.take() {
                    let sink = hooked.sink.clone();
                    hooked
                        .matcher
                        .release_all(&mut |action, down| sink.act(action, down));
                }
            });
        let thread = spawned.ok().and_then(|_| thread.recv().ok().flatten());
        match thread {
            Some(thread) => {
                tracing::info!(keys, buttons, "keybind hooks installed");
                report(Status {
                    reach: Reach::Everywhere,
                    given: HashMap::new(),
                });
                Some(Self { thread })
            }
            None => {
                tracing::warn!("Windows didn't install the keybind hooks");
                report(Status {
                    reach: Reach::Focused(tr(
                        "Windows didn't let SelixyYap watch keys in other apps",
                    )),
                    given: HashMap::new(),
                });
                None
            }
        }
    }
}

impl Drop for Hook {
    fn drop(&mut self) {
        unsafe {
            PostThreadMessageW(self.thread, WM_QUIT, 0, 0);
        }
    }
}
