use std::time::Duration;

use gpui::{Context, Task};
use selixyyap_core::{chat::Event, discord_link::Progress};
use tokio::sync::mpsc::UnboundedReceiver;

use crate::session::Session;

const EVENT_BATCH: usize = 64;
const BREATH: Duration = Duration::from_millis(1);

pub(super) fn pump_events(
    mut events: UnboundedReceiver<Event>,
    backend: bool,
    cx: &mut Context<'_, Session>,
) -> Task<()> {
    cx.spawn(async move |session, cx| {
        while let Some(first) = events.recv().await {
            let mut batch = vec![first];
            while batch.len() < EVENT_BATCH
                && let Ok(event) = events.try_recv()
            {
                batch.push(event);
            }
            let full = batch.len() == EVENT_BATCH;
            if session
                .update(cx, |session, cx| session.apply(batch, cx))
                .is_err()
            {
                return;
            }
            if full {
                cx.background_executor().timer(BREATH).await;
            }
        }
        if backend {
            session.update(cx, Session::stopped).ok();
        }
    })
}

pub(super) fn pump_linking(
    mut progress: UnboundedReceiver<Progress>,
    signing: bool,
    cx: &mut Context<'_, Session>,
) -> Task<()> {
    cx.spawn(async move |session, cx| {
        while let Some(step) = progress.recv().await {
            let advanced =
                session.update(cx, |session, cx| session.advance(step, signing, cx));
            if advanced.is_err() {
                break;
            }
        }
    })
}

impl Session {
    fn apply(&mut self, batch: Vec<Event>, cx: &mut Context<'_, Self>) {
        for event in batch {
            self.client.apply(event);
        }
        self.follow(cx);
    }

    fn stopped(&mut self, cx: &mut Context<'_, Self>) {
        self.client.stopped();
        self.link.events = None;
        self.follow(cx);
    }

    fn advance(&mut self, step: Progress, signing: bool, cx: &mut Context<'_, Self>) {
        match signing {
            true => self.client.signing(step),
            false => self.client.linking(step),
        }
        self.follow(cx);
    }
}
