use std::{
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{Arc, atomic::{AtomicU64, Ordering}, mpsc},
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use tokio::sync::mpsc::UnboundedSender;

use super::wire::Line;
use selixyyap_model::network::Network;

const GRACE: Duration = Duration::from_secs(3);

pub enum Incoming {
    Line(Line),
    Closed(Network),
}

pub struct Sidecar {
    child: Child,
    lines: Option<mpsc::Sender<String>>,
    ids: Arc<AtomicU64>,
    pub network: Network,
    pub started: Instant,
}

pub fn locate(program: &str) -> PathBuf {
    let name = format!("{program}{}", std::env::consts::EXE_SUFFIX);
    if let Some(path) = std::env::var_os("SELIXYYAP_SIDECAR").filter(|path| !path.is_empty()) {
        return path.into();
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(&name)))
        .filter(|beside| beside.is_file())
        .unwrap_or_else(|| name.into())
}

impl Sidecar {
    pub fn spawn(
        binary: &Path,
        network: Network,
        ids: Arc<AtomicU64>,
        inbox: UnboundedSender<Incoming>,
    ) -> std::io::Result<Self> {
        let mut command = Command::new(binary);
        if let Some(dir) = binary.parent() {
            let mut paths = vec![dir.to_path_buf()];
            paths.extend(std::env::var_os("LD_LIBRARY_PATH").iter().flat_map(std::env::split_paths));
            if let Ok(joined) = std::env::join_paths(paths) {
                command.env("LD_LIBRARY_PATH", joined);
            }
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let stdin = child.stdin.take().expect("stdin was piped");
        let stdout = child.stdout.take().expect("stdout was piped");
        let stderr = child.stderr.take().expect("stderr was piped");
        let (lines, queue) = mpsc::channel();
        std::thread::spawn(move || write_lines(stdin, queue));
        std::thread::spawn(move || read_lines(stdout, network, inbox));
        std::thread::spawn(move || log_lines(stderr));
        Ok(Self {
            child,
            lines: Some(lines),
            ids,
            network,
            started: Instant::now(),
        })
    }

    pub fn request(&mut self, method: &str, params: Value) -> u64 {
        let id = self.ids.fetch_add(1, Ordering::Relaxed) + 1;
        let line = json!({"id": id, "method": method, "params": params});
        tracing::debug!(target: "selixyyap::sidecar", id, method, "request");
        if let Some(lines) = &self.lines {
            let _ = lines.send(line.to_string());
        }
        id
    }

    pub fn stop(mut self) {
        self.request("shutdown", Value::Null);
        self.lines = None;
        std::thread::spawn(move || {
            let deadline = Instant::now() + GRACE;
            while Instant::now() < deadline {
                if matches!(self.child.try_wait(), Ok(Some(_))) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            let _ = self.child.kill();
            let _ = self.child.wait();
        });
    }
}

impl Drop for Sidecar {
    fn drop(&mut self) {
        self.lines = None;
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

fn write_lines(mut stdin: ChildStdin, queue: mpsc::Receiver<String>) {
    for line in queue {
        if writeln!(stdin, "{line}").and_then(|()| stdin.flush()).is_err() {
            return;
        }
    }
}

fn read_lines(stdout: impl std::io::Read, network: Network, inbox: UnboundedSender<Incoming>) {
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        match serde_json::from_str::<Line>(&line) {
            Ok(line) => {
                tracing::debug!(
                    target: "selixyyap::sidecar",
                    id = ?line.id,
                    event = ?line.event,
                    error = ?line.error,
                    items = line.result.as_ref().and_then(|result| result.as_array()).map(Vec::len),
                    "reply"
                );
                if inbox.send(Incoming::Line(line)).is_err() {
                    return;
                }
            }
            Err(error) => tracing::warn!(%error, "the sidecar said something unreadable"),
        }
    }
    let _ = inbox.send(Incoming::Closed(network));
}

fn log_lines(stderr: impl std::io::Read) {
    for line in BufReader::new(stderr).lines().map_while(Result::ok) {
        tracing::debug!(target: "selixyyap::sidecar", "{line}");
    }
}
