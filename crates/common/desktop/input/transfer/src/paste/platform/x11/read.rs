use std::error::Error;

use x11rb::{
    connection::Connection,
    protocol::xproto::{Atom, ConnectionExt, CreateWindowAux, EventMask, WindowClass},
};

use super::{TEXT, reader::Reader};
use crate::paste::{
    api::{Clipboard, PICTURES},
    files,
};

pub(in crate::paste) fn read() -> Result<Clipboard, Box<dyn Error>> {
    let (connection, screen) = x11rb::connect(None)?;
    let names = [
        "CLIPBOARD",
        "SELIXYYAP_PASTE",
        "INCR",
        "TARGETS",
        "text/uri-list",
    ]
    .into_iter()
    .chain(TEXT)
    .chain(PICTURES.map(|(kind, _)| kind));
    let cookies = names
        .map(|name| connection.intern_atom(false, name.as_bytes()))
        .collect::<Result<Vec<_>, _>>()?;
    let atoms = cookies
        .into_iter()
        .map(|cookie| Ok(cookie.reply()?.atom))
        .collect::<Result<Vec<Atom>, Box<dyn Error>>>()?;
    let [clipboard, property, incr, targets, uri_list] = atoms[..5] else {
        unreachable!()
    };
    let (text, pictures) = atoms[5..].split_at(TEXT.len());

    let window = connection.generate_id()?;
    let root = connection.setup().roots[screen].root;
    connection.create_window(
        x11rb::COPY_DEPTH_FROM_PARENT,
        window,
        root,
        0,
        0,
        1,
        1,
        0,
        WindowClass::INPUT_ONLY,
        x11rb::COPY_FROM_PARENT,
        &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE),
    )?;
    let reader = Reader {
        connection,
        window,
        clipboard,
        property,
        incr,
    };

    let Some(offered) = reader.get(targets)? else {
        return Ok(Clipboard::Other);
    };
    let offered: Vec<Atom> = offered
        .chunks_exact(4)
        .map(|atom| u32::from_ne_bytes(atom.try_into().unwrap()))
        .collect();
    if offered.contains(&uri_list)
        && let Some(list) = reader.get(uri_list)?
    {
        let found = files(&String::from_utf8_lossy(&list));
        if !found.is_empty() {
            return Ok(Clipboard::Files(found));
        }
    }
    if text.iter().any(|kind| offered.contains(kind)) {
        return Ok(Clipboard::Other);
    }
    for (kind, (_, extension)) in pictures.iter().zip(PICTURES) {
        if offered.contains(kind)
            && let Some(bytes) = reader.get(*kind)?
        {
            return Ok(Clipboard::Picture(bytes, extension));
        }
    }
    Ok(Clipboard::Other)
}
