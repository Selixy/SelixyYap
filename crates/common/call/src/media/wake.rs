use std::sync::LazyLock;

use selixyyap_core::picture;
use tokio::sync::watch;

static FRAMES: LazyLock<watch::Sender<()>> = LazyLock::new(|| watch::Sender::new(()));

pub fn watch_frames() -> watch::Receiver<()> {
    picture::set_frame_wake(|| FRAMES.send_replace(()));
    FRAMES.subscribe()
}
