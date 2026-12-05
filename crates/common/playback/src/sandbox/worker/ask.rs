use std::io::{Read, Seek, SeekFrom};

use selixyyap_model::chat::AnimationReader;

use crate::{
    sandbox::{ANIMATION, FRAMES, HEAD, LARGEST, SOUND, worker::link::ask},
    video::{ANIMATION_FRAMES, Shown},
};

fn head(kind: u8, width: u32, height: u32, size: u64) -> [u8; HEAD] {
    let mut head = [0; HEAD];
    head[0] = kind;
    head[1..5].copy_from_slice(&width.to_le_bytes());
    head[5..9].copy_from_slice(&height.to_le_bytes());
    head[9..].copy_from_slice(&size.to_le_bytes());
    head
}

fn numbers(from: &mut dyn Read, count: usize) -> std::io::Result<Vec<u32>> {
    let mut bytes = vec![0; count * 4];
    from.read_exact(&mut bytes)?;
    Ok(bytes
        .chunks_exact(4)
        .map(|number| u32::from_le_bytes([number[0], number[1], number[2], number[3]]))
        .collect())
}

pub fn animation(data: &[u8], width: u32, height: u32) -> Option<Shown> {
    let asked = ask(
        head(ANIMATION, width, height, data.len() as u64),
        &mut &data[..],
        |from| {
            let mut found = [0];
            from.read_exact(&mut found)?;
            if found[0] == 0 {
                return Ok(None);
            }
            let sizes = numbers(from, 3)?;
            let (shown_width, shown_height, count) = (sizes[0], sizes[1], sizes[2] as usize);
            if shown_width > width.max(1)
                || shown_height > height.max(1)
                || count > ANIMATION_FRAMES
            {
                return Err(std::io::ErrorKind::InvalidData.into());
            }
            let delays = numbers(from, count)?;
            let mut rgba = vec![0; shown_width as usize * shown_height as usize * 4];
            from.read_exact(&mut rgba)?;
            Ok(Some(Shown {
                width: shown_width,
                height: shown_height,
                rgba,
                delays,
            }))
        },
    );
    match asked {
        None => crate::video::first_picture(data, width, height),
        Some(answer) => answer.ok().flatten(),
    }
}

pub fn frames(
    mut file: AnimationReader,
    width: u32,
    height: u32,
) -> Box<dyn Iterator<Item = Vec<u8>>> {
    let Ok(size) = file.seek(SeekFrom::End(0)).and_then(|size| {
        file.rewind()?;
        Ok(size)
    }) else {
        return Box::new(std::iter::empty());
    };
    if size > LARGEST {
        return Box::new(std::iter::empty());
    }
    let mut frames = Vec::new();
    let asked = ask(head(FRAMES, width, height, size), &mut file, |from| {
        let mut more = [0];
        loop {
            from.read_exact(&mut more)?;
            match more[0] {
                0 => return Ok(()),
                1 if frames.len() < ANIMATION_FRAMES => {
                    let mut frame = vec![0; width as usize * height as usize * 4];
                    from.read_exact(&mut frame)?;
                    frames.push(frame);
                }
                _ => return Err(std::io::ErrorKind::InvalidData.into()),
            }
        }
    });
    match asked {
        None => crate::video::frames(file, width, height),
        Some(Ok(())) => Box::new(frames.into_iter()),
        Some(Err(_)) => Box::new(std::iter::empty()),
    }
}

pub fn sound(data: &[u8], longest_seconds: usize) -> anyhow::Result<Vec<i16>> {
    let longest = longest_seconds * crate::audio_io::RATE as usize * 2;
    let asked = ask(
        head(SOUND, longest_seconds as u32, 0, data.len() as u64),
        &mut &data[..],
        |from| {
            let mut found = [0];
            from.read_exact(&mut found)?;
            if found[0] == 0 {
                return Ok(None);
            }
            let mut count = [0; 8];
            from.read_exact(&mut count)?;
            let count = u64::from_le_bytes(count) as usize;
            if count > longest {
                return Err(std::io::ErrorKind::InvalidData.into());
            }
            let mut bytes = vec![0; count * 2];
            from.read_exact(&mut bytes)?;
            Ok(Some(
                bytes
                    .chunks_exact(2)
                    .map(|sample| i16::from_le_bytes([sample[0], sample[1]]))
                    .collect(),
            ))
        },
    );
    match asked {
        None => crate::video::decode_sound(data, longest_seconds),
        Some(Ok(Some(samples))) => Ok(samples),
        Some(Ok(None)) => anyhow::bail!("not a sound SelixyYap can play"),
        Some(Err(error)) => Err(anyhow::anyhow!(error).context("the decoding worker stopped")),
    }
}
