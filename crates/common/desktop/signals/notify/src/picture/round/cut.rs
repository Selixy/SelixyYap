pub const MAX_SIDE: u32 = 256;

#[derive(Debug, PartialEq, Eq)]
pub struct Round {
    pub side: u32,
    pub rgba: Vec<u8>,
}

pub fn round(width: u32, height: u32, pixels: &[u8]) -> Option<Round> {
    let (w, h) = (width as usize, height as usize);
    if w == 0 || h == 0 || pixels.len() < w.checked_mul(h)?.checked_mul(4)? {
        return None;
    }
    let source = w.min(h);
    let side = source.min(MAX_SIDE as usize);
    let scale = source as f32 / side as f32;
    let (left, top) = ((w - source) as f32 / 2.0, (h - source) as f32 / 2.0);
    let radius = side as f32 / 2.0;
    let mut rgba = Vec::with_capacity(side * side * 4);
    for y in 0..side {
        for x in 0..side {
            let (dx, dy) = (x as f32 + 0.5 - radius, y as f32 + 0.5 - radius);
            let cover = (radius + 0.5 - dx.hypot(dy)).clamp(0.0, 1.0);
            if cover == 0.0 {
                rgba.extend_from_slice(&[0; 4]);
                continue;
            }
            let at = (
                left + (x as f32 + 0.5) * scale - 0.5,
                top + (y as f32 + 0.5) * scale - 0.5,
            );
            let mut pixel = sample(pixels, w, h, at);
            pixel[3] *= cover;
            rgba.extend(pixel.map(|channel| channel.round().clamp(0.0, 255.0) as u8));
        }
    }
    Some(Round {
        side: side as u32,
        rgba,
    })
}

fn sample(pixels: &[u8], width: usize, height: usize, at: (f32, f32)) -> [f32; 4] {
    let x = at.0.clamp(0.0, (width - 1) as f32);
    let y = at.1.clamp(0.0, (height - 1) as f32);
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(width - 1), (y0 + 1).min(height - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let corners = [
        (x0, y0, (1.0 - fx) * (1.0 - fy)),
        (x1, y0, fx * (1.0 - fy)),
        (x0, y1, (1.0 - fx) * fy),
        (x1, y1, fx * fy),
    ];
    let mut mixed = [0.0; 4];
    for (cx, cy, weight) in corners {
        let start = (cy * width + cx) * 4;
        let opacity = f32::from(pixels[start + 3]) * weight;
        for channel in 0..3 {
            mixed[channel] += f32::from(pixels[start + channel]) * opacity;
        }
        mixed[3] += opacity;
    }
    if mixed[3] <= 0.0 {
        return [0.0; 4];
    }
    let opacity = mixed[3];
    [
        mixed[0] / opacity,
        mixed[1] / opacity,
        mixed[2] / opacity,
        opacity,
    ]
}
