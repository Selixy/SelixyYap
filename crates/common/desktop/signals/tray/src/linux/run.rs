use std::sync::{atomic::Ordering, mpsc};

use super::item::Item;
use crate::{Choice, Chosen, Shown, tray::TOKEN};

pub(super) fn run(item: Item, shown: mpsc::Receiver<Shown>) {
    use ksni::blocking::TrayMethods;
    let online = item.online.clone();
    let chosen = item.chosen.clone();
    online.store(true, Ordering::Relaxed);
    let handle = match item.assume_sni_available(true).spawn() {
        Ok(handle) => handle,
        Err(error) => {
            online.store(false, Ordering::Relaxed);
            tracing::info!(%error, "no tray icon; closing the window quits SelixyYap");
            return;
        }
    };
    if online.load(Ordering::Relaxed) {
        tracing::info!("tray icon shown");
        choose(&chosen, Choice::Available);
    }
    for shown in shown {
        handle.update(|item| item.shown = shown);
    }
    handle.shutdown().wait();
}

pub(super) fn choose(chosen: &Chosen, choice: Choice) {
    if choice == Choice::Open {
        *TOKEN
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) =
            ksni::current_xdg_activation_token();
    }
    chosen(choice);
}
