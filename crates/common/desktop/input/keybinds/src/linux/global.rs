use std::collections::HashMap;

use selixyyap_core::{
    i18n::tr,
    keybinds::{Reach, Status, Watched},
    runtime::{BackgroundRuntime, BackgroundTask},
};

use super::{X11, portal::portal};
use crate::{
    matcher::Matcher,
    watcher::{Report, Sink},
};

pub(crate) enum Global {
    Portal { _session: BackgroundTask<()> },
    X11 { _events: X11 },
}

pub(crate) struct Wanted {
    pub id: String,
    pub description: &'static str,
    pub trigger: Option<String>,
}

impl Global {
    pub(crate) fn start(
        watched: &[Watched],
        runtime: &BackgroundRuntime,
        report: Report,
        sink: Sink,
    ) -> Option<Self> {
        let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|value| !value.is_empty());
        let matcher = Matcher::new(watched);
        if wayland {
            report(Status::default());
            let wanted = watched
                .iter()
                .map(|watched| Wanted {
                    id: watched.id.clone(),
                    description: watched.action.label(),
                    trigger: watched.keys.trigger(),
                })
                .collect();
            return Some(Global::Portal {
                _session: runtime.spawn(async move {
                    let mut matcher = matcher;
                    let error = portal(wanted, &mut matcher, &sink, &report).await;
                    matcher.release_all(&mut |action, down| sink.act(action, down));
                    if let Err(error) = error {
                        tracing::info!(
                            error = format!("{error:#}"),
                            "no global keybinds through the portal"
                        );
                        report(Status {
                            reach: Reach::Focused(tr(
                                "Your desktop doesn't offer SelixyYap global shortcuts",
                            )),
                            given: HashMap::new(),
                        });
                    }
                }),
            });
        }
        match X11::start(matcher, sink, report.clone()) {
            Ok(x11) => {
                report(Status {
                    reach: Reach::Everywhere,
                    given: HashMap::new(),
                });
                Some(Global::X11 { _events: x11 })
            }
            Err(error) => {
                tracing::info!(error = format!("{error:#}"), "no global keybinds on X11");
                report(Status {
                    reach: Reach::Focused(tr("SelixyYap couldn't watch keys in other apps")),
                    given: HashMap::new(),
                });
                None
            }
        }
    }
}
