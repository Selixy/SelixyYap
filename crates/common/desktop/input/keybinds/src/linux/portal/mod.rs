mod replies;
mod session;

pub(crate) use session::*;

pub(crate) const PORTAL: &str = "org.freedesktop.portal.Desktop";
pub(crate) const PATH: &str = "/org/freedesktop/portal/desktop";
pub(crate) const SHORTCUTS: &str = "org.freedesktop.portal.GlobalShortcuts";
