use selixyyap_core::i18n::tr;

const MEGABYTE: u64 = 1_000_000;

pub fn details_size((width, height): (u32, u32), bytes: u64) -> String {
    let megabytes = bytes.div_ceil(MEGABYTE).to_string();
    let size = tr("image_viewer.megabytes").replace("{size}", &megabytes);
    tr("image_viewer.dimensions")
        .replace("{width}", &width.to_string())
        .replace("{height}", &height.to_string())
        .replace("{size}", &size)
}
