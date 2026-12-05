use selixyyap_model::chat::{AnimationReader, Picture, Pixels, fit};

use crate::video::{Next, Video};

pub fn still_at(file: &std::path::Path, width: u32, height: u32) -> Option<((u32, u32), Picture)> {
    let opened = std::io::BufReader::new(std::fs::File::open(file).ok()?);
    let mut video = Video::open(AnimationReader::Disk(opened), false)?;
    let side = (video.width, video.height);
    let (width, height) = fit(side.0, side.1, width, height);
    loop {
        match video.decode().ok()? {
            Next::Picture(_) => break,
            Next::Sound(_) => continue,
            Next::End => return None,
        }
    }
    let mut rgba = vec![0; width as usize * height as usize * 4];
    video.picture(&mut rgba, width, height).ok()?;
    let picture = Picture {
        width,
        height,
        rgba: Pixels::new(width, height, rgba),
        animation: None,
    };
    Some((side, picture))
}
