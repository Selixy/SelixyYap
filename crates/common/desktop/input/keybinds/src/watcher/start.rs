#[cfg(not(any(target_os = "linux", windows)))]
use std::collections::HashMap;
use std::sync::{Arc, atomic::Ordering};

use selixyyap_core::{
    keybinds::{Reach, Status, Watched},
    runtime::BackgroundRuntime,
};

use super::{FOCUSED_ON, Report, Sink, Toggled, focused};
#[cfg(target_os = "linux")]
use crate::linux;
use crate::matcher::Matcher;
#[cfg(windows)]
use crate::windows;

pub struct Watcher {
    #[cfg(target_os = "linux")]
    global: Option<linux::Global>,
    #[cfg(windows)]
    global: Option<windows::Hook>,
}

impl Watcher {
    pub fn start(
        watched: Vec<Watched>,
        runtime: &BackgroundRuntime,
        toggled: Toggled,
        told: impl Fn(Status) + Send + Sync + 'static,
    ) -> Self {
        let sink = Sink { toggled };
        *focused() = Some((Matcher::new(&watched), sink.clone()));
        let report: Report = Arc::new(move |now: Status| {
            FOCUSED_ON.store(matches!(now.reach, Reach::Focused(_)), Ordering::Relaxed);
            told(now);
        });
        tracing::info!(
            keybinds = watched.len(),
            keys = watched
                .iter()
                .map(|watched| format!("{:?} {}", watched.action, watched.keys.name()))
                .collect::<Vec<_>>()
                .join(", "),
            "watching keybinds"
        );
        #[cfg(target_os = "linux")]
        let global = linux::Global::start(&watched, runtime, report, sink);
        #[cfg(windows)]
        let global = {
            let _ = runtime;
            windows::Hook::start(Matcher::new(&watched), sink, report)
        };
        #[cfg(not(any(target_os = "linux", windows)))]
        {
            let _ = (runtime, sink);
            report(Status {
                reach: Reach::Focused(selixyyap_core::i18n::tr(
                    "SelixyYap can't watch keys in other apps on this system yet",
                )),
                given: HashMap::new(),
            });
        }
        Self {
            #[cfg(any(target_os = "linux", windows))]
            global,
        }
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        #[cfg(any(target_os = "linux", windows))]
        drop(self.global.take());
        FOCUSED_ON.store(false, Ordering::Relaxed);
        let taken = focused().take();
        if let Some((mut matcher, sink)) = taken {
            matcher.release_all(&mut |action, down| sink.act(action, down));
        }
        selixyyap_core::push_to_talk::hold(false);
        selixyyap_core::push_to_talk::hold_mute(false);
    }
}
