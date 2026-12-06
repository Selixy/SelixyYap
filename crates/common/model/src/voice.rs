use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Disconnected,
    Joining,
    Connected,
    Reconnecting,
    Leaving,
}

pub use selixyyap_media::device::Device;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Participant {
    pub id: String,
    pub user: String,
    pub person: String,
    pub local: bool,
    pub muted: bool,
    pub deafened: bool,
    pub server_muted: bool,
    pub server_deafened: bool,
    pub speaking: bool,
    pub connected: bool,
    pub problem: Option<String>,
    pub streaming: bool,
    pub video: Option<selixyyap_media::picture::Feed>,
    pub avatar: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Sharing {
    pub phase: SharePhase,
    pub frames: Arc<selixyyap_media::frames::Frames>,
    pub viewers: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Watching {
    pub user: String,
    pub name: String,
    pub opening: bool,
    pub frames: Option<Arc<selixyyap_media::frames::Frames>>,
    pub viewers: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Resolution {
    P720,
    #[default]
    P1080,
    Source,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct StreamQuality {
    pub resolution: Resolution,
    pub fps: u32,
    #[serde(default)]
    pub high_quality: bool,
}

impl Default for StreamQuality {
    fn default() -> Self {
        Self {
            resolution: Resolution::P1080,
            fps: 30,
            high_quality: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharePhase {
    Choosing,
    Starting,
    Live,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LinkStats {
    pub pings: Vec<u16>,
    pub loss: Option<f32>,
    pub privacy_code: Option<String>,
    pub stream: Option<StreamStats>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct StreamStats {
    pub engine: String,
    pub codec: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub target_kbps: u32,
    pub sent_kbps: u32,
    pub keyframe_requests: u64,
    pub resent: u64,
}

#[derive(Clone)]
pub struct Link(Arc<dyn Fn() -> LinkStats + Send + Sync>);

impl Link {
    pub fn new(read: impl Fn() -> LinkStats + Send + Sync + 'static) -> Self {
        Self(Arc::new(read))
    }

    pub fn read(&self) -> LinkStats {
        (self.0)()
    }
}

impl std::fmt::Debug for Link {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Link")
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Quality {
    #[default]
    Unknown,
    Fine,
    Average,
    Bad,
}

impl Quality {
    pub fn of(ping: Option<u16>, loss: Option<f32>) -> Self {
        let loss = loss.unwrap_or(0.0);
        match ping {
            None => Self::Unknown,
            Some(ping) if ping > 500 || loss > 10.0 => Self::Bad,
            Some(ping) if ping > 250 || loss > 5.0 => Self::Average,
            Some(_) => Self::Fine,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CameraPhase {
    #[default]
    Off,
    Starting,
    On,
}

#[derive(Clone, Debug)]
pub struct State {
    pub phase: Phase,
    pub room: Option<String>,
    pub name: String,
    pub muted: bool,
    pub deafened: bool,
    pub participants: Vec<Participant>,
    pub microphones: Vec<Device>,
    pub speakers: Vec<Device>,
    pub cameras: Vec<Device>,
    pub microphone: Option<String>,
    pub speaker: Option<String>,
    pub camera: Option<String>,
    pub error: Option<String>,
    pub warning: Option<String>,
    pub remote_disconnect: Option<String>,
    pub sharing: Option<Sharing>,
    pub watching: Option<Box<Watching>>,
    pub quality: StreamQuality,
    pub camera_phase: CameraPhase,
    pub can_film: bool,
    pub link: Option<Link>,
    pub link_quality: Quality,
    pub end_to_end: bool,
    pub soundboard: Option<Arc<[SoundGroup]>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JoinSound {
    pub server: Option<String>,
    pub sound: String,
    pub guild: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SoundGroup {
    pub name: String,
    pub sounds: Vec<SoundChoice>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SoundChoice {
    pub id: String,
    pub name: String,
    pub emoji: String,
    pub picture: Option<String>,
    pub favorite: bool,
    pub guild: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            phase: Phase::Disconnected,
            room: None,
            name: String::new(),
            muted: true,
            deafened: false,
            participants: vec![],
            microphones: vec![],
            speakers: vec![],
            cameras: vec![],
            microphone: None,
            speaker: None,
            camera: None,
            error: None,
            warning: None,
            remote_disconnect: None,
            sharing: None,
            watching: None,
            quality: StreamQuality::default(),
            camera_phase: CameraPhase::Off,
            can_film: false,
            link: None,
            link_quality: Quality::Unknown,
            end_to_end: false,
            soundboard: None,
        }
    }
}

impl State {
    pub fn active(&self) -> bool {
        self.phase != Phase::Disconnected
    }
    pub fn disconnected(&mut self) {
        self.phase = Phase::Disconnected;
        self.room = None;
        self.participants.clear();
        self.muted = true;
        self.deafened = false;
        self.warning = None;
        self.sharing = None;
        self.watching = None;
        self.camera_phase = CameraPhase::Off;
        self.can_film = false;
        self.link = None;
        self.link_quality = Quality::Unknown;
        self.end_to_end = false;
        self.soundboard = None;
    }
}

#[derive(Clone)]
pub enum Command {
    Join(String),
    Leave,
    Mute(bool),
    Deafen(bool),
    Devices,
    Microphone(String),
    Speaker(String),
    Camera(String),
    Video(bool),
    GoLive(StreamQuality),
    SwitchLive,
    StopLive,
    Soundboard(String),
    PreviewSound(String),
    FavoriteSound(String, bool),
    Watch(String),
    StopWatching,
    LeaveStale,
}

pub const NAMED: &str = "name:";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Devices {
    pub microphones: Vec<Device>,
    pub speakers: Vec<Device>,
    pub cameras: Vec<Device>,
}
