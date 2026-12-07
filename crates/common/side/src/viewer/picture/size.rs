use selixyyap_core::chat::Attachment;

const SIDE_ALONE: f32 = 24.0;
const SIDE_SEVERAL: f32 = 76.0;
const ENDS: f32 = 176.0;
const NARROW_SIDES: f32 = 544.0;
const END_ALONE: f32 = 36.0;
const END_SEVERAL: f32 = 88.0;

pub fn natural_size(full: Option<(u32, u32)>, attachment: &Attachment) -> (u32, u32) {
    let (width, height) = attachment
        .dimensions
        .or(full)
        .or_else(|| {
            attachment
                .preview
                .as_ref()
                .map(|preview| (preview.width, preview.height))
        })
        .unwrap_or((1, 1));
    (width.max(1), height.max(1))
}

fn contained((width, height): (u32, u32), (across, down): (f32, f32)) -> (u32, u32) {
    let (width, height) = (f64::from(width.max(1)), f64::from(height.max(1)));
    let (across, down) = (f64::from(across.max(1.0)), f64::from(down.max(1.0)));
    let narrowed = (across / width).min(1.0);
    let (width, height) = ((width * narrowed).round(), (height * narrowed).round());
    let lowered = (down / height).min(1.0);
    (
        (width * lowered).round().max(1.0) as u32,
        (height * lowered).round().max(1.0) as u32,
    )
}

pub fn fitted(natural: (u32, u32), view: (f32, f32), several: bool) -> (f32, f32) {
    let (side, end) = if several {
        (SIDE_SEVERAL, END_SEVERAL)
    } else {
        (SIDE_ALONE, END_ALONE)
    };
    let tall = contained(natural, (view.0 - 2.0 * side, view.1 - ENDS));
    let wide = contained(natural, (view.0 - NARROW_SIDES, view.1 - 2.0 * end));
    let chosen = if tall.0 >= wide.0 { tall } else { wide };
    let (width, height) = contained(natural, (chosen.0 as f32, chosen.1 as f32));
    (width as f32, height as f32)
}

#[cfg(test)]
mod tests {
    use super::fitted;

    #[test]
    fn a_photo_takes_the_size_the_web_client_gives_it() {
        let view = (1280.0, 800.0);
        assert_eq!(fitted((4032, 3024), view, false), (832.0, 624.0));
        assert_eq!(fitted((3024, 4032), view, false), (546.0, 728.0));
        assert_eq!(fitted((1836, 3264), view, false), (409.0, 728.0));
    }
}
