use crate::client::*;

pub(crate) const VISIBLE_MARGIN: usize = 6;

pub(crate) const PREFETCH_ROWS: usize = 25;

pub const REPORT_EVERY: Duration = Duration::from_millis(50);

pub struct Client {
    pub(crate) runtime: Arc<BackgroundRuntime>,
    pub(crate) root: PathBuf,
    pub app: Application,
    pub(crate) backend: Option<Backend>,
    pub(crate) events: Option<UnboundedReceiver<Event>>,
    pub(crate) last_visible: Option<Instant>,
    pub(crate) linking: Option<BackgroundTask<()>>,
    pub(crate) link_progress: Option<UnboundedReceiver<Progress>>,
    pub(crate) link_stopped: bool,
    pub(crate) signing: Option<BackgroundTask<()>>,
    pub(crate) sign_progress: Option<UnboundedReceiver<Progress>>,
    pub(crate) saved: Option<BackgroundTask<()>>,
    pub(crate) saved_events: Option<UnboundedReceiver<Event>>,
    pub(crate) sounds: Vec<selixyyap_core::sounds::Sound>,
    pub(crate) alerts: Vec<selixyyap_core::chat::Alert>,
    pub(crate) copied_picture: Option<Vec<u8>>,
    pub share_typing: bool,
    pub started: bool,
    #[cfg(any(test, feature = "test-fixtures"))]
    pub sent: Vec<selixyyap_core::chat::Command>,
}

impl Client {
    pub fn new(runtime: Arc<BackgroundRuntime>, root: PathBuf) -> Self {
        Self {
            runtime,
            root,
            app: Application::default(),
            backend: None,
            events: None,
            last_visible: None,
            linking: None,
            link_progress: None,
            started: false,
            link_stopped: false,
            signing: None,
            sign_progress: None,
            saved: None,
            saved_events: None,
            sounds: Vec::new(),
            alerts: Vec::new(),
            copied_picture: None,
            share_typing: true,
            #[cfg(any(test, feature = "test-fixtures"))]
            sent: Vec::new(),
        }
    }

    pub fn runtime(&self) -> &BackgroundRuntime {
        &self.runtime
    }

    pub fn root(&self) -> &std::path::Path {
        &self.root
    }

    pub fn state(&self) -> &AppState {
        &self.app.state
    }
}
