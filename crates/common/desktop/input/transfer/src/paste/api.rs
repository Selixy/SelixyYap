use std::path::PathBuf;

use super::platform;

pub enum Clipboard {
    Files(Vec<PathBuf>),
    Picture(Vec<u8>, &'static str),
    Other,
}

pub(super) const PICTURES: [(&str, &str); 4] = [
    ("image/png", "png"),
    ("image/gif", "gif"),
    ("image/webp", "webp"),
    ("image/jpeg", "jpg"),
];

pub fn read() -> Clipboard {
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            match platform::wayland::read() {
                Ok(clipboard) => return clipboard,
                Err(error) => tracing::debug!(%error, "could not read the Wayland clipboard"),
            }
        }
        platform::x11::read().unwrap_or_else(|error| {
            tracing::debug!(%error, "could not read the X11 clipboard");
            Clipboard::Other
        })
    }
    #[cfg(windows)]
    {
        platform::windows::read()
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        read_arboard()
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
fn read_arboard() -> Clipboard {
    let Ok(mut clipboard) = arboard::Clipboard::new() else {
        return Clipboard::Other;
    };
    if let Ok(files) = clipboard.get().file_list() {
        let files: Vec<_> = files.into_iter().filter(|path| path.is_file()).collect();
        if !files.is_empty() {
            return Clipboard::Files(files);
        }
    }
    if clipboard.get_text().is_ok() {
        return Clipboard::Other;
    }
    let Ok(picture) = clipboard.get_image() else {
        return Clipboard::Other;
    };
    let Some(pixels) = image::RgbaImage::from_raw(
        picture.width as u32,
        picture.height as u32,
        picture.bytes.into_owned(),
    ) else {
        return Clipboard::Other;
    };
    png(&pixels)
}

#[cfg_attr(
    target_os = "linux",
    allow(dead_code, reason = "Linux pastes pictures as they come")
)]
pub(super) fn png(pixels: &image::RgbaImage) -> Clipboard {
    let mut png = std::io::Cursor::new(Vec::new());
    match pixels.write_to(&mut png, image::ImageFormat::Png) {
        Ok(()) => Clipboard::Picture(png.into_inner(), "png"),
        Err(error) => {
            tracing::debug!(%error, "could not save a pasted picture as PNG");
            Clipboard::Other
        }
    }
}
