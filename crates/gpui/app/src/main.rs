fn main() -> anyhow::Result<()> {
    selixyyap_instance::fix_mmap_threshold();
    if let Some(ran) = selixyyap_instance::run_stream_worker() {
        return ran;
    }
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    selixyyap_gpui::run(&arguments)
}
