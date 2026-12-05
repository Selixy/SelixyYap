use zbus::zvariant::{StructureBuilder, Value};

use crate::picture::round;

pub(super) fn image_data(picture: &selixyyap_core::chat::Picture) -> Option<Value<'static>> {
    let round = round(picture.width, picture.height, &picture.rgba)?;
    let side = i32::try_from(round.side).ok()?;
    let structure = StructureBuilder::new()
        .add_field(side)
        .add_field(side)
        .add_field(side.checked_mul(4)?)
        .add_field(true)
        .add_field(8i32)
        .add_field(4i32)
        .add_field(round.rgba)
        .build()
        .ok()?;
    Some(Value::from(structure))
}

pub(super) fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
