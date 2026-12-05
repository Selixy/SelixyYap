use selixyyap_core::chat::{Picture, Pixels};

#[test]
fn the_picture_goes_to_the_service_round_with_its_stride() {
    let picture = Picture {
        width: 64,
        height: 64,
        rgba: Pixels::new(64, 64, [9, 9, 9, 255].repeat(64 * 64)),
        animation: None,
    };
    let image = super::image::image_data(&picture).unwrap();
    let zbus::zvariant::Value::Structure(fields) = image else {
        panic!("not a structure");
    };
    let fields = fields.fields();
    assert_eq!(fields[0], zbus::zvariant::Value::from(64i32));
    assert_eq!(fields[2], zbus::zvariant::Value::from(256i32));
    let zbus::zvariant::Value::Array(bytes) = &fields[6] else {
        panic!("no pixels");
    };
    assert_eq!(bytes.len(), 64 * 64 * 4);
    assert_eq!(
        bytes.iter().next().unwrap(),
        &zbus::zvariant::Value::from(0u8)
    );
}
