use std::io::{BufReader, BufWriter, Read, Write};

use anyhow::{Result, bail};

use crate::sandbox::{ANIMATION, FRAMES, HEAD, LARGEST, SOUND, confine};

pub fn run() -> Result<()> {
    confine();
    serve(std::io::stdin().lock(), std::io::stdout().lock())
}

pub(super) fn serve(from: impl Read, to: impl Write) -> Result<()> {
    let (mut from, mut to) = (BufReader::new(from), BufWriter::new(to));
    loop {
        let mut head = [0; HEAD];
        match from.read_exact(&mut head) {
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(()),
            read => read?,
        }
        let number = |at: usize| u32::from_le_bytes([
            head[at],
            head[at + 1],
            head[at + 2],
            head[at + 3],
        ]);
        let (width, height) = (number(1), number(5));
        let mut size = [0; 8];
        size.copy_from_slice(&head[9..]);
        let size = u64::from_le_bytes(size);
        if size > LARGEST {
            bail!("a request of {size} bytes is too large");
        }
        let mut data = vec![0; size as usize];
        from.read_exact(&mut data)?;
        match head[0] {
            ANIMATION => answer_animation(&data, width, height, &mut to)?,
            FRAMES => answer_frames(data, width, height, &mut to)?,
            SOUND => answer_sound(&data, width as usize, &mut to)?,
            kind => bail!("no request of kind {kind}"),
        }
        to.flush()?;
    }
}

fn answer_animation(data: &[u8], width: u32, height: u32, to: &mut impl Write) -> Result<()> {
    let Some(shown) = crate::video::first_picture(data, width, height) else {
        return Ok(to.write_all(&[0])?);
    };
    to.write_all(&[1])?;
    for number in [shown.width, shown.height, shown.delays.len() as u32] {
        to.write_all(&number.to_le_bytes())?;
    }
    for delay in &shown.delays {
        to.write_all(&delay.to_le_bytes())?;
    }
    Ok(to.write_all(&shown.rgba)?)
}

fn answer_frames(data: Vec<u8>, width: u32, height: u32, to: &mut impl Write) -> Result<()> {
    for frame in crate::video::frames(std::io::Cursor::new(data), width, height) {
        to.write_all(&[1])?;
        to.write_all(&frame)?;
    }
    Ok(to.write_all(&[0])?)
}

fn answer_sound(data: &[u8], longest_seconds: usize, to: &mut impl Write) -> Result<()> {
    let samples = match crate::video::decode_sound(data, longest_seconds) {
        Ok(samples) => samples,
        Err(error) => {
            tracing::debug!(error = format!("{error:#}"), "could not decode a sound");
            return Ok(to.write_all(&[0])?);
        }
    };
    to.write_all(&[1])?;
    to.write_all(&(samples.len() as u64).to_le_bytes())?;
    for sample in samples {
        to.write_all(&sample.to_le_bytes())?;
    }
    Ok(())
}
