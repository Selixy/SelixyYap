use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin},
    sync::{Arc, atomic::{AtomicU64, Ordering}, mpsc},
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use tokio::sync::mpsc::UnboundedSender;

use super::wire::Line;
use selixyyap_plugins::{CONTRACT, command};
use selixyyap_model::network::Network;

const GRACE: Duration = Duration::from_secs(3);

pub enum Incoming {
    Line(Line),
    Closed(Network, Instant),
}

pub struct Sidecar {
    child: Child,
    lines: Option<mpsc::Sender<String>>,
    ids: Arc<AtomicU64>,
    pub network: Network,
    pub started: Instant,
}

impl Sidecar {
    pub fn spawn(
        binary: &Path,
        data: &Path,
        network: Network,
        ids: Arc<AtomicU64>,
        inbox: UnboundedSender<Incoming>,
    ) -> std::io::Result<Self> {
        let mut child = command(binary, data).spawn()?;
        let stdin = child.stdin.take().expect("stdin was piped");
        let stdout = child.stdout.take().expect("stdout was piped");
        let (lines, queue) = mpsc::channel();
        let started = Instant::now();
        std::thread::spawn(move || write_lines(stdin, queue));
        std::thread::spawn(move || read_lines(stdout, (network, started), inbox));
        Ok(Self {
            child,
            lines: Some(lines),
            ids,
            network,
            started,
        })
    }

    pub fn request(&mut self, method: &str, params: Value) -> u64 {
        let id = self.ids.fetch_add(1, Ordering::Relaxed) + 1;
        let line = json!({
            "id": id,
            "op": method,
            "contract": CONTRACT,
            "params": params,
        });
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

fn read_lines(
    stdout: impl std::io::Read,
    (network, started): (Network, Instant),
    inbox: UnboundedSender<Incoming>,
) {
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
    let _ = inbox.send(Incoming::Closed(network, started));
}
