use selixyyap_model::chat::{Attachment, Fetch, Picture, Pixels, Placement};

use super::*;

const WIDTH: u32 = 480;
const HEIGHT: u32 = 270;
const SKY_TOP: [f32; 3] = [38.0, 28.0, 92.0];
const SKY_LOW: [f32; 3] = [236.0, 132.0, 168.0];
const SUN: [f32; 3] = [255.0, 226.0, 170.0];
const HILLS: [f32; 3] = [24.0, 18.0, 52.0];

fn pixel(x: u32, y: u32) -> [u8; 4] {
    let (fx, fy) = (x as f32 / WIDTH as f32, y as f32 / HEIGHT as f32);
    let ridge = 0.72 + 0.06 * (fx * 9.0).sin() + 0.04 * (fx * 23.0).cos();
    let sun = ((fx - 0.68).powi(2) * 3.2 + (fy - 0.52).powi(2)).sqrt();
    let color = if fy > ridge {
        HILLS
    } else if sun < 0.11 {
        SUN
    } else {
        [0, 1, 2].map(|i| SKY_TOP[i] + (SKY_LOW[i] - SKY_TOP[i]) * fy / ridge)
    };
    [color[0] as u8, color[1] as u8, color[2] as u8, 255]
}

pub(super) fn landscape() -> Attachment {
    let rgba = (0..HEIGHT)
        .flat_map(|y| (0..WIDTH).flat_map(move |x| pixel(x, y)))
        .collect();
    Attachment {
        id: None,
        name: "dusk.png".into(),
        size: None,
        image: true,
        dimensions: Some((WIDTH, HEIGHT)),
        preview: Some(Arc::new(Picture {
            width: WIDTH,
            height: HEIGHT,
            rgba: Pixels::new(WIDTH, HEIGHT, rgba),
            animation: None,
        })),
        preview_failed: false,
        text: Default::default(),
        fetch: Fetch::Done,
        placement: Placement::Message,
        spoiler: false,
        video: false,
        gif: None,
        url: None,
        description: None,
    }
}
