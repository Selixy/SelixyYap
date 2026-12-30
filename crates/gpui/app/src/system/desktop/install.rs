use gpui::{App, AppContext, Entity};
use selixyyap_desktop_tray::Tray;
use selixyyap_gpui_session::Session;
use selixyyap_instance::Launch;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use super::{Desktop, Heard, Running, Start};
use crate::system::{
    input::Keys,
    signals::{Updates, start_notifier, start_tray},
};

pub fn install(session: Entity<Session>, start: Start, cx: &mut App) {
    Updates::start(session.clone(), start.build, cx);
    let root = session.read(cx).root().to_owned();
    let (heard, hearing) = unbounded_channel();
    if let Some(launches) = start.launches {
        forward(launches, heard.clone(), cx);
    }
    let tray = start_tray(heard.clone());
    let available = tray.as_ref().map(Tray::available);
    let notifier = start_notifier(heard.clone(), &root);
    let desktop = cx.new(|cx| {
        cx.observe(&session, |desktop: &mut Desktop, _, cx| desktop.follow(cx))
            .detach();
        cx.subscribe(&session, |desktop: &mut Desktop, _, event, cx| {
            desktop.told(event, cx);
        })
        .detach();
        Desktop {
            session,
            window: None,
            heard,
            tray,
            notifier,
            ringer: None,
            keys: Keys::default(),
            pending_link: start.link,
        }
    });
    cx.set_global(Running(desktop.clone()));
    let closed = desktop.clone();
    cx.on_window_closed(move |cx| closed.update(cx, Desktop::closed))
        .detach();
    listen(desktop.clone(), hearing, cx);
    desktop.update(cx, |desktop, cx| {
        desktop.begin(start.background, available, cx);
    });
}

fn forward(mut launches: UnboundedReceiver<Launch>, heard: UnboundedSender<Heard>, cx: &mut App) {
    cx.spawn(async move |_| {
        while let Some(launch) = launches.recv().await {
            if heard.send(Heard::Launched(launch)).is_err() {
                break;
            }
        }
    })
    .detach();
}

fn listen(desktop: Entity<Desktop>, mut hearing: UnboundedReceiver<Heard>, cx: &mut App) {
    cx.spawn(async move |cx| {
        while let Some(heard) = hearing.recv().await {
            let told = desktop.update(cx, |desktop, cx| desktop.heard(heard, cx));
            if told.is_err() {
                break;
            }
        }
    })
    .detach();
}
