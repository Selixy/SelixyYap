use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::PathBuf,
    sync::{Arc, atomic::AtomicU64},
    time::{Duration, Instant},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

use super::{
    BridgeEvent, BridgeStatus, key, linked, plugin, trusted,
    sidecar::{Incoming, Sidecar},
    timeline::Timeline,
    view::Person,
    wire::Line,
};
use selixyyap_model::chat::{ChatRoom, Event};
use selixyyap_i18n::i18n::tr;
use selixyyap_model::network::Network;

const LONGEST_WAIT: Duration = Duration::from_secs(60);
const STABLE: Duration = Duration::from_secs(60);
pub(super) const BATCH: usize = 256;

pub(super) enum Pending {
    Hello { network: Network },
    History { room: String },
    Send { room: String, local: Option<String> },
    Edit { room: String, item: String },
    Delete { room: String, id: String },
    React { room: String, id: String, key: String },
    Unlink { network: Network },
    Link { network: Network },
    Resync { network: Network },
    Leave { room: String },
    Members { room: String },
    Person { room: String },
    Social { network: Network, capability: selixyyap_model::social::Capability },
    Blocklist { network: Network },
    RequestList { network: Network },
    Media { room: String, id: String, target: PathBuf },
    Nothing,
}

#[derive(Clone, Default)]
pub struct Config {
    pub root: PathBuf,
    pub sidecar: Option<PathBuf>,
    pub key: Option<key::Key>,
}

pub enum Wake {
    Line(Line),
    Closed(Network, Instant),
    Restart,
}

impl Pending {
    fn network(&self) -> Option<Network> {
        match self {
            Self::History { room }
            | Self::Send { room, .. }
            | Self::Edit { room, .. }
            | Self::Delete { room, .. }
            | Self::React { room, .. }
            | Self::Leave { room }
            | Self::Members { room }
            | Self::Person { room }
            | Self::Media { room, .. } => Some(Network::of(room)),
            Self::Unlink { network }
            | Self::Link { network }
            | Self::Resync { network }
            | Self::Social { network, .. }
            | Self::Blocklist { network }
            | Self::RequestList { network }
            | Self::Hello { network } => Some(*network),
            Self::Nothing => None,
        }
    }
}

pub struct Bridges {
    pub(super) config: Config,
    pub(super) events: UnboundedSender<Event>,
    pub(super) programs: selixyyap_model::bridges::Programs,
    pub(super) linked: BTreeSet<Network>,
    pub(super) sidecars: BTreeMap<Network, Sidecar>,
    pub(super) sender: UnboundedSender<Incoming>,
    pub(super) inbox: Option<UnboundedReceiver<Incoming>>,
    pub(super) ids: Arc<AtomicU64>,
    pub(super) pending: HashMap<u64, Pending>,
    pub(super) rooms: BTreeMap<String, ChatRoom>,
    pub(super) rooms_changed: bool,
    pub(super) open: Option<Timeline>,
    pub(super) trusted: BTreeSet<String>,
    pub(super) choices: BTreeMap<String, bool>,
    pub(super) sidecar_trusted: BTreeSet<String>,
    pub(super) protect: bool,
    pub(super) announced: BTreeSet<String>,
    pub(super) people: HashMap<String, Person>,
    pub(super) capabilities: BTreeMap<Network, BTreeSet<selixyyap_model::social::Capability>>,
    pub(super) receipts: super::receipts::Receipts,
    pub(super) locals: u64,
    pub(super) listed: Option<super::directory::Listed>,
    pub(super) restart_at: Option<Instant>,
    pub(super) failures: u32,
    pub(super) began: i64,
}

impl Bridges {
    pub fn new(root: PathBuf, events: UnboundedSender<Event>) -> Self {
        Self::with(Config { root, ..Config::default() }, events)
    }

    pub fn with(config: Config, events: UnboundedSender<Event>) -> Self {
        plugin::register(&config.root);
        let linked = linked::load(&config.root);
        let config_root = config.root.clone();
        let (sender, inbox) = mpsc::unbounded_channel();
        let mut bridges = Self {
            programs: plugin::programs(&config_root),
            config,
            events,
            linked,
            sidecars: BTreeMap::new(),
            sender,
            inbox: Some(inbox),
            ids: Arc::new(AtomicU64::new(0)),
            pending: HashMap::new(),
            rooms: BTreeMap::new(),
            rooms_changed: false,
            open: None,
            trusted: trusted::load(&config_root),
            choices: trusted::load_choices(&config_root),
            sidecar_trusted: BTreeSet::new(),
            protect: true,
            announced: BTreeSet::new(),
            people: HashMap::new(),
            capabilities: BTreeMap::new(),
            receipts: Default::default(),
            locals: 0,
            listed: None,
            restart_at: None,
            failures: 0,
            began: (selixyyap_i18n::clock::now_ms() / 1000) as i64,
        };
        for network in bridges.linked.clone() {
            bridges.status(network, BridgeStatus::Connecting);
        }
        bridges.spawn_all();
        bridges
    }

    pub async fn wait(&mut self) -> Wake {
        let (inbox, restart_at) = (&mut self.inbox, self.restart_at);
        let inbox = async {
            match inbox {
                Some(inbox) => inbox.recv().await,
                None => std::future::pending().await,
            }
        };
        let restart = async {
            match restart_at {
                Some(at) => tokio::time::sleep_until(at.into()).await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            incoming = inbox => match incoming {
                Some(Incoming::Line(line)) => Wake::Line(line),
                Some(Incoming::Closed(network, started)) => Wake::Closed(network, started),
                None => Wake::Restart,
            },
            () = restart => Wake::Restart,
        }
    }

    pub fn handle(&mut self, wake: Wake) {
        match wake {
            Wake::Line(line) => {
                self.take_in(line);
                for _ in 0..BATCH {
                    match self.inbox.as_mut().map(UnboundedReceiver::try_recv) {
                        Some(Ok(Incoming::Line(line))) => self.take_in(line),
                        Some(Ok(Incoming::Closed(network, started))) => {
                            self.flush_rooms();
                            self.closed(network, started);
                            return;
                        }
                        _ => break,
                    }
                }
                self.flush_rooms();
            }
            Wake::Closed(network, started) => self.closed(network, started),
            Wake::Restart => {
                self.restart_at = None;
                self.spawn_all();
            }
        }
    }

    pub async fn stop(&mut self) {
        self.restart_at = None;
        for (_, sidecar) in std::mem::take(&mut self.sidecars) {
            sidecar.stop();
        }
    }

    pub(super) fn emit(&self, event: Event) {
        let _ = self.events.send(event);
    }

    pub(super) fn status(&self, network: Network, status: BridgeStatus) {
        self.emit(Event::Bridge(BridgeEvent::Status { network, status }));
    }

    pub(super) fn flush_rooms(&mut self) {
        if std::mem::take(&mut self.rooms_changed) {
            let rooms = self.rooms.values().cloned().collect();
            self.emit(Event::Bridge(BridgeEvent::Rooms(rooms)));
            self.announce_trust();
        }
    }

    pub(super) fn request(
        &mut self,
        network: Network,
        method: &str,
        params: Value,
        pending: Pending,
    ) -> bool {
        if !self.spawn(network) {
            return false;
        }
        let Some(sidecar) = self.sidecars.get_mut(&network) else {
            return false;
        };
        let id = sidecar.request(method, params);
        self.pending.insert(id, pending);
        true
    }

    pub(super) fn spawn(&mut self, network: Network) -> bool {
        if self.sidecars.contains_key(&network) {
            return true;
        }
        match self.start(network) {
            Ok(true) => true,
            Ok(false) => {
                if self.linked.contains(&network) {
                    self.status(network, BridgeStatus::Disconnected(tr("bridges.actor.its_plugin_is_off").to_owned()));
                }
                false
            }
            Err(error) => {
                tracing::warn!(error = format!("{error:#}"), "could not start a messenger");
                let reason = format!("The messenger couldn't start: {error}");
                if self.linked.contains(&network) {
                    self.status(network, BridgeStatus::Disconnected(reason));
                }
                self.again();
                false
            }
        }
    }

    pub(super) fn spawn_all(&mut self) {
        for network in self.linked.clone() {
            self.spawn(network);
        }
    }

    fn start(&mut self, network: Network) -> anyhow::Result<bool> {
        let root = self.config.root.clone();
        let Some(binary) = self
            .config
            .sidecar
            .clone()
            .or_else(|| self.program(network))
        else {
            return Ok(false);
        };
        let (Some(data), Some(folder)) = (plugin::dir(&root, network), plugin::folder(network))
        else {
            return Ok(false);
        };
        let key = match self.config.key {
            Some(key) => key,
            None => key::load()?,
        };
        private_directory(&data)?;
        let mut sidecar = Sidecar::spawn(&binary, &data, network, self.ids.clone(), self.sender.clone())?;
        let hello = sidecar.request(
            "hello",
            json!({
                "key": STANDARD.encode(key),
                "networks": [folder],
            }),
        );
        self.pending.insert(hello, Pending::Hello { network });
        self.sidecars.insert(network, sidecar);
        Ok(true)
    }

    fn program(&self, network: Network) -> Option<PathBuf> {
        self.programs.get(&network.messenger()?.plugin).cloned()
    }

    pub(super) fn plugins(&mut self, programs: selixyyap_model::bridges::Programs) {
        plugin::register(&self.config.root);
        let before = std::mem::replace(&mut self.programs, programs);
        for network in plugin::networks() {
            let program = self.program(network);
            let known = network.messenger().and_then(|known| before.get(&known.plugin));
            if program.as_ref() == known {
                continue;
            }
            if let Some(sidecar) = self.sidecars.remove(&network) {
                sidecar.stop();
            }
            if program.is_none() {
                self.withdraw(network);
            } else if linked::is_linked(&self.config.root, network) {
                self.linked.insert(network);
                self.status(network, BridgeStatus::Connecting);
                self.spawn(network);
            }
        }
    }

    fn closed(&mut self, network: Network, started: Instant) {
        let current = self.sidecars.get(&network).map(|sidecar| sidecar.started);
        if current.is_some_and(|current| current != started) {
            return;
        }
        let ran = self.sidecars.remove(&network).map(|sidecar| sidecar.started.elapsed());
        self.directory_dropped(network);
        let resyncing = self
            .pending
            .values()
            .any(|pending| matches!(pending, Pending::Resync { network: n } if *n == network));
        self.pending.retain(|_, pending| pending.network() != Some(network));
        if resyncing {
            self.emit(Event::Bridge(BridgeEvent::Resynced(network)));
        }
        let Some(ran) = ran else {
            return;
        };
        if ran > STABLE {
            self.failures = 0;
        }
        if self.linked.contains(&network) {
            self.status(
                network,
                BridgeStatus::Disconnected("The messenger service stopped.".into()),
            );
        }
        if !self.linked.is_empty() {
            self.again();
        }
    }

    fn again(&mut self) {
        let wait = Duration::from_secs(1 << self.failures.min(6)).min(LONGEST_WAIT);
        self.failures += 1;
        self.restart_at = Some(Instant::now() + wait);
    }
}

#[cfg(unix)]
fn private_directory(path: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
}

#[cfg(not(unix))]
fn private_directory(path: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(path)
}
