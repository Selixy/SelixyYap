use gpui::{AnyWindowHandle, App};
use selixyyap_instance::{Instance, Launch};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

pub(super) fn listen(instance: &mut Instance) -> UnboundedReceiver<Launch> {
    let (sender, launches) = unbounded_channel();
    instance.listen(move |launch| {
        let _ = sender.send(launch);
    });
    launches
}

pub fn raise(window: AnyWindowHandle, token: Option<&str>, cx: &mut App) -> bool {
    window
        .update(cx, |_, window, cx| {
            cx.activate(true);
            #[cfg(target_os = "linux")]
            if let Some(token) = token
                && gpui::guess_compositor() == "Wayland"
            {
                selixyyap_instance::activate(window, token);
                return;
            }
            #[cfg(not(target_os = "linux"))]
            let _ = token;
            window.activate_window();
        })
        .is_ok()
}
