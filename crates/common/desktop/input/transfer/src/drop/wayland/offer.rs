use std::sync::atomic::Ordering;

use wayland_client::{
    Connection, Dispatch, QueueHandle,
    protocol::wl_data_offer::{self, WlDataOffer},
};

use super::{Offered, State, URI_LIST};

impl Dispatch<WlDataOffer, Offered> for State {
    fn event(
        _: &mut Self,
        _: &WlDataOffer,
        event: wl_data_offer::Event,
        offered: &Offered,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_data_offer::Event::Offer { mime_type } = event
            && mime_type == URI_LIST
        {
            offered.0.store(true, Ordering::Relaxed);
        }
    }
}
