use gpui::Task;

#[derive(Default)]
pub(crate) struct Link {
    pub(super) events: Option<Task<()>>,
    pub(super) linking: Option<Task<()>>,
    pub(super) signing: Option<Task<()>>,
    pub(super) saved: Option<Task<()>>,
    pub(super) offline: bool,
    pub(crate) focused: bool,
    pub(super) bottom: Option<String>,
    pub(super) selected: Option<String>,
    pub(super) reset: u64,
}

impl Link {
    pub(crate) fn new(offline: bool) -> Self {
        Self {
            offline,
            ..Self::default()
        }
    }
}
