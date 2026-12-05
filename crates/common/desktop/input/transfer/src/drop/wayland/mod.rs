mod device;
mod offer;
mod registry;
mod watch;

pub use watch::*;

use std::sync::atomic::AtomicBool;

use wayland_client::{
    Connection,
    protocol::{
        wl_data_device_manager::WlDataDeviceManager, wl_data_offer::WlDataOffer, wl_seat::WlSeat,
    },
};

use super::Drag;

const URI_LIST: &str = "text/uri-list";

struct State {
    report: Box<dyn Fn(Drag) + Send>,
    connection: Connection,
    manager: Option<WlDataDeviceManager>,
    seats: Vec<WlSeat>,
    offer: Option<(WlDataOffer, bool)>,
    left: Option<WlDataOffer>,
}

#[derive(Default)]
struct Offered(AtomicBool);
