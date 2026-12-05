use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use anyhow::{Result, bail};
use selixyyap_core::{
    i18n::tr,
    keybinds::{Reach, Status},
};
use x11rb::{
    connection::Connection as _,
    protocol::{
        Event,
        xinput::{self, ConnectionExt as _},
        xproto::{self, ConnectionExt as _},
    },
    rust_connection::RustConnection,
};

use crate::{
    matcher::Matcher,
    watcher::{Report, Sink},
};

pub(crate) struct X11 {
    connection: Arc<RustConnection>,
    window: xproto::Window,
    stop: Arc<AtomicBool>,
}

impl X11 {
    pub(crate) fn start(mut matcher: Matcher, sink: Sink, report: Report) -> Result<Self> {
        let (connection, screen) = x11rb::connect(None)?;
        let root = connection.setup().roots[screen].root;
        let version = connection.xinput_xi_query_version(2, 2)?.reply()?;
        if version.major_version < 2 {
            bail!("the X server has no XInput 2");
        }
        let window = connection.generate_id()?;
        connection.create_window(
            0,
            window,
            root,
            0,
            0,
            1,
            1,
            0,
            xproto::WindowClass::INPUT_ONLY,
            0,
            &xproto::CreateWindowAux::new(),
        )?;
        connection.xinput_xi_select_events(
            root,
            &[xinput::EventMask {
                deviceid: xinput::Device::ALL_MASTER.into(),
                mask: vec![
                    xinput::XIEventMask::RAW_KEY_PRESS | xinput::XIEventMask::RAW_KEY_RELEASE,
                ],
            }],
        )?;
        connection.flush()?;
        let connection = Arc::new(connection);
        let stop = Arc::new(AtomicBool::new(false));
        let (waiting, stopped) = (connection.clone(), stop.clone());
        std::thread::Builder::new()
            .name("selixyyap-keybinds".into())
            .spawn(move || {
                let out = &mut |action, down| sink.act(action, down);
                while !stopped.load(Ordering::Relaxed) {
                    match waiting.wait_for_event() {
                        Ok(Event::XinputRawKeyPress(event)) => {
                            matcher.key(event.detail.saturating_sub(8), true, out);
                        }
                        Ok(Event::XinputRawKeyRelease(event)) => {
                            matcher.key(event.detail.saturating_sub(8), false, out);
                        }
                        Ok(_) => {}
                        Err(error) => {
                            tracing::warn!(%error, "lost the X server's keys");
                            report(Status {
                                reach: Reach::Focused(tr("SelixyYap lost the X server's keys")),
                                given: HashMap::new(),
                            });
                            break;
                        }
                    }
                }
                matcher.release_all(out);
            })?;
        Ok(Self {
            connection,
            window,
            stop,
        })
    }
}

impl Drop for X11 {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let wake =
            xproto::ClientMessageEvent::new(32, self.window, xproto::AtomEnum::NONE, [0u32; 5]);
        let _ = self
            .connection
            .send_event(false, self.window, xproto::EventMask::NO_EVENT, wake);
        let _ = self.connection.flush();
    }
}
