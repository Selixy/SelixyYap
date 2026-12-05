use std::path::Path;

use selixyyap_core::chat::Alert;
use selixyyap_core::i18n::tr;

#[derive(Clone, Copy)]
pub struct Style {
    #[cfg_attr(not(any(target_os = "linux", windows)), allow(dead_code))]
    pub text: bool,
}

pub type Opened = std::sync::Arc<dyn Fn(String) + Send + Sync>;

pub struct Notifier {
    #[cfg(any(target_os = "linux", windows))]
    requests: std::sync::mpsc::Sender<(Alert, Style)>,
}

impl Notifier {
    pub fn start(opened: Opened, root: &Path) -> Self {
        #[cfg(any(target_os = "linux", windows))]
        {
            let (requests, alerts) = std::sync::mpsc::channel();
            #[cfg(target_os = "linux")]
            let _ = root;
            #[cfg(windows)]
            let root = root.to_owned();
            let started = std::thread::Builder::new()
                .name("selixyyap-notify".into())
                .spawn(move || {
                    #[cfg(target_os = "linux")]
                    crate::linux::run(alerts, opened);
                    #[cfg(windows)]
                    crate::windows::run(alerts, opened, &root);
                });
            if let Err(error) = started {
                tracing::warn!(%error, "could not start desktop notifications");
            }
            Self { requests }
        }
        #[cfg(not(any(target_os = "linux", windows)))]
        {
            let _ = (opened, root);
            Self {}
        }
    }

    pub fn show(&self, alert: Alert, style: Style) {
        #[cfg(any(target_os = "linux", windows))]
        let _ = self.requests.send((alert, style));
        #[cfg(not(any(target_os = "linux", windows)))]
        let _ = (alert, style);
    }
}

#[cfg_attr(not(any(target_os = "linux", windows)), allow(dead_code))]
pub(crate) fn body(alert: &Alert, style: Style) -> String {
    if style.text || alert.call {
        alert.body.clone()
    } else {
        tr("New message").into()
    }
}
