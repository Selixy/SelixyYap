use gpui::{Entity, Global, WindowHandle};
use selixyyap_core::{keybinds::Status, ring::Ringer};
use selixyyap_desktop_keybinds::Action;
use selixyyap_desktop_notify::Notifier;
use selixyyap_desktop_tray::{Choice, Tray};
use selixyyap_desktop_update::build_info::BuildInfo;
use selixyyap_gpui_session::Session;
use selixyyap_instance::Launch;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::{system::input::Keys, window::Shell};

pub struct Start {
    pub build: BuildInfo<'static>,
    pub background: bool,
    pub link: Option<String>,
    pub launches: Option<UnboundedReceiver<Launch>>,
}

pub enum Heard {
    Tray(Choice),
    Opened(String),
    Launched(Launch),
    Toggled(Action),
    Keys(Status),
}

pub struct Desktop {
    pub(in crate::system) session: Entity<Session>,
    pub(in crate::system) window: Option<WindowHandle<Shell>>,
    pub(in crate::system) heard: UnboundedSender<Heard>,
    pub(in crate::system) tray: Option<Tray>,
    pub(in crate::system) notifier: Notifier,
    pub(in crate::system) ringer: Option<Ringer>,
    pub(in crate::system) keys: Keys,
    pub(in crate::system) pending_link: Option<String>,
}

pub struct Running(pub Entity<Desktop>);

impl Global for Running {}
