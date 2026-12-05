use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle,
    protocol::{
        wl_data_device_manager::WlDataDeviceManager,
        wl_registry::{self, WlRegistry},
        wl_seat::WlSeat,
    },
};

use super::State;

impl Dispatch<WlRegistry, ()> for State {
    fn event(
        state: &mut Self,
        registry: &WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        else {
            return;
        };
        match interface.as_str() {
            "wl_data_device_manager" if state.manager.is_none() => {
                state.manager = Some(registry.bind(name, version.min(3), queue, ()));
            }
            "wl_seat" => state.seats.push(registry.bind(name, 1, queue, ())),
            _ => return,
        }
        if let Some(manager) = &state.manager {
            for seat in state.seats.drain(..) {
                manager.get_data_device(&seat, queue, ());
            }
        }
    }
}

impl Dispatch<WlDataDeviceManager, ()> for State {
    fn event(
        _: &mut Self,
        _: &WlDataDeviceManager,
        _: <WlDataDeviceManager as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WlSeat, ()> for State {
    fn event(
        _: &mut Self,
        _: &WlSeat,
        _: <WlSeat as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
