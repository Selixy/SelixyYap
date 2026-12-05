use super::{CF_DIB, CF_DIBV5, CF_HDROP, CF_OEMTEXT, CF_TEXT, CF_UNICODETEXT, open::Open};
use crate::paste::{
    api::{Clipboard, PICTURES, png},
    parse::bitmap,
};

pub(in crate::paste) fn read() -> Clipboard {
    let Some(open) = Open::new() else {
        tracing::debug!("could not open the clipboard");
        return Clipboard::Other;
    };
    let formats = open.formats();
    tracing::debug!(?formats, "the clipboard's formats");
    if formats.iter().any(|(format, _)| *format == CF_HDROP)
        && let Some(files) = open.files()
        && !files.is_empty()
    {
        return Clipboard::Files(files);
    }
    let text = [CF_TEXT, CF_OEMTEXT, CF_UNICODETEXT];
    if formats.iter().any(|(format, _)| text.contains(format)) {
        return Clipboard::Other;
    }
    for (kind, extension) in PICTURES {
        let expected = image::ImageFormat::from_mime_type(kind);
        for (format, name) in &formats {
            if !name.as_deref().is_some_and(|name| is_type(name, kind)) {
                continue;
            }
            let Some(bytes) = open.data(*format) else {
                continue;
            };
            if image::guess_format(bytes.bytes()).ok() == expected {
                return Clipboard::Picture(bytes.bytes().to_vec(), extension);
            }
        }
    }
    let Some((format, _)) = formats
        .iter()
        .find(|(format, _)| matches!(*format, CF_DIB | CF_DIBV5))
    else {
        return Clipboard::Other;
    };
    let pixels = open.data(*format).and_then(|dib| bitmap(dib.bytes()));
    drop(open);
    match pixels {
        Some(pixels) => png(&pixels),
        None => {
            tracing::debug!(format, "could not read the clipboard's bitmap");
            Clipboard::Other
        }
    }
}

fn is_type(name: &str, kind: &str) -> bool {
    let legacy = match kind {
        "image/png" => "PNG",
        "image/gif" => "GIF",
        "image/jpeg" => "JFIF",
        _ => "",
    };
    name.eq_ignore_ascii_case(kind) || name.eq_ignore_ascii_case(legacy)
}
