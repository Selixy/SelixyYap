use wayland_client::Connection;

use super::{Drag, State};

pub unsafe fn watch(
    display: std::ptr::NonNull<std::ffi::c_void>,
    report: impl Fn(Drag) + Send + 'static,
) {
    let display = display.as_ptr() as usize;
    let thread = std::thread::Builder::new()
        .name("selixyyap-drop".into())
        .stack_size(128 * 1024)
        .spawn(move || {
            let backend = unsafe {
                wayland_backend::client::Backend::from_foreign_display(display as *mut _)
            };
            let connection = Connection::from_backend(backend);
            tracing::debug!("watching for files dropped on the window");
            let mut queue = connection.new_event_queue();
            connection.display().get_registry(&queue.handle(), ());
            let mut state = State {
                report: Box::new(report),
                connection,
                manager: None,
                seats: Vec::new(),
                offer: None,
                left: None,
            };
            loop {
                if let Err(error) = queue.blocking_dispatch(&mut state) {
                    tracing::warn!(%error, "files can no longer be dropped on the window");
                    return;
                }
            }
        });
    if let Err(error) = thread {
        tracing::warn!(%error, "could not watch for files dropped on the window");
    }
}
