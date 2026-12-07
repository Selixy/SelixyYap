use selixyyap_core::chat::{Picture, Pixels};

const CHANNELS: usize = 4;

pub fn square(picture: &Picture) -> Picture {
    let side = picture.width.min(picture.height);
    let left = ((picture.width - side) / 2) as usize;
    let top = ((picture.height - side) / 2) as usize;
    let stride = picture.width as usize * CHANNELS;
    let rgba = picture
        .rgba
        .chunks_exact(stride.max(1))
        .skip(top)
        .take(side as usize)
        .flat_map(|row| &row[left * CHANNELS..(left + side as usize) * CHANNELS])
        .copied()
        .collect();
    Picture {
        width: side,
        height: side,
        rgba: Pixels::new(side, side, rgba),
        animation: None,
    }
}

#[cfg(test)]
mod tests {
    use selixyyap_core::chat::{Picture, Pixels};

    use super::square;

    #[test]
    fn a_wide_picture_keeps_its_middle_square() {
        let rgba = (0..8).flat_map(|pixel| [pixel; 4]).collect();
        let wide = Picture {
            width: 4,
            height: 2,
            rgba: Pixels::new(4, 2, rgba),
            animation: None,
        };
        let cut = square(&wide);
        assert_eq!((cut.width, cut.height), (2, 2));
        let reds: Vec<u8> = cut.rgba.iter().step_by(4).copied().collect();
        assert_eq!(reds, [1, 2, 5, 6]);
    }
}
