use std::{io::Read, sync::atomic::Ordering};

use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, event_created_child,
    protocol::{
        wl_data_device::{self, WlDataDevice},
        wl_data_device_manager::DndAction,
        wl_data_offer::WlDataOffer,
    },
};

use super::{Drag, Offered, State, URI_LIST};

impl Dispatch<WlDataDevice, ()> for State {
    fn event(
        state: &mut Self,
        _: &WlDataDevice,
        event: wl_data_device::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_data_device::Event::Enter {
                serial,
                x,
                y,
                id: Some(offer),
                ..
            } => {
                let files = offer
                    .data::<Offered>()
                    .is_some_and(|offered| offered.0.load(Ordering::Relaxed));
                if files {
                    offer.accept(serial, Some(URI_LIST.into()));
                    if offer.version() >= 3 {
                        offer.set_actions(DndAction::Copy, DndAction::Copy);
                    }
                    (state.report)(Drag::Moved { x, y });
                    (state.report)(Drag::Entered);
                } else {
                    offer.accept(serial, None);
                }
                let old = state.offer.replace((offer, files));
                for old in [old.map(|(old, _)| old), state.left.take()]
                    .into_iter()
                    .flatten()
                {
                    old.destroy();
                }
            }
            wl_data_device::Event::Motion { x, y, .. } => {
                if state.offer.as_ref().is_some_and(|(_, files)| *files) {
                    (state.report)(Drag::Moved { x, y });
                }
            }
            wl_data_device::Event::Leave => {
                if let Some((offer, files)) = state.offer.take() {
                    state.left = Some(offer);
                    if files {
                        (state.report)(Drag::Left);
                    }
                }
            }
            wl_data_device::Event::Drop => {
                if let Some((offer, files)) = state.offer.take() {
                    let paths = files.then(|| state.receive(&offer));
                    if files && offer.version() >= 3 {
                        offer.finish();
                    }
                    offer.destroy();
                    if let Some(paths) = paths {
                        (state.report)(Drag::Dropped(paths));
                    }
                }
            }
            wl_data_device::Event::Selection { id: Some(offer) } => offer.destroy(),
            _ => {}
        }
    }

    event_created_child!(State, WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (WlDataOffer, Offered::default()),
    ]);
}

impl State {
    fn receive(&self, offer: &WlDataOffer) -> Vec<std::path::PathBuf> {
        let Ok((mut reader, writer)) = std::io::pipe() else {
            return Vec::new();
        };
        offer.receive(URI_LIST.into(), std::os::fd::AsFd::as_fd(&writer));
        drop(writer);
        if let Err(error) = self.connection.flush() {
            tracing::warn!(%error, "could not ask for the dropped files");
            return Vec::new();
        }
        let mut list = String::new();
        match reader.read_to_string(&mut list) {
            Ok(_) => crate::paste::files(&list),
            Err(error) => {
                tracing::warn!(%error, "could not read the dropped files");
                Vec::new()
            }
        }
    }
}
