use std::{
    io::Write,
    path::Path,
    process::{Child, ChildStdin},
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};

use selixyyap_plugins::{Capability, cancel, hello, reply, request, welcome};
use serde_json::{Map, Value};

use super::{pipes::spawn, stop::stop};

pub(super) const START: Duration = Duration::from_secs(3);

pub struct Process {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<String>,
    pub(super) warm: bool,
    sent: u64,
}

impl Process {
    pub fn start(binary: &Path, data: &Path, wanted: &[Capability]) -> std::io::Result<Self> {
        let (child, input, lines) = spawn(binary, data)?;
        let mut process = Self {
            child,
            input: Some(input),
            lines,
            warm: false,
            sent: 0,
        };
        process.sent += 1;
        let greeting = hello(process.sent);
        let answer = process.exchange(&greeting, START);
        let greeted = answer.map(|answer| {
            wanted
                .iter()
                .try_for_each(|capability| welcome(&answer, *capability))
        });
        match greeted {
            Some(Ok(())) => Ok(process),
            refused => Err(std::io::Error::other(format!(
                "the plugin did not greet: {refused:?}"
            ))),
        }
    }

    fn send(&mut self, line: &str) -> Option<()> {
        let input = self.input.as_mut()?;
        writeln!(input, "{line}").ok()?;
        input.flush().ok()
    }

    fn exchange(&mut self, line: &str, wait: Duration) -> Option<Value> {
        self.send(line)?;
        let until = Instant::now() + wait;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(left) {
                Ok(received) => {
                    if let Some(answer) = reply(&received, self.sent) {
                        return answer.ok();
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    self.sent += 1;
                    self.send(&cancel(self.sent, self.sent - 1));
                    return None;
                }
                Err(RecvTimeoutError::Disconnected) => return None,
            }
        }
    }

    pub(super) fn ask(
        &mut self,
        op: &str,
        fields: Map<String, Value>,
        wait: Duration,
    ) -> Option<Value> {
        self.sent += 1;
        let line = request(self.sent, op, fields);
        self.exchange(&line, wait)
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        drop(self.input.take());
        stop(&mut self.child);
    }
}
