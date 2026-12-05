use selixyyap_core::{logging, stream_worker};

pub fn run_stream_worker() -> Option<anyhow::Result<()>> {
    if std::env::args().nth(1).as_deref() != Some(stream_worker::ARGUMENT) {
        return None;
    }
    logging::init_to_stderr();
    Some(stream_worker::run())
}
