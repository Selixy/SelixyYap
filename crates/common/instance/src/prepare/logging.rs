use selixyyap_core::logging;

pub fn init_logging(arguments: &[String]) {
    #[cfg(all(windows, feature = "window"))]
    match data_directory(arguments) {
        Some(directory) if !has_console() => {
            logging::init_to_file(&directory.join("selixyyap.log"))
        }
        _ => logging::init(),
    }
    #[cfg(not(all(windows, feature = "window")))]
    {
        let _ = arguments;
        logging::init();
    }
}

#[cfg(all(windows, feature = "window"))]
fn has_console() -> bool {
    use windows_sys::Win32::{
        Foundation::INVALID_HANDLE_VALUE,
        System::Console::{ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_OUTPUT_HANDLE},
    };
    unsafe {
        let output = GetStdHandle(STD_OUTPUT_HANDLE);
        (!output.is_null() && output != INVALID_HANDLE_VALUE)
            || AttachConsole(ATTACH_PARENT_PROCESS) != 0
    }
}

#[cfg(all(windows, feature = "window"))]
fn data_directory(arguments: &[String]) -> Option<std::path::PathBuf> {
    match arguments
        .iter()
        .position(|argument| argument == "--data-dir")
    {
        Some(index) => arguments.get(index + 1).map(Into::into),
        None => selixyyap_core::default_directory().ok(),
    }
}
