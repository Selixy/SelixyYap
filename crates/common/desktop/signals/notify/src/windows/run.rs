use std::{collections::VecDeque, path::Path, sync::mpsc::Receiver};

use selixyyap_core::chat::Alert;

use super::{
    KEPT,
    toast::{register, save, show},
};
use crate::{Opened, Style};

pub(crate) fn run(alerts: Receiver<(Alert, Style)>, opened: Opened, root: &Path) {
    let folder = root.join("notifications");
    let folder = std::path::absolute(&folder).unwrap_or(folder);
    let notifier = match register(&folder) {
        Ok(notifier) => notifier,
        Err(error) => {
            tracing::warn!(error = format!("{error:#}"), "no desktop notifications");
            return;
        }
    };
    let mut shown = VecDeque::with_capacity(KEPT);
    let mut count = 0usize;
    for (alert, style) in alerts {
        let picture = alert.picture.as_deref().and_then(|picture| {
            let path = folder.join(format!("{}.png", count % KEPT));
            match save(picture, &path) {
                Ok(()) => Some(path),
                Err(error) => {
                    tracing::warn!(%error, "could not keep a notification's picture");
                    None
                }
            }
        });
        match show(&notifier, &alert, style, picture.as_deref(), opened.clone()) {
            Ok(toast) => {
                if shown.len() == KEPT {
                    shown.pop_front();
                }
                shown.push_back(toast);
                count += 1;
            }
            Err(error) => tracing::warn!(%error, "could not show a notification"),
        }
    }
}
