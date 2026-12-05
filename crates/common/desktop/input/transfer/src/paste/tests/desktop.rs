#[cfg(target_os = "linux")]
use crate::paste::platform::wayland;
use crate::paste::{Clipboard, read};

#[test]
#[ignore = "reads the desktop clipboard"]
fn reads_the_desktop_clipboard() {
    #[cfg(target_os = "linux")]
    if let Err(error) = wayland::read() {
        println!("wayland error {error:?}");
    }
    match read() {
        Clipboard::Files(files) => println!("files {files:?}"),
        Clipboard::Picture(bytes, extension) => println!("picture {extension} {}", bytes.len()),
        Clipboard::Other => println!("other"),
    }
}
