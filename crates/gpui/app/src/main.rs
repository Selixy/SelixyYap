use selixyyap_desktop_update::build_info::BuildInfo;

fn main() -> anyhow::Result<()> {
    selixyyap_instance::fix_mmap_threshold();
    if let Some(ran) = selixyyap_instance::run_stream_worker() {
        return ran;
    }
    if let Some(ran) = selixyyap_instance::run_decode_worker() {
        return ran;
    }
    selixyyap_core::sandbox::isolate();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    selixyyap_gpui::run(
        &arguments,
        BuildInfo::new(env!("CARGO_PKG_VERSION"), false, None, None),
    )
}
