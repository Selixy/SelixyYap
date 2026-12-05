use std::{
    error::Error,
    time::{Duration, Instant},
};

use x11rb::{
    connection::Connection,
    protocol::{
        Event,
        xproto::{Atom, AtomEnum, ConnectionExt, Property, Window},
    },
    rust_connection::RustConnection,
};

use super::PATIENCE;

pub(super) struct Reader {
    pub(super) connection: RustConnection,
    pub(super) window: Window,
    pub(super) clipboard: Atom,
    pub(super) property: Atom,
    pub(super) incr: Atom,
}

impl Reader {
    pub(super) fn get(&self, target: Atom) -> Result<Option<Vec<u8>>, Box<dyn Error>> {
        self.connection.convert_selection(
            self.window,
            self.clipboard,
            target,
            self.property,
            x11rb::CURRENT_TIME,
        )?;
        self.connection.flush()?;
        let Event::SelectionNotify(notify) = self.wait(|event| {
            matches!(event, Event::SelectionNotify(notify)
                if notify.requestor == self.window && notify.target == target)
        })?
        else {
            unreachable!()
        };
        if notify.property == x11rb::NONE {
            return Ok(None);
        }
        let reply = self.take()?;
        if reply.type_ != self.incr {
            return Ok(Some(reply.value));
        }
        let mut bytes = Vec::new();
        loop {
            self.wait(|event| {
                matches!(event, Event::PropertyNotify(change)
                    if change.window == self.window
                        && change.atom == self.property
                        && change.state == Property::NEW_VALUE)
            })?;
            let part = self.take()?.value;
            if part.is_empty() {
                return Ok(Some(bytes));
            }
            bytes.extend_from_slice(&part);
        }
    }

    fn take(&self) -> Result<x11rb::protocol::xproto::GetPropertyReply, Box<dyn Error>> {
        let reply = self
            .connection
            .get_property(
                true,
                self.window,
                self.property,
                AtomEnum::ANY,
                0,
                u32::MAX / 4,
            )?
            .reply()?;
        Ok(reply)
    }

    fn wait(&self, wanted: impl Fn(&Event) -> bool) -> Result<Event, Box<dyn Error>> {
        let deadline = Instant::now() + PATIENCE;
        loop {
            while let Some(event) = self.connection.poll_for_event()? {
                if wanted(&event) {
                    return Ok(event);
                }
            }
            if Instant::now() > deadline {
                return Err("the clipboard's owner stopped answering".into());
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}
