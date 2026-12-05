use std::thread;

use selixyyap_core::stream_worker::{self, Report, Shareable, Worker};
use tokio::sync::{mpsc, oneshot};

pub const GLANCE: (u32, u32) = (160, 90);

pub struct Glance {
    pub screen: u64,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub fn list_sources() -> oneshot::Receiver<Vec<Shareable>> {
    let (sender, receiver) = oneshot::channel();
    thread::spawn(move || {
        sender.send(stream_worker::shareable()).ok();
    });
    receiver
}

pub fn glance(screens: Vec<u64>) -> mpsc::UnboundedReceiver<Glance> {
    let (sender, receiver) = mpsc::unbounded_channel();
    if !screens.is_empty() {
        thread::spawn(move || watch_screens(screens, &sender));
    }
    receiver
}

fn watch_screens(screens: Vec<u64>, sender: &mpsc::UnboundedSender<Glance>) {
    let (_worker, mut reports) = match Worker::glance(screens, GLANCE.0, GLANCE.1) {
        Ok(started) => started,
        Err(error) => {
            tracing::warn!("no pictures of the screens to share: {error:#}");
            return;
        }
    };
    while let Some(report) = reports.blocking_recv() {
        match report {
            Report::Screen {
                id,
                width,
                height,
                rgba,
            } => {
                let seen = Glance {
                    screen: id,
                    width,
                    height,
                    rgba,
                };
                if sender.send(seen).is_err() {
                    break;
                }
            }
            Report::Ended { error } => {
                if let Some(error) = error {
                    tracing::warn!("no pictures of the screens to share: {error}");
                }
                break;
            }
            _ => {}
        }
    }
}
