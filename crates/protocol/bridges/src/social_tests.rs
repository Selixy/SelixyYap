use serde_json::{Value, json};
use std::os::unix::fs::PermissionsExt;
use tokio::sync::mpsc::{self, UnboundedReceiver};

use super::{BridgeCommand, BridgeEvent, Bridges, Config, actor::Pending, wire::Line};
use selixyyap_model::chat::{Command, Event};
use selixyyap_model::network::Network;
use selixyyap_model::social::SocialEvent;

pub(super) struct Fake {
    pub(super) dir: tempfile::TempDir,
    pub(super) bridges: Bridges,
    seen: UnboundedReceiver<Event>,
}

pub(super) fn fake() -> Fake {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("sidecar.sh");
    let log = dir.path().join("lines");
    std::fs::write(&script, format!("#!/bin/sh\ncat > {}\n", log.display())).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let (events, seen) = mpsc::unbounded_channel();
    let config = Config {
        root: dir.path().into(),
        sidecar: Some(script),
        key: Some([3; 32]),
    };
    Fake {
        bridges: Bridges::with(config, events),
        dir,
        seen,
    }
}

impl Fake {
    pub(super) fn social(&mut self) -> Vec<SocialEvent> {
        std::iter::from_fn(|| self.seen.try_recv().ok())
            .filter_map(|event| match event {
                Event::Bridge(BridgeEvent::Social(social)) => Some(social),
                _ => None,
            })
            .collect()
    }

    pub(super) fn pending(&self, wanted: impl Fn(&Pending) -> bool) -> u64 {
        *self
            .bridges
            .pending
            .iter()
            .find(|(_, pending)| wanted(pending))
            .unwrap()
            .0
    }
}

pub(super) fn line(value: Value) -> Line {
    serde_json::from_value(value).unwrap()
}

#[test]
fn the_window_blocks_and_answers_requests_through_the_sidecar() {
    let mut fake = fake();
    let network = Network::Messenger;
    fake.bridges.command(Command::Bridge(BridgeCommand::Block {
        network,
        user: "ms:a:bob".into(),
    }));
    fake.bridges
        .command(Command::Bridge(BridgeCommand::Unblock {
            network,
            user: "bob".into(),
        }));
    fake.bridges
        .command(Command::Bridge(BridgeCommand::RequestSend {
            network,
            user: "eve".into(),
        }));
    fake.bridges
        .command(Command::Bridge(BridgeCommand::RequestAccept {
            network,
            id: "r1".into(),
        }));
    fake.bridges
        .command(Command::Bridge(BridgeCommand::RequestDecline {
            network,
            id: "r2".into(),
        }));
    std::thread::sleep(std::time::Duration::from_millis(300));
    let text = std::fs::read_to_string(fake.dir.path().join("lines")).unwrap_or_default();
    let lines: Vec<Value> = text
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let call = |method: &str| {
        lines
            .iter()
            .find(|line| line["method"] == method)
            .unwrap_or(&Value::Null)
            .clone()
    };
    assert_eq!(
        call("block")["params"],
        json!({"network": "ms", "user": "ms:a:bob"})
    );
    assert_eq!(
        call("unblock")["params"],
        json!({"network": "ms", "user": "bob"})
    );
    assert_eq!(
        call("request.send")["params"],
        json!({"network": "ms", "user": "eve"})
    );
    assert_eq!(
        call("request.accept")["params"],
        json!({"network": "ms", "id": "r1"})
    );
    assert_eq!(
        call("request.decline")["params"],
        json!({"network": "ms", "id": "r2"})
    );
}
