use std::fmt::Write as _;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use chacha20poly1305::{
    XChaCha20Poly1305,
    aead::{
        generic_array::GenericArray,
        rand_core::{OsRng, RngCore},
        stream::{EncryptorBE32, NewStream, StreamBE32, StreamPrimitive},
    },
};

pub type Key = [u8; 32];

const MAGIC: &[u8; 4] = b"YFC1";
const LOGIN: usize = 64;
const PREFIX: usize = 19;
const TAG: usize = 16;
const CHUNK: usize = 64 * 1024;

pub fn new_key() -> Key {
    let mut key = [0; 32];
    OsRng.fill_bytes(&mut key);
    key
}

pub fn write_key(key: &Key) -> String {
    let mut hex = String::with_capacity(key.len() * 2);
    for byte in key {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

pub fn read_key(hex: &str) -> Option<Key> {
    let mut key = [0; 32];
    if hex.len() != key.len() * 2 {
        return None;
    }
    for (byte, pair) in key.iter_mut().zip(hex.as_bytes().chunks(2)) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(key)
}

pub fn is_sealed(file: &Path) -> bool {
    let mut start = [0; MAGIC.len()];
    std::fs::File::open(file)
        .and_then(|mut file| file.read_exact(&mut start))
        .is_ok_and(|()| &start == MAGIC)
}

pub fn seal<W: Write>(mut out: W, key: &Key, login: &str) -> std::io::Result<Sealing<W>> {
    if login.len() != LOGIN {
        return Err(std::io::Error::other("not a login's hash"));
    }
    let mut prefix = [0; PREFIX];
    OsRng.fill_bytes(&mut prefix);
    out.write_all(MAGIC)?;
    out.write_all(login.as_bytes())?;
    out.write_all(&prefix)?;
    Ok(Sealing {
        out,
        stream: EncryptorBE32::new(key.into(), (&prefix).into()),
        chunk: Vec::with_capacity(CHUNK + TAG),
    })
}

pub struct Sealing<W> {
    out: W,
    stream: EncryptorBE32<XChaCha20Poly1305>,
    chunk: Vec<u8>,
}

impl<W: Write> Write for Sealing<W> {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        let taken = data.len().min(CHUNK - self.chunk.len());
        self.chunk.extend_from_slice(&data[..taken]);
        if self.chunk.len() == CHUNK {
            self.stream
                .encrypt_next_in_place(b"", &mut self.chunk)
                .map_err(|_| std::io::Error::other("could not encrypt"))?;
            self.out.write_all(&self.chunk)?;
            self.chunk.clear();
        }
        Ok(taken)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.out.flush()
    }
}

impl<W: Write> Sealing<W> {
    pub fn finish(mut self) -> std::io::Result<W> {
        self.stream
            .encrypt_last_in_place(b"", &mut self.chunk)
            .map_err(|_| std::io::Error::other("could not encrypt"))?;
        self.out.write_all(&self.chunk)?;
        Ok(self.out)
    }
}

pub fn open(file: &Path, key: &Key) -> std::io::Result<(String, Opening<std::fs::File>)> {
    let mut input = std::fs::File::open(file)?;
    let mut header = [0; HEADER];
    input.read_exact(&mut header)?;
    let (magic, rest) = header.split_at(MAGIC.len());
    let (login, prefix) = rest.split_at(LOGIN);
    let invalid = |why| std::io::Error::new(std::io::ErrorKind::InvalidData, why);
    if magic != MAGIC {
        return Err(invalid("not a file SelixyYap encrypted"));
    }
    let size = input.metadata()?.len();
    let (length, chunks) = chunks(size).ok_or_else(|| invalid("cut short"))?;
    let login = String::from_utf8_lossy(login).into_owned();
    Ok((
        login,
        Opening {
            input,
            stream: StreamBE32::new(key.into(), GenericArray::from_slice(prefix)),
            length,
            chunks,
            last: size - HEADER as u64 - (chunks - 1) * SEALED_CHUNK,
            open: None,
            chunk: Vec::with_capacity(SEALED_CHUNK as usize),
            position: 0,
        },
    ))
}

const HEADER: usize = MAGIC.len() + LOGIN + PREFIX;
const SEALED_CHUNK: u64 = (CHUNK + TAG) as u64;

fn chunks(size: u64) -> Option<(u64, u64)> {
    let body = size.checked_sub(HEADER as u64)?;
    let chunks = body.div_ceil(SEALED_CHUNK).max(1);
    let last = body.checked_sub((chunks - 1) * SEALED_CHUNK)?;
    (last >= TAG as u64 && chunks <= u64::from(u32::MAX)).then_some(())?;
    Some((body - chunks * TAG as u64, chunks))
}

pub fn length(size: u64) -> Option<u64> {
    Some(chunks(size)?.0)
}

pub struct Opening<R> {
    input: R,
    stream: StreamBE32<XChaCha20Poly1305>,
    length: u64,
    chunks: u64,
    last: u64,
    open: Option<u64>,
    chunk: Vec<u8>,
    position: u64,
}

impl<R: Read + Seek> Opening<R> {
    pub fn length(&self) -> u64 {
        self.length
    }

    fn load(&mut self, index: u64) -> std::io::Result<()> {
        self.open = None;
        self.chunk.clear();
        let last = index == self.chunks - 1;
        let size = if last { self.last } else { SEALED_CHUNK };
        self.input
            .seek(SeekFrom::Start(HEADER as u64 + index * SEALED_CHUNK))?;
        (&mut self.input).take(size).read_to_end(&mut self.chunk)?;
        let opened = (self.chunk.len() as u64 == size)
            .then(|| {
                self.stream
                    .decrypt_in_place(index as u32, last, b"", &mut self.chunk)
                    .ok()
            })
            .flatten();
        if opened.is_none() {
            self.chunk.clear();
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "changed or cut short",
            ));
        }
        self.open = Some(index);
        Ok(())
    }
}

impl<R: Read + Seek> Read for Opening<R> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        let index = (self.position / CHUNK as u64).min(self.chunks - 1);
        if self.open != Some(index) {
            self.load(index)?;
        }
        let at = (self.position - index * CHUNK as u64) as usize;
        let taken = out.len().min(self.chunk.len().saturating_sub(at));
        out[..taken].copy_from_slice(&self.chunk[at..at + taken]);
        self.position += taken as u64;
        Ok(taken)
    }
}

impl<R: Read + Seek> Seek for Opening<R> {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        let position = match to {
            SeekFrom::Start(position) => Some(position),
            SeekFrom::End(offset) => self.length.checked_add_signed(offset),
            SeekFrom::Current(offset) => self.position.checked_add_signed(offset),
        };
        self.position = position.ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "before the start")
        })?;
        Ok(self.position)
    }
}

pub fn relabel(file: &Path, earlier: &str, login: &str) -> std::io::Result<()> {
    if login.len() != LOGIN {
        return Ok(());
    }
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(file)?;
    let mut start = [0; MAGIC.len() + LOGIN];
    match file.read_exact(&mut start) {
        Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(()),
        read => read?,
    }
    if start[..MAGIC.len()] != *MAGIC || start[MAGIC.len()..] != *earlier.as_bytes() {
        return Ok(());
    }
    file.seek(SeekFrom::Start(MAGIC.len() as u64))?;
    file.write_all(login.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sealed(data: &[u8], key: &Key) -> Vec<u8> {
        let mut sealing = seal(Vec::new(), key, &"a".repeat(LOGIN)).unwrap();
        sealing.write_all(data).unwrap();
        sealing.finish().unwrap()
    }

    fn opened(file: &[u8], key: &Key) -> std::io::Result<Vec<u8>> {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("file");
        std::fs::write(&path, file).unwrap();
        let (login, mut opening) = open(&path, key)?;
        assert_eq!(login, "a".repeat(LOGIN));
        let mut data = Vec::new();
        opening.read_to_end(&mut data)?;
        Ok(data)
    }

    #[test]
    fn opens_what_it_sealed_and_nothing_else() {
        let key = new_key();
        for length in [0, 10, CHUNK, CHUNK * 2 + 5] {
            let data: Vec<u8> = (0..length).map(|at| at as u8).collect();
            let file = sealed(&data, &key);
            if let Some(start) = data.get(..10) {
                assert!(!file.windows(10).any(|window| window == start));
            }
            assert_eq!(opened(&file, &key).unwrap(), data);
            for cut in [1, TAG, TAG + 1] {
                if file.len() > MAGIC.len() + LOGIN + PREFIX + cut {
                    assert!(opened(&file[..file.len() - cut], &key).is_err());
                }
            }
            let mut changed = file.clone();
            *changed.last_mut().unwrap() ^= 1;
            assert!(opened(&changed, &key).is_err());
            assert!(opened(&file, &new_key()).is_err());
        }
        let key = new_key();
        assert_eq!(read_key(&write_key(&key)), Some(key));
        assert_eq!(read_key("zz"), None);
    }

    #[test]
    fn reads_from_wherever_it_seeks() {
        let key = new_key();
        let data: Vec<u8> = (0..CHUNK * 3 + 100).map(|at| (at % 251) as u8).collect();
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("file");
        std::fs::write(&path, sealed(&data, &key)).unwrap();
        assert_eq!(
            length(std::fs::metadata(&path).unwrap().len()),
            Some(data.len() as u64)
        );
        let (_, mut opening) = open(&path, &key).unwrap();
        assert_eq!(opening.length(), data.len() as u64);
        let mut read = |to: SeekFrom, length: usize| {
            opening.seek(to).unwrap();
            let mut out = vec![0; length];
            opening.read_exact(&mut out).map(|()| out)
        };
        let across = CHUNK - 10;
        assert_eq!(
            read(SeekFrom::Start(across as u64), 20).unwrap(),
            &data[across..across + 20]
        );
        assert_eq!(
            read(SeekFrom::End(-50), 50).unwrap(),
            &data[data.len() - 50..]
        );
        assert_eq!(read(SeekFrom::Start(0), 5).unwrap(), &data[..5]);
        assert_eq!(
            read(SeekFrom::Current(CHUNK as i64), 5).unwrap(),
            &data[CHUNK + 5..CHUNK + 10]
        );
        assert!(read(SeekFrom::End(-2), 5).is_err(), "past the end");
    }
}
