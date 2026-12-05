use std::{
    io::{BufReader, BufWriter, Read, Write},
    process::{Child, Command, Stdio},
    sync::{Mutex, PoisonError},
};

use crate::sandbox::{ARGUMENT, HEAD};

pub struct Link {
    pub child: Option<Child>,
    pub to: Box<dyn Write + Send>,
    pub from: Box<dyn Read + Send>,
}

struct Worker {
    spawn: Option<fn() -> std::io::Result<Link>>,
    link: Option<Link>,
}

#[cfg(not(test))]
static WORKER: Mutex<Worker> = Mutex::new(Worker {
    spawn: None,
    link: None,
});

#[cfg(test)]
thread_local! {
    static WORKER: Mutex<Worker> = const {
        Mutex::new(Worker {
            spawn: None,
            link: None,
        })
    };
}

fn with_worker<T>(use_it: impl FnOnce(&mut Worker) -> T) -> T {
    #[cfg(not(test))]
    return use_it(&mut WORKER.lock().unwrap_or_else(PoisonError::into_inner));
    #[cfg(test)]
    WORKER.with(|worker| use_it(&mut worker.lock().unwrap_or_else(PoisonError::into_inner)))
}

pub fn isolate() {
    isolate_with(spawn_self);
}

pub fn isolate_with(spawn: fn() -> std::io::Result<Link>) {
    with_worker(|worker| {
        worker.spawn = Some(spawn);
        worker.link = None;
    });
}

fn spawn_self() -> std::io::Result<Link> {
    let kept = ["SELIXYYAP_LOG", "LD_LIBRARY_PATH"]
        .into_iter()
        .filter_map(|name| std::env::var_os(name).map(|value| (name, value)));
    let mut child = Command::new(std::env::current_exe()?)
        .arg(ARGUMENT)
        .env_clear()
        .envs(kept)
        .current_dir("/")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;
    let to = child.stdin.take().ok_or(std::io::ErrorKind::BrokenPipe)?;
    let from = child.stdout.take().ok_or(std::io::ErrorKind::BrokenPipe)?;
    Ok(Link {
        child: Some(child),
        to: Box::new(BufWriter::new(to)),
        from: Box::new(BufReader::new(from)),
    })
}

pub(super) fn ask<T>(
    head: [u8; HEAD],
    body: &mut dyn Read,
    answer: impl FnOnce(&mut dyn Read) -> std::io::Result<T>,
) -> Option<std::io::Result<T>> {
    with_worker(|worker| {
        let spawn = worker.spawn?;
        let link = match &mut worker.link {
            Some(link) => link,
            empty => match spawn() {
                Ok(link) => empty.insert(link),
                Err(error) => return Some(Err(error)),
            },
        };
        let mut size = [0; 8];
        size.copy_from_slice(&head[9..]);
        let size = u64::from_le_bytes(size);
        let asked = link
            .to
            .write_all(&head)
            .and_then(|()| std::io::copy(&mut body.take(size), &mut link.to))
            .and_then(|sent| match sent == size {
                true => link.to.flush(),
                false => Err(std::io::ErrorKind::UnexpectedEof.into()),
            })
            .and_then(|()| answer(&mut link.from));
        if let Err(error) = &asked {
            tracing::warn!(%error, "the decoding worker stopped");
            if let Some(mut child) = worker.link.take().and_then(|link| link.child) {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
        Some(asked)
    })
}
