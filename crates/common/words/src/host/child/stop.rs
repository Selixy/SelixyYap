use std::{
    process::Child,
    time::{Duration, Instant},
};

const GRACE: Duration = Duration::from_millis(200);
const LOOK: Duration = Duration::from_millis(5);

pub(super) fn stop(child: &mut Child) {
    let until = Instant::now() + GRACE;
    while Instant::now() < until {
        if matches!(child.try_wait(), Ok(Some(_))) {
            return;
        }
        std::thread::sleep(LOOK);
    }
    if let Err(error) = child.kill().and_then(|()| child.wait().map(drop)) {
        tracing::debug!(%error, "the plugin was already gone");
    }
}
